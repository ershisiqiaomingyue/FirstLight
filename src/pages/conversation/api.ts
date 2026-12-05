import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { Handshake, Option, SlashCommand, Snapshot } from "./types";

export function loadSnapshot(): Promise<Snapshot> {
  return invoke<Snapshot>("snapshot");
}

export function loadDefaultWorkspace(): Promise<string> {
  return invoke<string>("default_workspace");
}

export function deleteConversation(conversationId: string): Promise<Snapshot> {
  return invoke<Snapshot>("delete_conversation", { conversationId });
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
  /** 这一家选的启动分支：内置对话，还是它自己那套命令行。 */
  surface?: "chat" | "cli";
  /** 新会话一连上就先套用的档位（选项 id → 取值），来自这个智能体上次的选择。 */
  optionPrefs?: Record<string, string>;
}): Promise<Snapshot> {
  return invoke<Snapshot>("submit_turn", { input });
}

export function cancelTurn(conversationId: string, turnId: string | null): Promise<Snapshot> {
  return invoke<Snapshot>("cancel_turn", { input: { conversationId, turnId } });
}

export function answerInquiry(input: {
  conversationId: string;
  turnId: string;
  inquiryId: string;
  content: Record<string, string | string[]> | null;
}): Promise<void> {
  return invoke("answer_inquiry", { input });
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

export function installAgent(engineId: string, update = false): Promise<Snapshot> {
  return invoke<Snapshot>("install_agent", { engineId, update });
}

/** npm 通道里一个包的版本对：厂商命令行（cli）或对话适配器（acp）。 */
export interface PackageVersions {
  package: string;
  role: "cli" | "acp";
  local: string | null;
  remote: string | null;
  updateAvailable: boolean;
}

export interface AgentVersions {
  local: string | null;
  remote: string | null;
  updateAvailable: boolean;
  /** 每个包各一条；桌面应用走 winget，没有分包。 */
  packages: PackageVersions[];
  /** 桌面应用自己报的版本；设成「应用」的那一行看的就是它。 */
  appVersion: string | null;
}

export function readAgentVersions(engineId: string): Promise<AgentVersions> {
  return invoke<AgentVersions>("agent_versions", { engineId });
}

/** 换模型 / 思考强度 / 交互模式，返回回带后的全量选项。 */
export function setSessionOption(input: {
  conversationId: string;
  optionId: string;
  value: string;
}): Promise<Option[]> {
  return invoke<Option[]>("set_session_option", { input });
}

/** 重新读取已有对话的实时模型、思考强度和模式选项，并持久化到会话。 */
export function refreshSessionOptions(conversationId: string): Promise<Option[]> {
  return invoke<Option[]>("refresh_session_options", { conversationId });
}

/** Debug 浮窗用：把 connect → initialize → session/new 走一遍。 */
export function debugHandshake(engineId: string): Promise<Handshake> {
  return invoke<Handshake>("debug_handshake", { engineId });
}

/**
 * 读取 `/` 指令清单。
 *
 * - 已有对话：传 `conversationId`，从它自己的 ACP session 读；重启后打开的历史对话会先把
 *   它自己那条会话恢复回来再读，恢复不了就报错。
 * - 新建对话：只传 `engineId` + `workspace`，后端预热一条候选会话去问，第一条消息会把它
 *   认领过去接着用。
 *
 * `commands` 为 `null` 且 `timedOut` 为真，表示等了一下没等到推送 —— 这和「引擎申报了什么」
 * 是两件事，界面不能把它画成「未申报」。真正的「没申报」由调用方按从没读到清单来判定。
 */
export function sessionCommands(input: {
  engineId: string;
  workspace?: string;
  conversationId?: string;
  forceRefresh?: boolean;
}): Promise<{ commands: SlashCommand[] | null; timedOut: boolean }> {
  return invoke<{ commands: SlashCommand[] | null; timedOut: boolean }>(
    "session_commands",
    {
      engineId: input.engineId,
      workspace: input.workspace ?? null,
      conversationId: input.conversationId ?? null,
      forceRefresh: input.forceRefresh ?? false,
    },
  );
}

const optionCatalogs = new Map<string, {
  request: Promise<Option[]>;
  options?: Option[];
  expiresAt?: number;
}>();
const optionCatalogTtl = 5 * 60_000;

export function cachedEngineOptions(engineId: string): Option[] | undefined {
  const entry = optionCatalogs.get(engineId);
  return entry?.expiresAt && entry.expiresAt > Date.now() ? entry.options : undefined;
}

/** 用临时 ACP 会话读取选项。预热、弹窗和设置共用最近的结果与进行中的读取。 */
export function engineOptions(engineId: string, forceRefresh = false): Promise<Option[]> {
  const previous = optionCatalogs.get(engineId);
  if (!forceRefresh && previous && (!previous.expiresAt || previous.expiresAt > Date.now())) {
    return previous.request;
  }

  const request = invoke<Option[]>("engine_options", { engineId, forceRefresh });
  const entry: NonNullable<typeof previous> = { request };
  optionCatalogs.set(engineId, entry);
  void request.then((options) => {
    entry.options = options;
    entry.expiresAt = Date.now() + optionCatalogTtl;
  }, () => {
    if (optionCatalogs.get(engineId) !== entry) return;
    if (previous?.options && previous.expiresAt && previous.expiresAt > Date.now()) {
      optionCatalogs.set(engineId, previous);
    } else {
      optionCatalogs.delete(engineId);
    }
  });
  return request;
}

export interface WorkspaceFilePreview {
  path: string;
  name: string;
  kind: "text" | "image" | "media" | "pdf" | "binary" | string;
  text: string | null;
  dataUrl: string | null;
  truncated: boolean;
}

export function previewWorkspaceFile(workspace: string, path: string): Promise<WorkspaceFilePreview> {
  return invoke<WorkspaceFilePreview>("preview_workspace_file", { workspace, path });
}

export interface WorkspaceEntry {
  name: string;
  path: string;
  kind: "dir" | "file" | string;
}

export function listWorkspaceEntries(workspace: string, path: string): Promise<WorkspaceEntry[]> {
  return invoke<WorkspaceEntry[]>("list_workspace_entries", { workspace, path });
}

export interface FileOpener {
  id: string;
  label: string;
  iconDataUrl?: string | null;
}

export function listFileOpeners(): Promise<FileOpener[]> {
  return invoke<FileOpener[]>("list_file_openers");
}

export function openWorkspaceFile(workspace: string, path: string, opener: string): Promise<void> {
  return invoke<void>("open_workspace_file", { workspace, path, opener });
}
