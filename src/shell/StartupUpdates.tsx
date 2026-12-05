import { invoke, isTauri } from "@tauri-apps/api/core";
import { useCallback, useEffect, useRef, useState, type ReactNode } from "react";
import { AppIcon, Button, Tooltip, UICard } from "rain-ui";
import { toast } from "sonner";
import { AnimatedCircularProgressBar } from "../components/ui/animated-circular-progress-bar";
import { installAgent, loadSnapshot, readAgentVersions } from "../pages/conversation/api";
import { AgentIcon } from "../pages/conversation/pickers";
import { phasePercent, type UpdatePhase } from "./updatePhases";
import { canUpdateInApp } from "./updateEligibility";
import { nextToStart } from "./updateQueue";

type VersionChange = { local: string; remote: string };
/**
 * channel 是后端的安装通道（npm / winget）。同通道一次只跑一个安装，两条通道之间并行。
 * updatable 由 canUpdateInApp 决定：应用内只更新命令行，桌面应用只提示用户去应用里更新。
 */
type AgentUpdate = VersionChange & { id: string; name: string; channel: string; updatable: boolean };
type Updates = { app: VersionChange | null; agents: AgentUpdate[] };
export type UpdatePreview = "list" | "progress" | null;
type UpdateJob = { agent: AgentUpdate; phase: UpdatePhase; ready: boolean };

const previewUpdates: Updates = {
  app: { local: "0.1.0", remote: "0.2.0" },
  agents: [
    { id: "codex", name: "Codex", local: "1.0.0", remote: "1.1.0", channel: "npm", updatable: true },
    { id: "dsh", name: "DeepSeek Harness", local: "1.0.0", remote: "1.1.0", channel: "npm", updatable: true },
    { id: "workbuddy", name: "WorkBuddy", local: "2.0.0", remote: "2.1.0", channel: "winget", updatable: false },
  ],
};

async function checkInstalledAgents(): Promise<AgentUpdate[]> {
  // The backend probes installed agents before the desktop window is created.
  const { engines } = await loadSnapshot();
  const installed = engines.filter((engine) => engine.cliPath || engine.acpPath || engine.appPath);
  const results: (AgentUpdate | undefined)[] = new Array(installed.length);
  let next = 0;
  async function worker() {
    while (next < installed.length) {
      const index = next++;
      const { id, name, installKind, cliPath, acpPath, appPath } = installed[index];
      const versions = await readAgentVersions(id).catch(() => null);
      if (versions?.updateAvailable && versions.local && versions.remote) {
        results[index] = {
          id, name, channel: installKind, updatable: canUpdateInApp({ installKind, cliPath, acpPath, appPath }),
          local: versions.local, remote: versions.remote,
        };
      }
    }
  }
  await Promise.all(Array.from({ length: Math.min(3, installed.length) }, worker));
  return results.filter((update): update is AgentUpdate => Boolean(update));
}

const panelIdleMs = 5_000;

let startupCheck: Promise<Updates> | undefined;

function checkStartupUpdates(): Promise<Updates> {
  return startupCheck ??= Promise.all([
    invoke<VersionChange | null>("check_app_update").catch(() => null),
    checkInstalledAgents().catch(() => []),
  ]).then(([app, agents]) => ({ app, agents }));
}

