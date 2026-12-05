import { useState } from "react";
import { AppIcon, Button, Checkbox } from "rain-ui";
import { toast } from "sonner";
import { debugHandshake, loadSnapshot, refreshAgents } from "../pages/conversation/api";
import { clearChoices, rememberedChoices } from "../pages/conversation/enginePrefs";
import type { RemovalPrompt } from "../pages/conversation/RemoveWorkspaceItemDialog";
import type { PromptPreview } from "../pages/conversation/types";
import type { UpdatePreview } from "./StartupUpdates";
import { agentMode, chatEngines } from "../pages/settings/agentMode";

/**
 * Debug 浮窗。
 *
 * 菜单栏右侧只留一个图标，点开是这里：先放开关（本来就有），再把这几步做过的
 * 引擎能力做成手动自检入口 —— 探测、握手、选项回带，出问题时不用翻后端日志。
 */
export function DebugPanel({
  preview,
  onPreviewChange,
  promptPreview,
  onPromptPreviewChange,
  onPreviewUpdates,
  onPreviewUsage,
  onPreviewUsageSettings,
  onPreviewRemoval,
  onClose,
}: {
  preview: boolean;
  onPreviewChange: (enabled: boolean) => void;
  promptPreview: PromptPreview;
  onPromptPreviewChange: (kind: PromptPreview) => void;
  onPreviewUpdates: (kind: NonNullable<UpdatePreview>) => void;
  onPreviewUsage: () => void;
  onPreviewUsageSettings: () => void;
  onPreviewRemoval: (kind: RemovalPrompt["kind"]) => void;
  onClose: () => void;
}) {
  const [busy, setBusy] = useState<string | null>(null);
  const [lines, setLines] = useState<string[]>([]);

  async function run(label: string, task: () => Promise<string[]>): Promise<void> {
    if (busy) return;
    setBusy(label);
    setLines([`${label}…`]);
    try {
      setLines(await task());
    } catch (reason) {
      setLines([`${label}失败：${reason instanceof Error ? reason.message : String(reason)}`]);
    } finally {
      setBusy(null);
    }
  }

  function describeEngine(engine: {
    name: string;
    tier: string;
    acpPath: string | null;
    cliPath: string | null;
    appPath: string | null;
  }) {
    const channels = [
      engine.acpPath ? `对话 ${engine.acpPath}` : "无对话程序",
      engine.cliPath ? `CLI ${engine.cliPath}` : "无 CLI",
      engine.appPath ? `应用 ${engine.appPath}` : "无应用",
    ];
    return `${engine.name}（${engine.tier}）· ${channels.join(" · ")}`;
  }

  /** 自检一：本机装了哪些智能体、各自走哪条通道。 */
  function probeAgents() {
    return run("探测本机智能体", async () => {
      const snapshot = await refreshAgents();
      const ready = snapshot.engines.filter((engine) => engine.status === "ready");
      const rest = snapshot.engines.filter((engine) => engine.status !== "ready");
      return [
        `目录 ${snapshot.engines.length} 项 · 可对话 ${ready.length} 项`,
        ...ready.map(describeEngine),
        ...rest.map((engine) => `未就绪 ${engine.name}：${engine.detail}`),
      ];
    });
  }

  /** 自检二：对每个可对话引擎跑一遍 connect → initialize → session/new。 */
  function handshake() {
    return run("握手自检", async () => {
      const snapshot = await refreshAgents();
      const ready = snapshot.engines.filter((engine) => engine.status === "ready");
      if (ready.length === 0) return ["本机还没有可对话的智能体，去 设置 → 智能体 里装一个"];
      const output: string[] = [];
      for (const engine of ready) {
        setLines([...output, `${engine.name}：握手…`]);
        const result = await debugHandshake(engine.id);
        output.push(`${engine.name}：${result.ok ? "通过" : "失败"}`);
        output.push(...result.steps.map((step) => `  ${step}`));
        if (result.error) output.push(`  错误：${result.error}`);
        setLines([...output]);
      }
      return output;
    });
  }

  /**
   * 自检三：会话里的模型 / 思考强度选项是不是真的带回来了。
   *
   * 只读快照。看的是引擎回的 option id、当前值和档位数 —— 选择器能不能用，
   * 取决于这三样在不在，跟界面画成什么样无关。
   */
  function inspectControls() {
    return run("会话控件", async () => {
      const snapshot = await loadSnapshot();
      const chat = chatEngines(snapshot.engines);
      const output = [
        `对话页可选引擎 ${chat.length} 个：${chat.map((engine) => engine.name).join("、") || "无"}`,
        ...snapshot.engines
          .filter((engine) => chat.every((item) => item.id !== engine.id))
          .map((engine) => `不在对话页 · ${engine.name}：${engine.supportsChat && agentMode(engine) === "cli" ? "未启用" : engine.detail}`),
      ];
      if (snapshot.sessions.length === 0) {
        output.push("还没有会话，先在对话页发一条消息");
        return output;
      }
      for (const session of snapshot.sessions) {
        output.push(`${session.engineName} · ${session.phase} · 选项 ${session.options.length} 个`);
        for (const option of session.options) {
          output.push(`  ${option.kind} ${option.id} = ${option.current} · ${option.choices.length} 档`);
        }
        if (session.permission) output.push(`  待授权：${session.permission.tool}`);
        if (session.inquiry) output.push(`  待回答：${session.inquiry.fields.length} 项`);
      }
      return output;
    });
  }

  /**
   * 自检四：上次选的模型 / 思考强度还记不记得。
   *
   * 换智能体再换回来、隔天重开应用，都该是上次那套档位。这里只读不写，
   * 看的就是 localStorage 里实际存了什么。
   */
  function inspectPrefs() {
    return run("档位记忆", async () => {
      const snapshot = await loadSnapshot();
      const remembered = snapshot.engines
        .map((engine) => ({ engine, choices: rememberedChoices(engine.id) }))
        .filter((item) => Object.keys(item.choices).length > 0);
      if (remembered.length === 0) return ["还没记住任何档位：在对话页切一次模型或思考强度就会记下"];
      return remembered.map(
        ({ engine, choices }) =>
          `${engine.name}：${Object.entries(choices)
            .map(([optionId, value]) => `${optionId} = ${value}`)
            .join(" · ")}`,
      );
    });
  }

  /** 自检五：清空档位记忆，用来复现「新机器第一次打开」的样子。 */
  function forgetPrefs() {
    return run("清除档位", async () => {
      clearChoices();
      return ["已清空 firstlight.engine-prefs，下次新会话回到引擎默认档"];
    });
  }

  /**
   * 自检六：缺的智能体各自怎么装。
   *
   * 只打印安装计划，不真的下载 —— 装一个包会占几分钟，不该藏在自检按钮后面。
   */
  function installPlan() {
    return run("安装清单", async () => {
      const snapshot = await refreshAgents();
      // 不能只看 missing：没有对话通道的引擎一律是 unsupported，按旧写法它们
      // 会被当成「装好了」，而这几个恰恰是本机还没装的。
      const pending = snapshot.engines.filter((engine) => engine.status !== "ready");
      if (pending.length === 0) return ["本机目录里的智能体都装好了"];
      return pending.map((engine) => {
        const path = engine.cliPath ?? engine.appPath;
        // 已经在本机、只是没有对话通道的，不该再让人装一遍。
        if (path && !engine.supportsChat) {
          return `${engine.name}：已在本机（${path}），本应用只接了 CLI/应用`;
        }
        const how = engine.installKind === "npm" ? "npm 安装" : "WinGet 安装";
        const hint = engine.installHint ? ` · ${engine.installHint}` : "";
        return `${engine.name}：${how}${hint}`;
      });
    });
  }

  const measures = [
    { label: "探测智能体", run: probeAgents },
    { label: "握手自检", run: handshake },
    { label: "会话控件", run: inspectControls },
    { label: "档位记忆", run: inspectPrefs },
    { label: "安装清单", run: installPlan },
    { label: "清除档位", run: forgetPrefs },
  ];
  const previews = [
    { label: "成功提示", run: () => toast.success("项目已删除（预览）") },
    { label: "失败提示", run: () => toast.error("删除对话失败（预览）", { description: "示例：对话记录暂时无法读取。" }) },
    { label: "警告提示", run: () => toast.warning("未保存的更改（预览）") },
    { label: "普通提示", run: () => toast.info("提示预览") },
    { label: "删除项目确认", run: () => onPreviewRemoval("project") },
    { label: "删除对话确认", run: () => onPreviewRemoval("conversation") },
    { label: "版本更新", run: () => onPreviewUpdates("list") },
    { label: "智能体额度", run: onPreviewUsage },
    { label: "额度接口设置", run: onPreviewUsageSettings },
    { label: "更新进度", run: () => onPreviewUpdates("progress") },
    // 斜杠指令的浮层只能由事件驱动出现，这里几种状态各给一个可重复触发的入口。
    ...([
      ["斜杠指令清单", "commands-list"],
      ["斜杠读取中", "commands-loading"],
      ["斜杠空清单", "commands-empty"],
      ["斜杠读取失败", "commands-error"],
      ["斜杠未声明", "commands-undeclared"],
      ["斜杠等待超时", "commands-timeout"],
    ] as const).map(([label, kind]) => ({
      label,
      run: () => onPromptPreviewChange(promptPreview === kind ? null : kind),
    })),
  ];

  return (
    <div className="flex flex-col gap-1">
      <p className="px-2 py-1 text-xs font-medium text-muted-foreground">组件调试</p>
      <label className="desktop-debug-option">
        <Checkbox checked={preview} onChange={onPreviewChange} />
        <span>对话导航内容</span>
      </label>
      <label className="desktop-debug-option">
        <Checkbox checked={promptPreview === "permission"} onChange={(checked) => {
          onPromptPreviewChange(checked ? "permission" : null);
          if (checked) onClose();
        }} />
        <span>工具授权</span>
      </label>
      <label className="desktop-debug-option">
        <Checkbox checked={promptPreview === "inquiry"} onChange={(checked) => {
          onPromptPreviewChange(checked ? "inquiry" : null);
          if (checked) onClose();
        }} />
        <span>AI 询问</span>
      </label>
      <div className="grid grid-cols-2 gap-1">
        {previews.map(({ label, run: show }) => (
          <Button key={label} type="button" variant="secondary" size="sm" onClick={() => {
            onClose();
            show();
          }}>{label}</Button>
        ))}
      </div>
      <p className="px-2 pb-1 pt-2 text-xs font-medium text-muted-foreground">引擎自检</p>
      <div className="grid grid-cols-2 gap-1">
        {measures.map(({ label, run: task }) => (
          <Button
            key={label}
            variant="secondary"
            size="sm"
            className="justify-center"
            disabled={busy !== null}
            onClick={() => void task()}
            icon={<AppIcon name="bug" className="size-3.5" aria-hidden="true" />}
          >
            {busy === label ? "运行中" : label}
          </Button>
        ))}
      </div>
      {lines.length > 0 ? (
        <pre className="desktop-debug-log" aria-live="polite">{lines.join("\n")}</pre>
      ) : null}
    </div>
  );
}
