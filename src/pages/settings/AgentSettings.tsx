import { isTauri } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { AppIcon, Button, Select } from "rain-ui";
import { installAgent, loadSnapshot, refreshAgents } from "../conversation/api";
import type { Engine } from "../conversation/types";
import { agentMode, agentModeChoices, setAgentMode, subscribeAgentModes, type AgentMode } from "./agentMode";

const tierOrder = ["一级", "二级", "三级", "其他"];

const statusLabel: Record<Engine["status"], string> = {
  ready: "已就绪",
  missing: "未安装",
  unsupported: "仅 CLI",
};

// 按钮上写动作，不写名词：「安装方式」看着像标签，点下去才知道只是给一句提示。
const installLabel: Record<string, string> = {
  global: "全局安装",
  npx: "npx 安装",
  manual: "如何安装",
};

/**
 * 设置 → 智能体：本机装了哪些、走哪条通道、缺的怎么装。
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

  const groups = tierOrder
    .map((tier) => ({ tier, items: (engines ?? []).filter((engine) => engine.tier === tier) }))
    .filter((group) => group.items.length > 0);

  return (
    <section aria-labelledby="settings-agents" className="flex flex-col gap-4">
      <div className="flex items-start justify-between gap-4">
        <div>
          <h2 id="settings-agents" className="text-base font-semibold">智能体</h2>
          <p className="mt-1 text-xs text-muted-foreground">
            自动检测本机已安装的应用与 CLI。选「对话」放进对话页，选「CLI」就只在终端里用。
          </p>
        </div>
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
        <p className="rounded-panel border border-border px-4 py-3 text-xs text-muted-foreground">
          检测本机智能体需要在桌面端运行，浏览器里读不到本机命令行。
        </p>
      ) : null}
      {error ? <p role="alert" className="text-xs text-destructive">{error}</p> : null}
      {hint ? <p className="text-xs text-muted-foreground">{hint}</p> : null}
      {desktop && engines === null ? <p className="text-xs text-muted-foreground">正在检测…</p> : null}

      <div className="flex flex-col gap-4" data-version={version}>
        {groups.map(({ tier, items }) => (
          <div key={tier}>
            <p className="text-xs font-medium text-muted-foreground">{tier}</p>
            <div className="mt-1.5 flex flex-col gap-1.5">
              {items.map((engine) => (
                <EngineRow
                  key={engine.id}
                  engine={engine}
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
            </div>
          </div>
        ))}
      </div>
    </section>
  );
}

function EngineRow({
  engine,
  busy,
  disabled,
  onInstall,
}: {
  engine: Engine;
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

  return (
    <div className="rounded-panel border border-border px-3 py-2.5">
      <div className="flex items-start justify-between gap-6">
        <div className="min-w-0 flex-1">
          <div className="flex items-baseline gap-2">
            <p className="truncate text-sm font-medium">{engine.name}</p>
            <span className="shrink-0 text-xs text-muted-foreground">
              {engine.status === "ready" ? engine.vendor : statusLabel[engine.status]}
            </span>
          </div>
          {/* 路径一长就被截断，鼠标停一下能看到全的，免得用户去猜装在哪。 */}
          <div className="mt-1 flex flex-col gap-0.5 text-[11px] leading-relaxed text-muted-foreground">
            <span className="truncate" title={engine.cliPath ?? undefined}>
              CLI · {engine.cliPath ?? "未检测到"}
            </span>
            <span className="truncate" title={engine.appPath ?? undefined}>
              应用 · {engine.appPath ?? "未检测到"}
            </span>
          </div>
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
          ) : engine.status === "ready" ? (
            // 没装的时候「仅 CLI」和「未安装」说的是同一件事，同时出现只是噪音。
            <span className="text-xs text-muted-foreground">仅 CLI</span>
          ) : null}
          {engine.status === "missing" ? (
            <Button variant="secondary" size="sm" disabled={disabled} onClick={onInstall}>
              {busy ? "安装中" : installLabel[engine.installKind] ?? "安装"}
            </Button>
          ) : null}
        </div>
      </div>
    </div>
  );
}
