import { isTauri } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { AppIcon, Button, Select } from "rain-ui";
import { AgentIcon } from "../conversation/pickers";
import { installAgent, loadSnapshot, refreshAgents } from "../conversation/api";
import type { Engine } from "../conversation/types";
import { agentMode, agentModeChoices, setAgentMode, subscribeAgentModes, type AgentMode } from "./agentMode";

/**
 * 「已安装」看的是本机有没有路径，不是引擎能不能聊：
 * 只装了 CLI 的那几家也算装好了，只是没接进对话页。
 */
function isInstalled(engine: Engine): boolean {
  return Boolean(engine.cliPath || engine.appPath);
}

/**
 * 装了但聊不了的要直说，否则用户点进对话页才发现没人应。
 * 一律写「仅 CLI」会让装着 WorkBuddy 应用的人以为命令行也能用。
 */
function channelText(engine: Engine): string | null {
  if (engine.status === "ready") return null;
  if (engine.cliPath) return "仅 CLI";
  if (engine.appPath) return "只有应用";
  return "未接入";
}

// 按钮上写动作，不写名词：「安装方式」看着像标签，点下去才知道只是给一句提示。
// 我们只走 npm 一条路（引擎本体和适配器一次装齐），所以两个键就够。
const installLabel: Record<string, string> = {
  npm: "一键安装",
  manual: "如何安装",
};

/**
 * 设置 → 智能体：本机装了哪些、走哪条通道、缺的怎么装。
 *
 * 分组只有两种：已安装 / 可安装。接入顺序（谁先接的、谁是第几批）是内部编排细节，
 * 对用户没有意义，也不该出现在设置里。
 *
 * 检测和安装都在后端（`refresh_agents` / `install_agent`），这里只负责把结果显示出来，
 * 所以浏览器里打开就是一句说明，不会假装检测过。
 */
export function AgentSettings() {
  const [engines, setEngines] = useState<Engine[] | null>(null);
  const [busy, setBusy] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [hint, setHint] = useState<string | null>(null);
  const [version, setVersion] = useState(0);
  const desktop = isTauri();

  // 选择器改的是本机偏好，订阅一下，同屏的其它地方能立刻跟上。
  useEffect(() => subscribeAgentModes(() => setVersion((value) => value + 1)), []);

  useEffect(() => {
    if (!desktop) {
      setEngines([]);
      return;
    }
    let cancelled = false;
    loadSnapshot()
      .then((snapshot) => {
        if (!cancelled) setEngines(snapshot.engines);
      })
      .catch((reason: unknown) => {
        if (!cancelled) setError(reason instanceof Error ? reason.message : String(reason));
      });
    return () => {
      cancelled = true;
    };
  }, [desktop]);

  async function rescan() {
    if (busy) return;
    setBusy("scan");
    setError(null);
    setHint(null);
    try {
      setEngines((await refreshAgents()).engines);
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : String(reason));
    } finally {
      setBusy(null);
    }
  }

  async function install(engine: Engine) {
    if (busy) return;
    setBusy(engine.id);
    setError(null);
    setHint(null);
    try {
      setEngines((await installAgent(engine.id)).engines);
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : String(reason));
    } finally {
      setBusy(null);
    }
  }

  const all = engines ?? [];
  const groups = [
    { id: "installed", label: "已安装", items: all.filter(isInstalled) },
    { id: "installable", label: "可安装", items: all.filter((engine) => !isInstalled(engine)) },
  ].filter((group) => group.items.length > 0);

  return (
    <section aria-labelledby="settings-agents" data-version={version} className="flex flex-col gap-4">
      <div className="flex items-center justify-between gap-4">
        <h2 id="settings-agents" className="text-sm font-semibold">智能体</h2>
        <Button
          variant="ghost"
          size="sm"
          disabled={!desktop || busy !== null}
          onClick={() => void rescan()}
          icon={<AppIcon name="refresh" className="size-3.5" aria-hidden="true" />}
        >
          {busy === "scan" ? "检测中" : "重新检测"}
        </Button>
      </div>

      {!desktop ? (
        <p className="rounded-panel border border-border px-3.5 py-2.5 text-xs text-muted-foreground">
          检测本机智能体需要在桌面端运行，浏览器里读不到本机命令行。
        </p>
      ) : null}
      {error ? <p role="alert" className="text-xs text-destructive">{error}</p> : null}
      {hint ? <p className="text-xs text-muted-foreground">{hint}</p> : null}
      {desktop && engines === null ? <p className="text-xs text-muted-foreground">正在检测…</p> : null}

      <div className="flex flex-col gap-5">
        {groups.map((group) => (
          <div key={group.id}>
            <div className="flex items-center gap-2 px-0.5">
              <p className="text-xs font-medium text-muted-foreground">{group.label}</p>
              <span className="text-xs text-muted-foreground tabular-nums">{group.items.length}</span>
              <span className="h-px flex-1 bg-border" aria-hidden="true" />
            </div>
            {/* 一组一张面板、行间一条细线：十个引擎摊成十张卡片只会让人以为每张都能点。 */}
            <ul className="mt-2 divide-y divide-border overflow-hidden rounded-panel border border-border">
              {group.items.map((engine) => (
                <EngineRow
                  key={engine.id}
                  engine={engine}
                  installed={isInstalled(engine)}
                  busy={busy === engine.id}
                  disabled={busy !== null}
                  onInstall={() => {
                    if (engine.installKind === "manual") {
                      setHint(`${engine.name}：${engine.installHint}`);
                      return;
                    }
                    void install(engine);
                  }}
                />
              ))}
            </ul>
          </div>
        ))}
      </div>
    </section>
  );
}

