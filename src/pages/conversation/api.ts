import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { Snapshot } from "./types";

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
