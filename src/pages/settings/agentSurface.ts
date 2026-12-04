import type { Engine } from "../conversation/types";

/**
 * 这一行用哪条启动分支：内置对话，还是它自己那套命令行。
 *
 * 对照 Orca 的 `chat | cli`。能不能跑由 Rust 的 `agent_catalog::surface` 判定，
 * 这里只记用户选了哪条、以及本机是不是还缺命令行——缺的时候要把「安装」摆出来，
 * 而不是把整项藏掉。
 */
export type AgentSurface = "chat" | "cli";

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
      // `app` 是旧键，按内置对话读，别让老设置把人卡住。
      if (surface === "chat" || surface === "app") surfaces[id] = "chat";
      else if (surface === "cli") surfaces[id] = "cli";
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
 * 这家有没有「命令行」这一项。
 *
 * 目录里登记了可装的命令行才有得选；命令行如果就在应用目录里（DeepSeek Harness 把
 * dsh 装在应用自己的 `resources\runtime\cli` 下），那是应用自带的运行时，装不了也升不了，
 * 两条分支起的是同一个东西，就不摆这一项。
 */
export function offersCli(engine: Engine): boolean {
  return engine.cliInstallable && !engine.bundledCli;
}

/** 能选、本机却还没装：这时按钮是「安装」，不是「更新」。 */
export function cliMissing(engine: Engine): boolean {
  return offersCli(engine) && !engine.cliPath;
}

/** 这一行能选哪几条分支。 */
export function surfaceChoices(engine: Engine): AgentSurface[] {
  const choices: AgentSurface[] = [];
  if (engine.supportsChat) choices.push("chat");
  if (offersCli(engine)) choices.push("cli");
  return choices;
}

/** 这一行当前的使用方式。没选过时走内置对话。 */
export function agentSurface(engine: Engine): AgentSurface {
  const choices = surfaceChoices(engine);
  const saved = read()[engine.id];
  // 选过的那种后来又不适用时，回落到还剩的那种，别让版本行空着。
  if (saved && choices.includes(saved)) return saved;
  return choices[0] ?? "chat";
}

/** 发送时按 id 取分支，没选过按内置对话。Rust 侧最后还会再核一遍。 */
export function surfaceFor(engineId: string | null | undefined): AgentSurface {
  if (!engineId) return "chat";
  return read()[engineId] === "cli" ? "cli" : "chat";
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