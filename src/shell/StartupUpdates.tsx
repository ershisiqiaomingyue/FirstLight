import { invoke, isTauri } from "@tauri-apps/api/core";
import { useEffect, useRef, useState, type ReactNode } from "react";
import { AppIcon, Button, Tooltip, UICard } from "rain-ui";
import { toast } from "sonner";
import { AnimatedCircularProgressBar } from "../components/ui/animated-circular-progress-bar";
import { installAgent, loadSnapshot, readAgentVersions } from "../pages/conversation/api";
import { AgentIcon } from "../pages/conversation/pickers";
import { phasePercent, type UpdatePhase } from "./updatePhases";

type VersionChange = { local: string; remote: string };
type AgentUpdate = VersionChange & { id: string; name: string };
type Updates = { app: VersionChange | null; agents: AgentUpdate[] };
export type UpdatePreview = "list" | "progress" | null;
type UpdateJob = { agent: AgentUpdate; phase: UpdatePhase; ready: boolean };

const previewUpdates: Updates = {
  app: { local: "0.1.0", remote: "0.2.0" },
  agents: [
    { id: "codex", name: "Codex", local: "1.0.0", remote: "1.1.0" },
    { id: "dsh", name: "DeepSeek Harness", local: "1.0.0", remote: "1.1.0" },
  ],
};

async function checkInstalledAgents(): Promise<AgentUpdate[]> {
  // The backend probes installed agents before the desktop window is created.
  const { engines } = await loadSnapshot();
  const installed = engines.filter((engine) => engine.cliPath || engine.appPath);
  const results: (AgentUpdate | undefined)[] = new Array(installed.length);
  let next = 0;
  async function worker() {
    while (next < installed.length) {
      const index = next++;
      const { id, name } = installed[index];
      const versions = await readAgentVersions(id).catch(() => null);
      if (versions?.updateAvailable && versions.local && versions.remote) {
        results[index] = { id, name, local: versions.local, remote: versions.remote };
      }
    }
  }
  await Promise.all(Array.from({ length: Math.min(3, installed.length) }, worker));
  return results.filter((update): update is AgentUpdate => Boolean(update));
}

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
  const [job, setJob] = useState<UpdateJob>();
  const [demo, setDemo] = useState<{ id: string; progress: number; paused: boolean }>();
  const launcher = useRef<HTMLButtonElement>(null);
  const activeJob = useRef<UpdateJob>();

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

  function changeJob(next?: UpdateJob) {
    activeJob.current = next;
    setJob(next);
  }

  async function runInstaller(current: UpdateJob) {
    const { agent } = current;
    changeJob({ ...current, phase: "installing" });
    try {
      await installAgent(agent.id, true);
      changeJob({ ...current, phase: "verifying" });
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
      changeJob();
    }
  }

  async function updateAgent(agent: AgentUpdate) {
    if (preview) {
      setDemo({ id: agent.id, progress: 0, paused: false });
      return;
    }
    if (Boolean(activeJob.current)) return;
    changeJob({ agent, phase: "preparing", ready: false });
    const latest = await readAgentVersions(agent.id).catch(() => null);
    const current = activeJob.current;
    if (!current || current.agent.id !== agent.id) return;
    if (latest?.local && latest.remote && !latest.updateAvailable) {
      setUpdates((available) => available && {
        ...available, agents: available.agents.filter((entry) => entry.id !== agent.id),
      });
      changeJob();
      toast.info(`${agent.name} 已是最新版本`);
      return;
    }
    if (current.phase === "paused") changeJob({ ...current, ready: true });
    else void runInstaller(current);
  }

  function togglePause() {
    const current = activeJob.current;
    if (current?.phase === "preparing") changeJob({ ...current, phase: "paused" });
    if (current?.phase === "paused") {
      if (current.ready) void runInstaller(current);
      else changeJob({ ...current, phase: "preparing" });
    }
  }

  if (!expanded) return (
    <div className="startup-updates fixed bottom-4 right-4 z-40">
      <Tooltip asChild content="打开版本更新">
        <Button ref={launcher} type="button" variant="surface" size="icon-sm" aria-label="打开版本更新"
          className="relative rounded-full" aria-expanded={false}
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
      aria-labelledby="startup-updates-heading">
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
            const real = !preview && job?.agent.id === agent.id ? job : undefined;
            const running = Boolean(simulated || real);
            const paused = simulated ? simulated.paused : real?.phase === "paused";
            const canPause = Boolean(simulated || real?.phase === "preparing" || paused);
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
              {running && !complete ? (
                <Tooltip asChild content={canPause ? `${action}更新` : "安装程序接管后无法安全暂停"}>
                  <span className="inline-flex shrink-0" tabIndex={canPause ? undefined : 0}>
                    <Button type="button" variant={paused ? "secondary" : "destructive"} size="sm" disabled={!canPause}
                      aria-label={`${action}更新 ${agent.name}`}
                      onClick={simulated ? () => setDemo({ ...simulated, paused: !paused }) : togglePause}>
                      {action}
                    </Button>
                  </span>
                </Tooltip>
              ) : (
                <Button type="button" variant="secondary" size="sm"
                  disabled={preview ? Boolean(demo && demo.id !== agent.id && demo.progress < 100) : Boolean(job)}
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
  if (phase === "preparing") return "正在核对版本";
  if (phase === "installing") return "安装程序运行中";
  if (phase === "verifying") return "正在验证安装结果";
  if (phase === "paused") return "已暂停";
  return null;
}