export function StartupUpdates({ preview, onDismissPreview }: {
  preview: UpdatePreview;
  onDismissPreview: () => void;
}) {
  const [availableUpdates, setUpdates] = useState<Updates>();
  const [panel, setPanel] = useState<"auto" | "open" | "minimized" | "dismissed">("auto");
  const [previewMinimized, setPreviewMinimized] = useState(false);
  const [jobs, setJobs] = useState<UpdateJob[]>([]);
  const [demo, setDemo] = useState<{ id: string; progress: number; paused: boolean }>();
  const launcher = useRef<HTMLButtonElement>(null);
  const panelElement = useRef<HTMLElement>(null);
  const panelTimer = useRef<number | undefined>(undefined);

  const minimizePanel = useCallback(() => {
    if (preview) setPreviewMinimized(true);
    else setPanel("minimized");
  }, [preview]);

  const resetPanelTimer = useCallback(() => {
    window.clearTimeout(panelTimer.current);
    panelTimer.current = window.setTimeout(() => {
      const focused = document.activeElement;
      const restoreFocus = focused?.matches(":focus-visible") && panelElement.current?.contains(focused);
      minimizePanel();
      if (restoreFocus) requestAnimationFrame(() => launcher.current?.focus());
    }, panelIdleMs);
  }, [minimizePanel]);

  // 任务表的权威副本。队列推进要在同一个 tick 里读到刚写下的阶段，state 拿不到。
  const activeJobs = useRef<UpdateJob[]>([]);

  useEffect(() => {
    if (!isTauri()) return;
    let active = true;
    void checkStartupUpdates().then((result) => {
      if (active) setUpdates(result);
    });
    return () => { active = false; };
  }, []);

  useEffect(() => {
    setPreviewMinimized(false);
    setDemo(preview === "progress" ? { id: "codex", progress: 25, paused: false } : undefined);
  }, [preview]);

  const demoRunning = Boolean(demo && !demo.paused && demo.progress < 100);
  useEffect(() => {
    if (!demoRunning) return;
    const timer = window.setInterval(() => setDemo((current) => current && !current.paused
      ? { ...current, progress: Math.min(100, current.progress + 2) }
      : current), 400);
    return () => window.clearInterval(timer);
  }, [demoRunning]);

  const updates = preview ? previewUpdates : availableUpdates;
  const count = updates ? Number(Boolean(updates.app)) + updates.agents.length : 0;
  const expanded = preview ? !previewMinimized : panel === "open" || (panel === "auto" && count > 0);
  useEffect(() => {
    if (!expanded) return;
    resetPanelTimer();

    function closeOnOutsideClick(event: MouseEvent) {
      const element = panelElement.current;
      if (element && !event.composedPath().includes(element)) minimizePanel();
    }

    document.addEventListener("click", closeOnOutsideClick, true);
    return () => {
      document.removeEventListener("click", closeOnOutsideClick, true);
      window.clearTimeout(panelTimer.current);
    };
  }, [expanded, minimizePanel, resetPanelTimer]);

  if (!isTauri() && !preview) return null;

  function collapse(dismiss: boolean) {
    // 只有键盘操作才把焦点送回入口。Rain UI 的 Tooltip 在 onFocus 时也会弹出，
    // 鼠标关闭面板后如果程序化聚焦入口，气泡会一直挂在右下角。
    const keyboard = document.activeElement instanceof HTMLElement
      && document.activeElement.matches(":focus-visible");
    if (preview) {
      if (dismiss) onDismissPreview();
      else setPreviewMinimized(true);
    } else {
      setPanel(dismiss ? "dismissed" : "minimized");
    }
    if (keyboard) requestAnimationFrame(() => launcher.current?.focus());
  }

  function commitJobs(next: UpdateJob[]) {
    activeJobs.current = next;
    setJobs(next);
  }

  function patchJob(id: string, patch: Partial<UpdateJob>) {
    commitJobs(activeJobs.current.map((job) => job.agent.id === id ? { ...job, ...patch } : job));
  }

  /**
   * 放行排队中的任务。同一条安装通道一次只跑一个（后端也按通道加锁），
   * 两条通道各跑各的，所以一次点好几个更新时会两两并行。
   */
  function pump() {
    for (const job of nextToStart(activeJobs.current)) void runInstaller(job);
  }

  async function runInstaller(current: UpdateJob) {
    const { agent } = current;
    patchJob(agent.id, { phase: "installing" });
    try {
      await installAgent(agent.id, true);
      patchJob(agent.id, { phase: "verifying" });
      const versions = await readAgentVersions(agent.id).catch(() => null);
      if (versions?.updateAvailable && versions.local && versions.remote) {
        const { local, remote } = versions;
        setUpdates((current) => current && {
          ...current, agents: current.agents.map((entry) => entry.id === agent.id ? { ...entry, local, remote } : entry),
        });
        toast.info(`${agent.name} 仍有可用更新`);
      } else {
        setUpdates((current) => current && { ...current, agents: current.agents.filter((entry) => entry.id !== agent.id) });
        toast.success(`${agent.name} 已更新`);
      }
    } catch (reason) {
      toast.error(`${agent.name} 更新失败`, { description: String(reason) });
    } finally {
      commitJobs(activeJobs.current.filter((job) => job.agent.id !== agent.id));
      pump();
    }
  }

  async function updateAgent(agent: AgentUpdate) {
    if (preview) {
      setDemo({ id: agent.id, progress: 0, paused: false });
      return;
    }
    if (activeJobs.current.some((job) => job.agent.id === agent.id)) return;
    commitJobs([...activeJobs.current, { agent, phase: "preparing", ready: false }]);
    const latest = await readAgentVersions(agent.id).catch(() => null);
    const current = activeJobs.current.find((job) => job.agent.id === agent.id);
    if (!current) return;
    if (latest?.local && latest.remote && !latest.updateAvailable) {
      commitJobs(activeJobs.current.filter((job) => job.agent.id !== agent.id));
      setUpdates((available) => available && {
        ...available, agents: available.agents.filter((entry) => entry.id !== agent.id),
      });
      toast.info(`${agent.name} 已是最新版本`);
      return;
    }
    // 核对完版本先排队，由 pump 按通道放行；通道空着才会立刻开装。
    if (current.phase === "paused") patchJob(agent.id, { ready: true });
    else {
      patchJob(agent.id, { phase: "waiting", ready: true });
      pump();
    }
  }

  function togglePause(id: string) {
    const job = activeJobs.current.find((entry) => entry.agent.id === id);
    if (!job) return;
    if (job.phase === "preparing" || job.phase === "waiting") {
      patchJob(id, { phase: "paused" });
      return;
    }
    if (job.phase !== "paused") return;
    if (!job.ready) {
      // 版本还没核对完就暂停了：重新走一遍，否则任务会永远停在「核对版本」。
      commitJobs(activeJobs.current.filter((entry) => entry.agent.id !== id));
      void updateAgent(job.agent);
      return;
    }
    patchJob(id, { phase: "waiting" });
    pump();
  }

  if (!expanded) return (
    <div className="startup-updates startup-update-launcher fixed bottom-4 right-4 z-40">
      <Tooltip asChild content="打开版本更新">
        <Button ref={launcher} type="button" variant="bare" size="icon-sm" aria-label="打开版本更新"
          className="startup-update-trigger relative rounded-full" aria-expanded={false}
          icon={<AppIcon name="download" size={14} />} onClick={() => {
            if (preview) setPreviewMinimized(false);
            else setPanel("open");
          }}>
          {count > 0 && (preview || panel !== "dismissed") && <span aria-hidden="true"
            className="absolute right-1 top-1 size-1.5 rounded-full bg-primary" />}
        </Button>
      </Tooltip>
    </div>
  );

  return (
    <aside className="startup-updates fixed bottom-4 right-4 z-40 w-80 max-w-[calc(100vw-2rem)]"
      ref={panelElement} aria-labelledby="startup-updates-heading"
      onPointerMove={resetPanelTimer} onPointerDown={resetPanelTimer} onClick={resetPanelTimer}
      onWheel={resetPanelTimer} onKeyDown={resetPanelTimer}>
      <UICard className="flex max-h-[min(420px,65vh)] flex-col gap-0 overflow-hidden bg-popover p-0 text-popover-foreground shadow-lg">
        <div className="flex items-center justify-between gap-2 px-3 py-2">
          <h2 id="startup-updates-heading" className="text-sm font-semibold">{preview ? "可用更新（预览）" : "可用更新"}</h2>
          <div className="flex items-center gap-1">
            <Tooltip asChild content="最小化更新提醒">
              <Button type="button" variant="ghost" size="icon-sm" aria-label="最小化更新提醒"
                icon={<AppIcon name="minus" size={14} />} onClick={() => collapse(false)} />
            </Tooltip>
            <Tooltip asChild content="关闭更新提醒">
              <Button type="button" variant="ghost" size="icon-sm" aria-label="关闭更新提醒"
                icon={<AppIcon name="close" size={14} />} onClick={() => collapse(true)} />
            </Tooltip>
          </div>
        </div>
        <ul className="min-h-0 divide-y divide-border overflow-y-auto border-t border-border px-3">
          {count === 0 && <li className="py-3 text-sm text-muted-foreground">{updates ? "暂无可用更新" : "正在检查更新…"}</li>}
          {updates?.app && <UpdateRow name="FirstLight" change={updates.app} mark={<AppIcon name="sparkles" size={16} />}>
            <Button type="button" variant="secondary" size="sm" aria-label="更新 FirstLight" onClick={() => {
              if (preview) {
                toast.info("预览：查看发行版");
                return;
              }
              void invoke("open_app_release_page").catch((reason) => {
                toast.error("无法打开 FirstLight 发行页", { description: String(reason) });
              });
            }}>更新</Button>
          </UpdateRow>}
          {updates?.agents.map((agent) => {
            const simulated = preview && demo?.id === agent.id ? demo : undefined;
            const real = preview ? undefined : jobs.find((job) => job.agent.id === agent.id);
            const running = Boolean(simulated || real);
            const paused = simulated ? simulated.paused : real?.phase === "paused";
            const canPause = Boolean(simulated || real && (real.phase === "preparing" || real.phase === "waiting" || paused));
            const complete = simulated ? simulated.progress >= 100 : false;
            const status = simulated
              ? complete ? "更新完成" : paused ? "已暂停" : `下载中 ${simulated.progress}%`
              : phaseLabel(real?.phase);
            const action = paused ? "继续" : "暂停";
            return <UpdateRow key={agent.id} name={agent.name} change={agent} mark={<AgentIcon id={agent.id} size={16} />}>
              {running && !complete && <AnimatedCircularProgressBar
                className="size-8 text-[10px] tabular-nums"
                value={simulated ? simulated.progress : phasePercent(real?.phase)}
                gaugePrimaryColor={paused ? "hsl(var(--muted-foreground))" : "hsl(var(--primary))"}
                gaugeSecondaryColor="hsl(var(--muted-foreground) / 0.25)"
              />}
              {!agent.updatable ? (
                <Tooltip content={`FirstLight 只更新命令行。${agent.name} 是桌面应用，请在它自己的界面里更新。`}>
                  <span tabIndex={0} className="shrink-0 cursor-help text-xs text-muted-foreground">在应用内更新</span>
                </Tooltip>
              ) : running && !complete ? (
                <Tooltip asChild content={canPause ? `${action}更新` : "安装程序接管后无法安全暂停"}>
                  <span className="inline-flex shrink-0" tabIndex={canPause ? undefined : 0}>
                    <Button type="button" variant={paused ? "secondary" : "destructive"} size="sm" disabled={!canPause}
                      aria-label={`${action}更新 ${agent.name}`}
                      onClick={simulated ? () => setDemo({ ...simulated, paused: !paused }) : () => togglePause(agent.id)}>
                      {action}
                    </Button>
                  </span>
                </Tooltip>
              ) : (
                <Button type="button" variant="secondary" size="sm"
                  disabled={preview ? Boolean(demo && demo.id !== agent.id && demo.progress < 100) : Boolean(real)}
                  aria-label={`更新 ${agent.name}`}
                  onClick={() => void updateAgent(agent)}>更新</Button>
              )}
              {status && <span role="status" className="sr-only">{status}</span>}
            </UpdateRow>;
          })}
        </ul>
      </UICard>
    </aside>
  );
}

