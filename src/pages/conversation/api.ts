import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { Handshake, Option, Snapshot } from "./types";

export function loadSnapshot(): Promise<Snapshot> {
  return invoke<Snapshot>("snapshot");
}

export function watchSnapshot(onSnapshot: (snapshot: Snapshot) => void): Promise<UnlistenFn> {
  return listen<Snapshot>("conversation://snapshot", (event) => {
    onSnapshot(event.payload);
  });
}

export function submitTurn(input: {
  requestId: string;
  text: string;
  conversationId?: string;
  workspace?: string;
  engineId?: string;
  /** 新会话一连上就先套用的档位（选项 id → 取值），来自这个智能体上次的选择。 */
  optionPrefs?: Record<string, string>;
}): Promise<Snapshot> {
  return invoke<Snapshot>("submit_turn", { input });
}

export function cancelTurn(conversationId: string, turnId: string): Promise<Snapshot> {
  return invoke<Snapshot>("cancel_turn", { input: { conversationId, turnId } });
}

export function answerPermission(input: {
  conversationId: string;
  turnId: string;
  permissionId: string;
  choice: "allow" | "deny";
}): Promise<void> {
  return invoke("answer_permission", { input });
}

export function saveDraft(conversationId: string, text: string): Promise<void> {
  return invoke("save_draft", { input: { conversationId, text } });
}

/** 重新探测本机装了哪些智能体，返回刷新后的快照。 */
export function refreshAgents(): Promise<Snapshot> {
  return invoke<Snapshot>("refresh_agents");
}

/** 安装智能体：`Global` 走 `npm i -g`，`Npx` 预热缓存，`Manual` 只会回一句提示。 */
export function installAgent(engineId: string): Promise<Snapshot> {
  return invoke<Snapshot>("install_agent", { engineId });
}

/** 换模型 / 思考强度 / 交互模式，返回回带后的全量选项。 */
export function setSessionOption(input: {
  conversationId: string;
  optionId: string;
  value: string;
}): Promise<Option[]> {
  return invoke<Option[]>("set_session_option", { input });
}

/** Debug 浮窗用：把 connect → initialize → session/new 走一遍。 */
export function debugHandshake(engineId: string): Promise<Handshake> {
  return invoke<Handshake>("debug_handshake", { engineId });
}
