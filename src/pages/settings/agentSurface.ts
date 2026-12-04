import type { Engine } from "../conversation/types";

/**
 * 这一行认哪个安装：桌面应用还是命令行。
 *
 * 一个智能体可能同时装着应用和命令行，两者版本各走各的。这个选择决定版本行读谁的
 * 版本、更新交给谁——选应用就只提示去应用里更新，选命令行才在应用内更新。
 */
export type AgentSurface = "app" | "cli";

const storageKey = "firstlight.agent-surface";

type Surfaces = Record<string, AgentSurface>;
const listeners = new Set<() => void>();
let cache: Surfaces | null = null;

function parse(raw: string | null): Surfaces {
  if (!raw) return {};
  try {
    const value: unknown = JSON.parse(raw);
    if (!value || typeof value !== "object") return {};
    const surfaces: Surfaces = {};
    for (const [id, surface] of Object.entries(value as Record<string, unknown>)) {
      if (surface === "app" || surface === "cli") surfaces[id] = surface;
    }
    return surfaces;
  } catch {
    // 存坏了就当没设置过，不要让坏数据卡住设置页。
    return {};
  }
}

function read(): Surfaces {
  cache ??= parse(localStorage.getItem(storageKey));
  return cache;
}

/**
 * 本机检测到的安装方式，应用排前面：装了应用就先按应用认。
 *
 * 命令行如果就在应用目录里（DeepSeek Harness 把 dsh 装在应用自己的
 * esources\runtime\cli 下），那是应用自带的运行时，没有单独装、单独升级的
 * 余地，就不摆「命令行」这一项 —— 用户装的是应用，也只该看到一个应用。
 */
export function surfaceChoices(engine: Engine): AgentSurface[] {
  const choices: AgentSurface[] = [];
  if (engine.appPath) choices.push("app");
  const cli = Boolean(engine.cliPath || engine.acpPath);
  if (cli && !(engine.bundledCli && engine.appPath)) choices.push("cli");
  return choices;
}

/** 这一行当前的使用方式。没选过时按本机检测结果给默认值。 */
export function agentSurface(engine: Engine): AgentSurface {
  const choices = surfaceChoices(engine);
  const saved = read()[engine.id];
  // 选过的那种后来又卸掉时，回落到还是检测得到的那种，别让版本行空着。
  if (saved && (choices.length === 0 || choices.includes(saved))) return saved;
  return choices[0] ?? "cli";
}

export function setAgentSurface(engineId: string, surface: AgentSurface): void {
  const next = { ...read(), [engineId]: surface };
  cache = next;
  localStorage.setItem(storageKey, JSON.stringify(next));
  for (const notify of listeners) notify();
}

export function subscribeAgentSurfaces(notify: () => void): () => void {
  listeners.add(notify);
  return () => {
    listeners.delete(notify);
  };
}