/**
 * 更新面板一行：左侧品牌标 + 名称，第二行版本；右侧是进度环和动作按钮。
 * 状态不再占一行文字 —— 读屏走 sr-only 的 role="status"，画面只留两行。
 */
function UpdateRow({ name, change, mark, children }: {
  name: string;
  change: VersionChange;
  mark: ReactNode;
  children: ReactNode;
}) {
  return (
    <li className="flex items-center justify-between gap-3 py-2">
      <div className="flex min-w-0 items-center gap-2">
        <span aria-hidden="true" className="inline-flex size-5 shrink-0 items-center justify-center">{mark}</span>
        <div className="min-w-0">
          <div className="truncate text-sm">{name}</div>
          <div className="truncate text-xs tabular-nums text-muted-foreground">
            本地 {change.local} <span aria-hidden="true">→</span> 远程 {change.remote}
          </div>
        </div>
      </div>
      <div className="flex shrink-0 items-center gap-2">{children}</div>
    </li>
  );
}

function phaseLabel(phase?: UpdatePhase): string | null {
  if (phase === "waiting") return "等待同通道的安装结束";
  if (phase === "preparing") return "正在核对版本";
  if (phase === "installing") return "安装程序运行中";
  if (phase === "verifying") return "正在验证安装结果";
  if (phase === "paused") return "已暂停";
  return null;
}