function EngineRow({
  engine,
  installed,
  busy,
  disabled,
  onInstall,
}: {
  engine: Engine;
  installed: boolean;
  busy: boolean;
  disabled: boolean;
  onInstall: () => void;
}) {
  const choices = agentModeChoices(engine);
  const current: AgentMode = agentMode(engine);
  const options = choices.map((mode) => ({
    value: mode,
    label: mode === "chat" ? "对话" : "CLI",
  }));
  const channel = channelText(engine);

  return (
    <li className="flex items-start justify-between gap-4 px-3.5 py-2.5">
      <div className="min-w-0 flex-1">
        <div className="flex items-baseline gap-2">
          <div className="flex min-w-0 items-center gap-2">
            <AgentIcon id={engine.id} />
            <p className="truncate text-sm">{engine.name}</p>
          </div>
          {channel ? <span className="shrink-0 text-[11px] text-muted-foreground">{channel}</span> : null}
        </div>
        {/* 装在哪一长就被截断，鼠标停一下能看到全的，免得用户自己去翻。没装的不列空路径。 */}
        {installed ? (
          <div className="mt-1 flex flex-col gap-0.5 text-[11px] leading-relaxed text-muted-foreground">
            {engine.cliPath ? (
              <span className="truncate" title={engine.cliPath}>CLI · {engine.cliPath}</span>
            ) : null}
            {engine.appPath ? (
              <span className="truncate" title={engine.appPath}>应用 · {engine.appPath}</span>
            ) : null}
          </div>
        ) : null}
      </div>
      <div className="flex shrink-0 items-center gap-1.5">
        {choices.length > 1 ? (
          <Select
            options={options}
            value={current}
            onChange={(value) => setAgentMode(engine.id, value as AgentMode)}
            size="sm"
            aria-label={`${engine.name} 使用方式`}
            className="w-24 rounded-full border-transparent bg-secondary text-secondary-foreground shadow-none"
          />
        ) : channel ? null : (
          <span className="text-xs text-muted-foreground">仅 CLI</span>
        )}
        {/* 没装就给条路：没接入的那几家虽然还聊不了，但「怎么装」也得说清楚，
            否则用户看到一行名字只能自己上网搜。 */}
        {!installed ? (
          <Button variant="secondary" size="sm" disabled={disabled} onClick={onInstall}>
            {busy ? "安装中" : installLabel[engine.installKind] ?? "安装"}
          </Button>
        ) : null}
      </div>
    </li>
  );
}
