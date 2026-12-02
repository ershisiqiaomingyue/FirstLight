import type { Engine } from "../conversation/types";

/** 智能体的使用方式：结构化对话（ACP）或只在终端里跑 CLI。 */
export type AgentMode = "chat" | "cli";

const storageKey = "firstlight.agent-mode";

type Modes = Record<string, AgentMode>;
const listeners = new Set<() => void>();
let cache: Modes | null = null;

function parse(raw: string | null): Modes {
  if (!raw) return {};
  try {
    const value: unknown = JSON.parse(raw);
    if (!value || typeof value !== "object") return {};
    const modes: Modes = {};
    for (const [id, mode] of Object.entries(value as Record<string, unknown>)) {
      if (mode === "chat" || mode === "cli") modes[id] = mode;
    }
    return modes;
  } catch {
    // 存坏了就当没设置过，不要让坏数据卡住设置页。
    return {};
  }
}

function read(): Modes {
  cache ??= parse(localStorage.getItem(storageKey));
  return cache;
}

/** 某引擎当前的使用方式。没选过时按目录能力给默认值。 */
export function agentMode(engine: Engine): AgentMode {
  const saved = read()[engine.id];
  if (saved) return saved;
  return engine.supportsChat ? "chat" : "cli";
}

export function setAgentMode(engineId: string, mode: AgentMode): void {
  const next = { ...read(), [engineId]: mode };
  cache = next;
  localStorage.setItem(storageKey, JSON.stringify(next));
  for (const notify of listeners) notify();
}

export function subscribeAgentModes(notify: () => void): () => void {
  listeners.add(notify);
  return () => {
    listeners.delete(notify);
  };
}

/** 选择器里能选的方式：不支持对话的引擎只能给 CLI。 */
export function agentModeChoices(engine: Engine): AgentMode[] {
  return engine.supportsChat ? ["chat", "cli"] : ["cli"];
}

/** 对话页只列出被设为「对话」的引擎。 */
export function chatEngines(engines: Engine[]): Engine[] {
  return engines.filter((engine) => agentMode(engine) === "chat");
}
