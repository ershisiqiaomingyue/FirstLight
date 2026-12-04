import { isTauri } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { AppIcon, Button, Select, Switch, Tooltip } from "rain-ui";
import { toast } from "sonner";
import { AnimatedCircularProgressBar } from "../../components/ui/animated-circular-progress-bar";
import { phasePercent, type UpdatePhase } from "../../shell/updatePhases";
import { canUpdateInApp } from "../../shell/updateEligibility";
import { useFullAccessConfirm } from "../conversation/FullAccessDialog";
import { AgentIcon, optionChoices } from "../conversation/pickers";
import { engineOptions as fetchEngineOptions, installAgent, readAgentVersions, refreshAgents, type AgentVersions } from "../conversation/api";
import type { Engine, Option } from "../conversation/types";
import { agentMode, setAgentMode, subscribeAgentModes } from "./agentMode";
import { forgetChoice, rememberedChoices, rememberChoice } from "../conversation/enginePrefs";
import { Spokes } from "./Spokes";

const ENGINE_DEFAULT = "__firstlight_engine_default__";

const optionLabels: Record<string, string> = {
  model: "默认模型",
  effort: "默认思考强度",
  mode: "默认交互模式",
};

/**
 * 「已安装」看的是本机有没有路径，不是引擎能不能聊：
 * 只装了 CLI 的那几家也算装好了，只是没接进对话页。
 */
function isInstalled(engine: Engine): boolean {
  return Boolean(engine.cliPath || engine.appPath);
}

/**
 * 设置 → 智能体：本机装了哪些、走哪条通道、缺的怎么装。
 *
 * 分组只有两种：已安装 / 可安装。接入顺序（谁先接的、谁是第几批）是内部编排细节，
 * 对用户没有意义，也不该出现在设置里。
 *
 * 检测和安装都在后端（`refresh_agents` / `install_agent`），这里只负责把结果显示出来，
 * 所以浏览器里打开就是一句说明，不会假装检测过。
 */
export function AgentSettings({ active }: { active: boolean }) {
  const [engines, setEngines] = useState<Engine[] | null>(null);
  const [busy, setBusy] = useState<string | null>(null);
  const [phase, setPhase] = useState<UpdatePhase | null>(null);
  const [scanFailed, setScanFailed] = useState(false);
  const [versions, setVersions] = useState<Record<string, AgentVersions | null>>({});
  const [version, setVersion] = useState(0);
  const [expandedEngine, setExpandedEngine] = useState<string | null>(null);
  const [optionsByEngine, setOptionsByEngine] = useState<Record<string, Option[]>>({});
  const [loadingOptions, setLoadingOptions] = useState<Record<string, boolean>>({});
  const [optionsErrors, setOptionsErrors] = useState<Record<string, string>>({});
  const desktop = isTauri();

  // 选择器改的是本机偏好，订阅一下，同屏的其它地方能立刻跟上。
  useEffect(() => subscribeAgentModes(() => setVersion((value) => value + 1)), []);

  useEffect(() => {
    if (!active) return;
    if (!desktop) {
      setEngines([]);
      return;
    }
    let cancelled = false;
    setScanFailed(false);
    refreshAgents()
      .then((snapshot) => {
        if (!cancelled) setEngines(snapshot.engines);
      })
      .catch((reason: unknown) => {
        if (cancelled) return;
        setScanFailed(true);
        toast.error("智能体检测失败", { description: String(reason) });
      });
    return () => {
      cancelled = true;
    };
  }, [active, desktop]);

  useEffect(() => {
    if (!active || !desktop || !engines) return;
    let cancelled = false;
    let next = 0;
    setVersions({});
    async function worker(queue: Engine[]) {
      while (!cancelled && next < queue.length) {
        const engine = queue[next++];
        const result = await readAgentVersions(engine.id).catch(() => null);
        if (!cancelled) setVersions((current) => ({ ...current, [engine.id]: result }));
      }
    }
    for (let i = 0; i < Math.min(3, engines.length); i++) void worker(engines);
    return () => { cancelled = true; };
  }, [active, desktop, engines]);

  async function rescan() {
    if (busy) return;
    setBusy("scan");
    setScanFailed(false);
    try {
      setEngines((await refreshAgents()).engines);
      toast.success("智能体检测完成");
    } catch (reason) {
      setScanFailed(true);
      toast.error("智能体检测失败", { description: String(reason) });
    } finally {
      setBusy(null);
    }
  }

  async function install(engine: Engine, update = false) {
    if (busy) return;
    setBusy(engine.id);
    setPhase("preparing");
    try {
      setEngines((await installAgent(engine.id, update)).engines);
      setPhase("verifying");
      const latest = await readAgentVersions(engine.id).catch(() => null);
      setVersions((current) => ({ ...current, [engine.id]: latest }));
      toast.success(`${engine.name} 已${update ? "更新" : "安装"}`);
    } catch (reason) {
      toast.error(`${engine.name} ${update ? "更新" : "安装"}失败`, { description: String(reason) });
    } finally {
      setBusy(null);
      setPhase(null);
    }
  }

  async function loadOptions(engineId: string, refresh = false) {
    if (!refresh && optionsByEngine[engineId]) return;
    const startedAt = performance.now();
    setLoadingOptions((current) => ({ ...current, [engineId]: true }));
    setOptionsErrors((current) => ({ ...current, [engineId]: "" }));
    try {
      const options = await fetchEngineOptions(engineId, refresh);
      const nextModel = options.find((option) => option.kind === "model");
      setOptionsByEngine((current) => ({ ...current, [engineId]: options }));
      if (refresh) {
        const count = nextModel?.choices.length ?? 0;
        if (count) toast.success(`已重新读取 ${count} 个模型`);
        else toast.info("智能体当前未提供模型列表");
      }
    } catch (reason) {
      setOptionsErrors((current) => ({
        ...current,
        [engineId]: reason instanceof Error ? reason.message : String(reason),
      }));
      if (refresh) toast.error("刷新模型失败", { description: String(reason) });
    } finally {
      if (refresh) {
        await new Promise((resolve) => window.setTimeout(resolve, Math.max(0, 450 - (performance.now() - startedAt))));
      }
      setLoadingOptions((current) => ({ ...current, [engineId]: false }));
    }
  }

  function toggleOptions(engine: Engine) {
    if (expandedEngine === engine.id) {
      setExpandedEngine(null);
      return;
    }
    setExpandedEngine(engine.id);
    if (!optionsByEngine[engine.id]) void loadOptions(engine.id);
  }

  function updateDefault(engineId: string, optionId: string, value: string) {
    if (value === ENGINE_DEFAULT) forgetChoice(engineId, optionId);
    else rememberChoice(engineId, optionId, value);
    setVersion((current) => current + 1);
  }

  const all = engines ?? [];
  const groups = [
    { id: "installed", label: "已安装", items: all.filter(isInstalled) },
    { id: "installable", label: "可安装", items: all.filter((engine) => !isInstalled(engine)) },
  ].filter((group) => group.items.length > 0);

  return (
    <section aria-labelledby="settings-agents" data-version={version} className="flex flex-col gap-4">
      <div className="mb-2 flex items-center justify-between gap-4">
        <h2 id="settings-agents" className="text-xl font-semibold tracking-tight">智能体</h2>
        <Button
          variant="secondary"
          size="sm"
          className="settings-action"
          disabled={!desktop || busy !== null}
          onClick={() => void rescan()}
        >
          {busy === "scan" ? "检测中" : "重新检测"}
        </Button>
      </div>

      {!desktop ? (
        <p className="rounded-panel border border-border px-3.5 py-2.5 text-xs text-muted-foreground">
          检测本机智能体需要在桌面端运行，浏览器里读不到本机命令行。
        </p>
      ) : null}
      {desktop && engines === null ? (
        <p className="text-xs text-muted-foreground">{scanFailed ? "暂时无法读取智能体列表。" : "正在检测…"}</p>
      ) : null}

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
                  phase={busy === engine.id ? phase : null}
                  disabled={busy !== null}
                  versions={versions[engine.id]}
                  expanded={expandedEngine === engine.id}
                  options={optionsByEngine[engine.id]}
                  optionsLoading={Boolean(loadingOptions[engine.id])}
                  optionsError={optionsErrors[engine.id] || null}
                  onInstall={() => void install(engine)}
                  onUpdate={() => void install(engine, true)}
                  onExpand={() => toggleOptions(engine)}
                  onRefreshOptions={() => void loadOptions(engine.id, true)}
                  onDefaultChange={(optionId, value) => updateDefault(engine.id, optionId, value)}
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
  phase,
  disabled,
  versions,
  onInstall,
  onUpdate,
  expanded,
  options: agentOptions,
  optionsLoading,
  optionsError,
  onExpand,
  onRefreshOptions,
  onDefaultChange,
}: {
  engine: Engine;
  installed: boolean;
  busy: boolean;
  phase: UpdatePhase | null;
  disabled: boolean;
  versions?: AgentVersions | null;
  onInstall: () => void;
  onUpdate: () => void;
  expanded: boolean;
  options?: Option[];
  optionsLoading: boolean;
  optionsError: string | null;
  onExpand: () => void;
  onRefreshOptions: () => void;
  onDefaultChange: (optionId: string, value: string) => void;
}) {
  const { request, dialog } = useFullAccessConfirm();
  const configurable = (agentOptions ?? []).filter((option) => optionLabels[option.kind] && option.choices.length > 0);
  // 只有真的有更新时才写远程版本：桌面应用的 winget 版本号有时比本地低，箭头会误导。
  const showRemote = Boolean(versions?.updateAvailable);
  // 只有命令行能在应用内更新；桌面应用交给它自己的更新机制。
  const canUpdate = canUpdateInApp(engine);
  // 第二行只放版本：装了就写本地，有新版本再补远程；没装写安装通道。
  const local = versions?.local ?? (versions === undefined ? "检测中…" : "版本未知");
  const versionLine = !installed
    ? (engine.installKind === "winget" ? "通过 WinGet 安装" : "通过 npm 安装")
    : showRemote
      ? `本地 ${local} → 远程 ${versions?.remote}`
      : `本地 ${local}`;

  return (
    <li className="px-4 py-3.5">
      <div className="relative -mx-2 -my-1 flex min-h-9 items-center justify-between gap-4 rounded-lg px-2 py-1">
        {engine.supportsChat ? (
          <Tooltip asChild content={expanded ? "收起配置" : "配置默认模型与交互方式"}>
          <button
            type="button"
            className="absolute inset-0 z-0 rounded-lg transition-colors hover:bg-muted/25 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
            aria-label={`${engine.name}${expanded ? "收起" : "展开"}默认配置`}
            aria-expanded={expanded}
            onClick={onExpand}
          />
          </Tooltip>
        ) : null}
        <div className="pointer-events-none relative z-10 flex min-w-0 flex-1 items-center gap-2">
          <AgentIcon id={engine.id} />
          <div className="min-w-0">
            <p className="truncate text-sm">{engine.name}</p>
            <p className="truncate text-xs tabular-nums text-muted-foreground">{versionLine}</p>
          </div>
        </div>
        <div className="relative z-10 flex shrink-0 items-center gap-2">
          {!installed || busy || (canUpdate && versions?.updateAvailable) ? (
            <Button variant="secondary" size="sm" className="settings-action" disabled={disabled} aria-busy={busy}
              icon={busy ? <AnimatedCircularProgressBar className="size-4" showValue={false} value={phasePercent(phase)} gaugePrimaryColor="hsl(var(--primary))" gaugeSecondaryColor="hsl(var(--muted-foreground) / 0.25)" /> : undefined}
              onClick={installed ? onUpdate : onInstall}>
              {installed ? (busy ? (phase === "verifying" ? "验证中" : "更新中") : "更新") : (busy ? (phase === "verifying" ? "验证中" : "安装中") : "安装")}
            </Button>
          ) : versions?.updateAvailable ? (
            <Tooltip content={`FirstLight 只更新命令行。${engine.name} 是桌面应用，请在它自己的界面里更新。`}>
              <span tabIndex={0} className="shrink-0 cursor-help text-xs text-muted-foreground">在应用内更新</span>
            </Tooltip>
          ) : null}
          {engine.supportsChat ? (
            <Switch aria-label={`在对话中启用 ${engine.name}`} checked={agentMode(engine) === "chat"}
              onCheckedChange={(enabled) => setAgentMode(engine.id, enabled ? "chat" : "cli")} />
          ) : (
            <Tooltip content={installed
              ? `已检测到 ${engine.name}${engine.cliPath ? " 的命令行" : " 的桌面应用"}，FirstLight 尚未接入它的对话功能。`
              : `FirstLight 尚未接入 ${engine.name} 的对话功能，安装后也无法在对话中启用。`}>
              <span tabIndex={0} role="group" aria-label={`${engine.name} 的启用说明`}
                className="inline-flex cursor-help rounded-full focus-visible:outline focus-visible:outline-2 focus-visible:outline-ring">
                <Switch disabled checked={false} className="pointer-events-none" aria-label={`在对话中启用 ${engine.name}`} />
              </span>
            </Tooltip>
          )}
          <span className="pointer-events-none inline-flex w-4 shrink-0 justify-center" aria-hidden>
            {engine.supportsChat && <AppIcon name={expanded ? "chevron-down" : "chevron-right"} size={15} />}
          </span>
        </div>
      </div>

      {expanded ? (
        <section aria-label={`${engine.name}默认配置`} className="mt-4 rounded-xl border border-border bg-muted/15 p-4">
          <div className="flex items-start justify-between gap-4">
            <div>
              <h3 className="text-sm font-medium">新会话默认值</h3>
              <p className="mt-1 text-xs text-muted-foreground">只影响之后创建的对话，已有对话继续使用各自当前设置。</p>
            </div>
            <Button
              type="button"
              variant="secondary"
              size="sm"
              className="settings-action"
              disabled={optionsLoading}
              aria-busy={optionsLoading}
              onClick={onRefreshOptions}
              icon={optionsLoading ? <Spokes className="size-4 text-muted-foreground" aria-hidden="true" /> : undefined}
            >
              {optionsLoading ? "正在刷新" : "刷新模型"}
            </Button>
          </div>

          {optionsError ? (
            <div className="mt-3 flex items-center justify-between gap-3" role="alert">
              <p className="min-w-0 text-xs text-destructive">读取失败：{optionsError}</p>
              <Button type="button" variant="secondary" size="sm" className="settings-action" onClick={onRefreshOptions}>重试</Button>
            </div>
          ) : null}
          {agentOptions && configurable.length > 0 ? (
            <div className="mt-4 grid grid-cols-[150px_minmax(0,1fr)] items-center gap-x-4 gap-y-3 max-[700px]:grid-cols-1 max-[700px]:gap-y-1">
              {configurable.map((option) => {
                const saved = rememberedChoices(engine.id)[option.id];
                const current = saved && option.choices.some((choice) => choice.value === saved)
                  ? saved
                  : ENGINE_DEFAULT;
                const engineChoice = option.choices.find((choice) => choice.value === option.current);
                const selectOptions = [
                  {
                    value: ENGINE_DEFAULT,
                    label: option.kind === "model" && engineChoice
                      ? `智能体默认 · ${engineChoice.label}`
                      : "智能体默认",
                    description: "使用引擎当前推荐值",
                  },
                  ...optionChoices(option, engine.id),
                ];
                return (
                  <div key={option.id} className="contents max-[700px]:block">
                    <p className="text-xs text-muted-foreground">
                      {option.id === "permission" ? "默认权限" : optionLabels[option.kind]}
                    </p>
                    <Select
                      options={selectOptions}
                      value={current}
                      onChange={(value) => {
                        const label = selectOptions.find((choice) => choice.value === value)?.label;
                        request(option.kind, value, typeof label === "string" ? label : undefined, () => onDefaultChange(option.id, value));
                      }}
                      aria-label={`${engine.name}${option.id === "permission" ? "默认权限" : optionLabels[option.kind]}`}
                      searchable={option.kind === "model" && option.choices.length > 8}
                      searchPlaceholder="搜索模型"
                      size="sm"
                      disabled={optionsLoading}
                      className="settings-select max-w-full"
                    />
                  </div>
                );
              })}
            </div>
          ) : agentOptions && configurable.length === 0 ? (
            <p className="mt-4 text-xs text-muted-foreground">该智能体没有通过 ACP 提供可设置的默认模型或交互档位。</p>
          ) : null}
          {dialog}

          {(engine.cliPath || engine.appPath) ? (
            <div className="mt-4 border-t border-border/70 pt-3">
              <p className="text-xs font-medium">检测到的运行入口</p>
              {engine.cliPath && <Tooltip asChild content={engine.cliPath}>
                <p className="mt-1 truncate text-xs text-muted-foreground">CLI · {engine.cliPath}</p>
              </Tooltip>}
              {engine.appPath && <Tooltip asChild content={engine.appPath}>
                <p className="mt-1 truncate text-xs text-muted-foreground">应用 · {engine.appPath}</p>
              </Tooltip>}
            </div>
          ) : null}
        </section>
      ) : null}
    </li>
  );
}
