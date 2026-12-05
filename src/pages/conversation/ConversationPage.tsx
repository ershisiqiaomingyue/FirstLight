import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { useCallback, useEffect, useMemo, useRef, useState, type CSSProperties } from "react";
import { AppIcon, Button, ContextUsageRing, Tooltip } from "rain-ui";
import { toast } from "sonner";
import {
  answerInquiry,
  answerPermission,
  cancelTurn,
  deleteConversation,
  engineOptions,
  loadDefaultWorkspace,
  loadSnapshot,
  refreshSessionOptions,
  saveDraft,
  sessionCommands,
  setSessionOption,
  submitTurn,
  watchSnapshot,
} from "./api";
import { Composer } from "./Composer";
import { ConversationHeader } from "./ConversationHeader";
import { CommandTaskDetails, ConversationEmptyState, ConversationThread } from "./ConversationThread";
import { DshActivity, dshChildMessages, dshChildName, dshChildStatus, useDshActivity, type DshChild } from "./DshActivity";
import { FilePreviewResizeHandle } from "./FilePreviewResizeHandle";
import { FilePreviewPane } from "./FilePreviewPane";
import { isTurnRunning, visibleOrb } from "./effects";
import { rememberedChoices, rememberChoice } from "./enginePrefs";
import type { FileChange } from "./turnEdits";
import { NewSessionDialog } from "./NewSessionDialog";
import { InquiryPrompt } from "./InquiryPrompt";
import { PermissionPrompt } from "./PermissionPrompt";
import { AgentPicker, ModePicker, ModelPicker } from "./pickers";
import { WorkspaceSidebar, workspaceName } from "./sidebar/WorkspaceSidebar";
import { RemoveWorkspaceItemDialog } from "./RemoveWorkspaceItemDialog";
import { StatusPill } from "./StatusPill";
import { TurnElapsed } from "./TurnElapsed";
import { chatEngines, subscribeAgentModes } from "../settings/agentMode";
import { surfaceFor } from "../settings/agentSurface";
import type { ChatMessage, CommandState, Inquiry, Option, Permission, PromptPreview, Session, SlashCommand, Snapshot } from "./types";
import "./conversation.css";

/** 侧栏的「项目」是用户自己打开的目录，跟会话无关，所以自己存一份。 */
const PROJECTS_KEY = "firstlight.opened-projects";
const COMPOSER_WIDTH_KEY = "firstlight.composer-width";
const PREVIEW_WIDTH_KEY = "firstlight.preview-width";
const DEFAULT_READING_WIDTH = 640;
const MAX_WIDTH_SIDE_GAP = 100;

function loadPreviewWidth(): number {
  try {
    const raw = Number(window.localStorage.getItem(PREVIEW_WIDTH_KEY));
    if (Number.isFinite(raw)) return Math.min(1600, Math.max(280, raw));
  } catch {
    // 读不到预览宽度时用默认。
  }
  return 480;
}

function loadComposerWidth(): number {
  try {
    const raw = Number(window.localStorage.getItem(COMPOSER_WIDTH_KEY));
    if (Number.isFinite(raw)) return Math.max(DEFAULT_READING_WIDTH, raw);
  } catch {
    // 未授权读取本地偏好时使用默认宽度。
  }
  return DEFAULT_READING_WIDTH;
}
const HIDDEN_PROJECTS_KEY = "firstlight.hidden-projects";

function loadProjects(key = PROJECTS_KEY): string[] {
  try {
    const raw = window.localStorage.getItem(key);
    const parsed: unknown = raw ? JSON.parse(raw) : [];
    return Array.isArray(parsed) ? parsed.filter((item): item is string => typeof item === "string") : [];
  } catch {
    return [];
  }
}

function saveProjects(paths: string[], key = PROJECTS_KEY) {
  try {
    window.localStorage.setItem(key, JSON.stringify(paths));
  } catch {
    // 存不下就算了，下次启动重新打开目录即可。
  }
}

const permissionExample: Permission = {
  id: "debug-permission",
  tool: "PowerShell",
  path: "Get-ChildItem -Name",
  detail: "模拟读取当前项目目录",
};

const inquiryExample: Inquiry = {
  id: "debug-inquiry",
  message: "请选择文档的生成方式和需要包含的内容。",
  fields: [
    { id: "format", label: "输出方式", mode: "single", options: [
      { value: "summary", label: "简要摘要" },
      { value: "report", label: "完整报告" },
    ] },
    { id: "sections", label: "包含内容（至少选一项）", mode: "multiple", min: 1, options: [
      { value: "examples", label: "示例" },
      { value: "references", label: "参考资料" },
    ] },
  ],
};

/** Debug 预览用的指令样本，形状跟引擎推来的清单一致。 */
const commandExamples: SlashCommand[] = [
  { name: "compact", description: "压缩上下文，丢掉已经不需要的历史", needsInput: false, inputHint: null },
  { name: "review", description: "审阅指定分支上的改动", needsInput: true, inputHint: "要审阅的分支" },
  { name: "init", description: "为当前项目生成说明文件", needsInput: false, inputHint: null },
  { name: "help", description: "列出这个智能体支持的指令与用法", needsInput: false, inputHint: null },
];

/** Debug 面板里 `/` 菜单的几种状态，全部走正式组件，只换本地数据。 */
function commandPreviewState(preview: PromptPreview): CommandState | null {
  switch (preview) {
    case "commands-loading":
      return { commands: null, loading: true, error: null, note: "模拟引擎慢推送：清单要几秒才到，期间照常输入。" };
    case "commands-empty":
      return { commands: [], loading: false, error: null, note: "引擎申报了清单，只是此刻是空的。" };
    case "commands-error":
      return { commands: null, loading: false, error: "启动 acp 适配器失败：找不到 npx 入口", note: "读不到清单时仍可直接输入并发送。" };
    case "commands-undeclared":
      return { commands: null, loading: false, error: null, note: "这个引擎没有申报 `/` 指令，手写斜杠内容照常发送。" };
    case "commands-timeout":
      return {
        commands: null,
        loading: false,
        error: null,
        timedOut: true,
        note: "等推送等超时了：这时不知道引擎申报了什么，话术不能写成「未申报」。",
      };
    case "commands-list":
      return { commands: commandExamples, loading: false, error: null, note: "切换目标后菜单只显示当前智能体的清单。" };
    default:
      return null;
  }
}

export function ConversationPage({ active, preview, promptPreview, onDismissPromptPreview, selectedId, onSelect }: {
  active: boolean;
  preview: boolean;
  promptPreview: PromptPreview;
  onDismissPromptPreview: () => void;
  selectedId: string | null;
  onSelect: (id: string | null) => void;
}) {
  const [snapshot, setSnapshot] = useState<Snapshot | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [composerWidth, setComposerWidth] = useState(loadComposerWidth);
  const [resizing, setResizing] = useState(false);
  const stopColumnDrag = useRef<(() => void) | null>(null);
  const refreshedSessionOptions = useRef(new Set<string>());
  /** 同一条对话只主动补读一次 `/` 指令清单，之后靠引擎推送。 */
  /**
   * 按「智能体 + 目录」缓一份清单。还没建会话时它既是预读结果，也是刚建会话、引擎
   * 还没开口时顶着用的那一份；请求按 key 编号，换目标只作废旧目标的在途请求。
   */
  const [newCommands, setNewCommands] = useState<{ key: string; state: CommandState } | null>(null);
  const commandRequests = useRef(new Map<string, number>());
  const [loadingOptionsSession, setLoadingOptionsSession] = useState<string | null>(null);
  const [draft, setDraft] = useState("");
  const [workspace, setWorkspace] = useState("");
  const [openedProjects, setOpenedProjects] = useState<string[]>(loadProjects);
  const [hiddenProjects, setHiddenProjects] = useState(() => loadProjects(HIDDEN_PROJECTS_KEY));
  const [defaultWorkspace, setDefaultWorkspace] = useState("");
  const [showSidebar, setShowSidebar] = useState(true);
  const [showLatest, setShowLatest] = useState(false);
  const [engineId, setEngineId] = useState("");
  const [submitting, setSubmitting] = useState(false);
  const [stoppingBackground, setStoppingBackground] = useState<string>();
  /** 目录行 `+` 选好的智能体与档位，等第一条消息发出去才真正建会话。 */
  const [pending, setPending] = useState<{ engineId: string; optionPrefs: Record<string, string>; options: Option[] } | null>(null);
  const [newSessionProject, setNewSessionProject] = useState<string | null>(null);
  const [openFile, setOpenFile] = useState<FileChange | null>(null);
  const [previewVisible, setPreviewVisible] = useState(false);
  const [previewWidth, setPreviewWidth] = useState(loadPreviewWidth);
  const [removal, setRemoval] = useState<
    { kind: "conversation"; id: string; name: string } |
    { kind: "project"; path: string; name: string } | null
  >(null);
  const submissionInFlight = useRef(false);
  const submissionRequest = useRef<{ text: string; id: string } | null>(null);
  const submittedDraft = useRef<string | null>(null);
  const skipSave = useRef(true);
  const scroller = useRef<HTMLDivElement>(null);
  const readingColumn = useRef<HTMLDivElement>(null);
  const composerDock = useRef<HTMLDivElement>(null);
  const stick = useRef(true);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    loadSnapshot().then(setSnapshot).catch((reason: unknown) => {
      setError(reason instanceof Error ? reason.message : String(reason));
    });
    loadDefaultWorkspace().then(setDefaultWorkspace).catch((reason: unknown) => setError(String(reason)));
    watchSnapshot(setSnapshot).then((stop) => {
      unlisten = stop;
    }).catch((reason: unknown) => {
      setError(reason instanceof Error ? reason.message : String(reason));
    });
    return () => unlisten?.();
  }, []);

  const session = snapshot?.sessions.find((item) => item.id === selectedId) ?? null;
  const permission = session?.permission;
  // `/` 指令的预览只影响输入区上方的清单，不替换待处理的问答卡片。
  const simulatedPrompt = !permission && !session?.inquiry && (promptPreview === "permission" || promptPreview === "inquiry")
    ? promptPreview
    : null;
  const dshFeed = useDshActivity(active && session?.dshSessionId ? session.id : undefined,
    session?.connected ?? false, undefined, session?.dshSessionId);
  const [childSelection, setChildSelection] = useState<{ sessionId: string; child: DshChild }>();
  const selectedChild = !simulatedPrompt && childSelection && childSelection.sessionId === session?.id
    ? dshFeed.activity.children.find((child) => child.id === childSelection.child.id) ?? childSelection.child
    : undefined;
  const selectedChildId = selectedChild?.id;
  const claudeChild = session?.engineId === "claude" && selectedChildId
    ? session.messages.find(({ tool }) => tool?.callId === selectedChildId)?.tool : undefined;
  const [claudeHistory, setClaudeHistory] = useState<{ key: string; messages: ChatMessage[]; error?: string }>();
  const claudeHistoryKey = claudeChild && session ? `${session.id}:${claudeChild.callId}` : undefined;
  const claudeChildRunning = claudeChild?.state === "running";
  useEffect(() => {
    if (!active || !claudeHistoryKey || !session?.id || !selectedChildId) return;
    let disposed = false;
    let timer: number | undefined;
    async function read() {
      try {
        const messages = await invoke<ChatMessage[]>("claude_child_messages", {
          conversationId: session?.id, callId: selectedChildId,
        });
        if (!disposed) setClaudeHistory({ key: claudeHistoryKey!, messages });
      } catch (reason) {
        if (!disposed) setClaudeHistory({ key: claudeHistoryKey!, messages: [], error: String(reason) });
      }
      if (!disposed && claudeChildRunning) timer = window.setTimeout(read, 1500);
    }
    void read();
    return () => { disposed = true; window.clearTimeout(timer); };
  }, [active, claudeHistoryKey, claudeChildRunning, session?.id, selectedChildId]);
  const childFeed = useDshActivity(active && selectedChildId && session?.dshSessionId ? session.id : undefined,
    session?.connected ?? false, selectedChildId, session?.dshSessionId);
  const dshMessages = useMemo(() => dshChildMessages(childFeed.activity), [childFeed.activity]);
  const childHistory = claudeHistory?.key === claudeHistoryKey ? claudeHistory : undefined;
  const childMessages = claudeChild ? childHistory?.messages ?? [] : dshMessages;
  const childStatus = claudeChild?.state ?? childFeed.activity.turnStatus ?? selectedChild?.status;
  const [stoppingChild, setStoppingChild] = useState<string>();
  const childRunning = Boolean(session?.connected && childStatus === "running");
  const childPhase = childRunning
    ? stoppingChild === selectedChildId ? "cancelling" : childFeed.activity.activeTools.length ? "tool" : "composing"
    : "idle";

  useEffect(() => { setStoppingChild(undefined); }, [selectedChildId, childRunning, selectedChild?.error]);

  async function stopChild() {
    if (!session || !selectedChildId || !childRunning || stoppingChild === selectedChildId) return;
    setStoppingChild(selectedChildId);
    try {
      await invoke("stop_dsh_child", { conversationId: session.id, childId: selectedChildId });
    } catch (reason) {
      setStoppingChild((current) => current === selectedChildId ? undefined : current);
      toast.error("无法停止子智能体", { description: String(reason) });
    }
  }
  const parentScroll = useRef<{ sessionId: string; top: number }>();
  const childStick = useRef(false);
  const [showChildLatest, setShowChildLatest] = useState(false);
  useEffect(() => { setChildSelection(undefined); }, [session?.id, session?.dshSessionId]);
  useEffect(() => {
    if (selectedChildId) {
      childStick.current = false;
      setShowChildLatest(false);
      scroller.current?.scrollTo({ top: 0 });
    } else if (parentScroll.current) {
      const saved = parentScroll.current;
      parentScroll.current = undefined;
      if (saved.sessionId === session?.id) scroller.current?.scrollTo({ top: saved.top });
    }
  }, [selectedChildId, session?.id]);

  function selectDshChild(child: DshChild) {
    if (!session) return;
    if (!selectedChild) parentScroll.current = { sessionId: session.id, top: scroller.current?.scrollTop ?? 0 };
    setChildSelection({ sessionId: session.id, child });
  }
  useEffect(() => { setOpenFile(null); }, [session?.id]);
  const loadSessionOptions = useCallback(async (conversationId: string, retry = false) => {
    if (retry) refreshedSessionOptions.current.delete(conversationId);
    if (refreshedSessionOptions.current.has(conversationId)) return;
    refreshedSessionOptions.current.add(conversationId);
    setLoadingOptionsSession(conversationId);
    setError(null);
    try {
      await refreshSessionOptions(conversationId);
    } catch (reason) {
      refreshedSessionOptions.current.delete(conversationId);
      setError(reason instanceof Error ? reason.message : String(reason));
    } finally {
      setLoadingOptionsSession((current) => current === conversationId ? null : current);
    }
  }, []);
  useEffect(() => {
    if (!active || !session) return;
    const hasUsableModel = session.options.some((option) =>
      option.kind === "model" && option.choices.length > 0,
    );
    if (session.engineId !== "dsh" && hasUsableModel) return;
    void loadSessionOptions(session.id);
  }, [active, loadSessionOptions, session?.id, session?.engineId, session?.options]);
  const notice = session?.notice;
  const mode = session?.options.find((option) => option.kind === "mode");
  const pendingMode = pending?.options.find((option) => option.kind === "mode");
  const composerMode = session ? mode : pendingMode ? {
    ...pendingMode,
    current: pending?.optionPrefs[pendingMode.id] ?? pendingMode.current,
  } : undefined;
  const model = session?.options.find((option) => option.kind === "model");
  const effort = session?.options.find((option) => option.kind === "effort");
  const backgroundBusy = session?.engineId === "claude" && (session.backgroundToolMessageIds?.length ?? 0) > 0;
  const backgroundOnly = backgroundBusy && !session?.turnId;
  const composerPhase = backgroundOnly
    ? stoppingBackground === session?.id ? "cancelling" : "tool"
    : session?.phase;
  const controlsDisabled = !!composerPhase && isTurnRunning(composerPhase);
  const backgroundTasks = session?.engineId === "claude" ? session.messages.flatMap(({ tool }) => {
    if (!tool?.backgroundAgentTitle) return [];
    const outcome = tool.state === "running" ? "运行中" : tool.state === "completed" ? "已完成"
      : tool.state === "failed" ? "失败" : tool.state === "cancelled" ? "已停止" : "状态未确认";
    return [{ id: tool.callId, name: tool.backgroundAgentTitle, status: tool.state, outcome,
      kind: tool.backgroundTaskKind ?? (tool.command ? "command" : "subagent") }];
  }) : [];
  // 关掉启用开关后，智能体不再出现在新对话选择器里。
  const engines = chatEngines(snapshot?.engines ?? []);

  const [, bumpAgentModes] = useState(0);
  useEffect(() => subscribeAgentModes(() => bumpAgentModes((value) => value + 1)), []);

  useEffect(() => saveProjects(openedProjects), [openedProjects]);
  useEffect(() => saveProjects(hiddenProjects, HIDDEN_PROJECTS_KEY), [hiddenProjects]);

  // 没选过或原先选的智能体已停用时，用第一个可对话的智能体。
  useEffect(() => {
    if (pending && !engines.some((item) => item.id === pending.engineId)) {
      setPending(null);
    }
    if (!engines.some((item) => item.id === engineId)) {
      setEngineId(engines.find((item) => item.status === "ready")?.id ?? "");
    }
  }, [engines, engineId, pending]);

  useEffect(() => {
    stick.current = true;
    setShowLatest(false);
    skipSave.current = true;
    setDraft(session?.draft ?? "");
  }, [session?.id]);

  // 后端在引擎错误或连接中断时会恢复持久化草稿；只在编辑框为空时回填，避免覆盖用户正在输入的内容。
  useEffect(() => {
    if (session && submittedDraft.current !== null) {
      if (session.draft === submittedDraft.current) return;
      submittedDraft.current = null;
    }
    if (session?.draft && !draft) setDraft(session.draft);
  }, [session?.draft, draft]);

  useEffect(() => {
    if (!session) return;
    if (skipSave.current) {
      skipSave.current = false;
      return;
    }
    const conversationId = session.id;
    const handle = window.setTimeout(() => {
      saveDraft(conversationId, draft).catch(() => undefined);
    }, 300);
    return () => window.clearTimeout(handle);
  }, [draft, session?.id]);

  const engine = engines.find((item) => item.id === (session?.engineId ?? pending?.engineId ?? engineId));
  const prewarmEngineId = pending?.engineId ?? engineId;
  const canPrewarm = active && !selectedId && engines.some((item) => item.id === prewarmEngineId && item.status === "ready");
  useEffect(() => {
    if (!canPrewarm) return;
    const timer = window.setTimeout(() => {
      void engineOptions(prewarmEngineId).catch(() => undefined);
    }, 300);
    return () => window.clearTimeout(timer);
  }, [canPrewarm, prewarmEngineId]);

  const orb = session && composerPhase ? visibleOrb(composerPhase, backgroundOnly ? "working" : session.orb) : null;
  const canSend = draft.trim().length > 0 && !submitting && !controlsDisabled;

  /**
   * `/` 指令：会话自己的清单是权威来源，引擎每次推 `available_commands_update` 就整份替换；
   * 新对话按「智能体 + 目录」预热一条候选会话，选中智能体后立刻可用，第一条消息会认领它。
   */
  const commandsEngineId = session?.engineId ?? pending?.engineId ?? engineId;
  const commandsWorkspace = session ? session.workspace : workspace.trim() || defaultWorkspace;
  const commandsTarget = `${commandsEngineId}|${commandsWorkspace}`;
  const sessionCommandsTarget = session ? `session:${session.id}` : null;
  const commandsReady = Boolean(commandsEngineId && commandsWorkspace && engine?.status === "ready");
  const liveSessionId = session?.id ?? null;
  const readCommands = useCallback(async (
    engineId: string,
    targetWorkspace: string,
    key: string,
    force = false,
    conversationId?: string,
  ) => {
    const request = (commandRequests.current.get(key) ?? 0) + 1;
    commandRequests.current.set(key, request);
    setNewCommands({ key, state: { commands: null, loading: true, error: null } });
    try {
      const read = await sessionCommands({ engineId, workspace: targetWorkspace, conversationId, forceRefresh: force });
      if (commandRequests.current.get(key) !== request) return;
      setNewCommands({ key, state: { commands: read.commands, loading: false, error: null, timedOut: read.timedOut } });
    } catch (reason) {
      if (commandRequests.current.get(key) !== request) return;
      setNewCommands({ key, state: { commands: null, loading: false, error: String(reason) } });
    }
  }, []);
  useEffect(() => {
    if (!active || liveSessionId !== null || !commandsReady) return;
    const timer = window.setTimeout(() => {
      void readCommands(commandsEngineId, commandsWorkspace, commandsTarget);
    }, 300);
    return () => {
      window.clearTimeout(timer);
      // 换目标后旧请求作废，慢到的结果不许盖住新目标的清单。
      commandRequests.current.set(commandsTarget, (commandRequests.current.get(commandsTarget) ?? 0) + 1);
    };
  }, [active, liveSessionId, commandsEngineId, commandsWorkspace, commandsTarget, commandsReady, readCommands]);
  // 持久化的清单可先显示，但打开对话仍需连接原会话并订阅更新。
  useEffect(() => {
    if (!active || !liveSessionId || !sessionCommandsTarget || !commandsReady) return;
    void readCommands(commandsEngineId, commandsWorkspace, sessionCommandsTarget, false, liveSessionId);
    return () => {
      commandRequests.current.set(sessionCommandsTarget, (commandRequests.current.get(sessionCommandsTarget) ?? 0) + 1);
    };
  }, [active, commandsEngineId, commandsWorkspace, commandsReady, liveSessionId, sessionCommandsTarget, readCommands]);
  const sessionRead = newCommands && newCommands.key === sessionCommandsTarget
    ? newCommands.state
    : null;
  const sessionCommandState: CommandState | null = session ? {
    commands: session.commands ?? null,
    loading: session.commandsLoading || (session.commands == null && sessionRead?.loading === true),
    error: session.commandsError ?? (session.commands == null ? sessionRead?.error : null) ?? null,
    timedOut: session.commands == null ? sessionRead?.timedOut : undefined,
  } : null;
  const pendingCommandState: CommandState | null = newCommands?.key === commandsTarget
    ? newCommands.state
    : commandsReady ? { commands: null, loading: true, error: null } : null;
  const previewCommandState = commandPreviewState(promptPreview);
  const commandState = previewCommandState ?? sessionCommandState ?? pendingCommandState;

  function retryCommands() {
    if (previewCommandState) {
      toast.info("预览不重试", { description: "Debug 里的失败状态不会真的去读引擎。" });
      return;
    }
    if (session && sessionCommandsTarget) {
      void readCommands(session.engineId, session.workspace, sessionCommandsTarget, true, session.id);
      return;
    }
    void readCommands(commandsEngineId, commandsWorkspace, commandsTarget, true);
  }

  useEffect(() => {
    try {
      window.localStorage.setItem(COMPOSER_WIDTH_KEY, String(composerWidth));
    } catch {
      // 存储偏好不可用时仍可调整当前宽度。
    }
  }, [composerWidth]);

  useEffect(() => {
    try {
      window.localStorage.setItem(PREVIEW_WIDTH_KEY, String(previewWidth));
    } catch {
      // 存不下就只用这一次的宽度。
    }
  }, [previewWidth]);

  useEffect(() => () => stopColumnDrag.current?.(), [active, session?.id]);

  function boundedReadingWidth(next: number, panelWidth: number) {
    const max = panelWidth - MAX_WIDTH_SIDE_GAP * 2;
    return max > DEFAULT_READING_WIDTH
      ? Math.round(Math.min(Math.max(next, DEFAULT_READING_WIDTH), max))
      : null;
  }

  function columnGrip(direction: -1 | 1): React.ButtonHTMLAttributes<HTMLButtonElement> {
    return {
      onPointerDown(event) {
        const frame = scroller.current?.parentElement;
        if (event.button !== 0 || stopColumnDrag.current || !readingColumn.current || !frame) return;
        event.preventDefault();
        const { pointerId, clientX } = event;
        const width = readingColumn.current.clientWidth;
        let requested = width;
        let applied: number | null = null;
        let pendingFrame = 0;
        const renderWidth = () => {
          pendingFrame = 0;
          applied = boundedReadingWidth(requested, frame.clientWidth);
          if (applied !== null) frame.style.setProperty("--reading-width-drag", `${applied}px`);
        };
        const move = (pointer: PointerEvent) => {
          if (pointer.pointerId !== pointerId) return;
          requested = width + (pointer.clientX - clientX) * direction * 2;
          if (!pendingFrame) pendingFrame = requestAnimationFrame(renderWidth);
        };
        const finish = (pointer: PointerEvent) => {
          if (pointer.pointerId === pointerId) stop();
        };
        const stop = () => {
          window.removeEventListener("pointermove", move);
          window.removeEventListener("pointerup", finish);
          window.removeEventListener("pointercancel", finish);
          window.removeEventListener("blur", stop);
          if (pendingFrame) {
            cancelAnimationFrame(pendingFrame);
            renderWidth();
          }
          if (applied !== null) {
            frame.style.setProperty("--reading-width-preference", `${applied}px`);
            setComposerWidth(applied);
          }
          frame.style.removeProperty("--reading-width-drag");
          stopColumnDrag.current = null;
          setResizing(false);
        };
        stopColumnDrag.current = stop;
        window.addEventListener("pointermove", move);
        window.addEventListener("pointerup", finish);
        window.addEventListener("pointercancel", finish);
        window.addEventListener("blur", stop);
        setResizing(true);
      },
      onDoubleClick: () => setComposerWidth(DEFAULT_READING_WIDTH),
      onKeyDown(event) {
        if (event.key !== "ArrowLeft" && event.key !== "ArrowRight") return;
        event.preventDefault();
        const width = readingColumn.current?.clientWidth ?? DEFAULT_READING_WIDTH;
        const next = boundedReadingWidth(
          width + (event.key === "ArrowRight" ? 20 : -20) * direction,
          scroller.current?.parentElement?.clientWidth ?? DEFAULT_READING_WIDTH,
        );
        if (next !== null) setComposerWidth(next);
      },
    };
  }

  async function pickWorkspace() {
    try {
      const picked = await open({ directory: true, multiple: false, title: "选择工作区" });
      if (typeof picked !== "string") return null;
      setWorkspace(picked);
      setHiddenProjects((paths) => paths.filter((path) => path !== picked));
      setOpenedProjects((paths) => paths.includes(picked) ? paths : [...paths, picked]);
      return picked;
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : String(reason));
      return null;
    }
  }

  function removeProject(path: string) {
    if (path === defaultWorkspace) return;
    setOpenedProjects((paths) => paths.filter((item) => item !== path));
    setHiddenProjects((paths) => paths.includes(path) ? paths : [...paths, path]);
    if (workspace === path) {
      setWorkspace("");
      setPending(null);
    }
    if (session?.workspace === path) onSelect(null);
  }

  function requestSessionRemoval(item: Session) {
    setRemoval({ kind: "conversation", id: item.id, name: item.title });
  }

  async function confirmRemoval() {
    if (!removal) return;
    setRemoval(null);
    if (removal.kind === "project") {
      removeProject(removal.path);
      toast.success("项目已删除");
      return;
    }
    try {
      setSnapshot(await deleteConversation(removal.id));
      if (selectedId === removal.id) onSelect(null);
      toast.success("对话已删除");
    } catch (reason) {
      toast.error("删除对话失败", { description: String(reason) });
    }
  }

  async function send() {
    if (!canSend || submissionInFlight.current) return;
    if (!session && engine?.status !== "ready") {
      setError(engine ? `${engine.name}：${engine.detail}` : "引擎尚未就绪，请稍后再试。");
      return;
    }
    submissionInFlight.current = true;
    setSubmitting(true);
    setError(null);
    const text = draft.trim();
    const request = submissionRequest.current;
    const requestId = request?.text === text ? request.id : crypto.randomUUID();
    submissionRequest.current = { text, id: requestId };
    submittedDraft.current = draft;
    setDraft("");
    try {
      // 空路径由后端解析为当前通道的默认工作区。
      const targetWorkspace = session ? undefined : workspace.trim() || undefined;
      const targetEngine = session?.engineId ?? pending?.engineId ?? engineId;
      const kept: Record<string, string> = {};
      for (const option of session?.options ?? []) {
        if (option.current) kept[option.id] = option.current;
      }
      const next = await submitTurn({
        requestId,
        text,
        conversationId: session?.id,
        workspace: targetWorkspace ?? undefined,
        engineId: session ? undefined : targetEngine || undefined,
        // 这一家选的是内置对话还是它自己的命令行；后端按这个定启动分支，跑不了会直说。
        surface: surfaceFor(targetEngine),
        // DeepSeek 已有会话以本会话的选项为准。本机偏好用于新会话。
        optionPrefs: session?.engineId === "dsh"
          ? kept
          : pending?.optionPrefs ?? { ...kept, ...rememberedChoices(targetEngine) },
      });
      setSnapshot(next);
      if (submissionRequest.current?.id === requestId) submissionRequest.current = null;
      setPending(null);
      const created = session?.id ?? next.sessions[0]?.id ?? null;
      onSelect(created);
    } catch (reason) {
      submittedDraft.current = null;
      setDraft((current) => current.length === 0 ? draft : current);
      setError(reason instanceof Error ? reason.message : String(reason));
    } finally {
      submissionInFlight.current = false;
      setSubmitting(false);
    }
  }

  async function stop() {
    if (!session || (!session.turnId && !backgroundOnly) || stoppingBackground === session.id) return;
    if (backgroundOnly) setStoppingBackground(session.id);
    try {
      const result = await cancelTurn(session.id, session.turnId ?? null);
      if (backgroundOnly) {
        toast.info("已请求停止后台任务，正在等待引擎确认");
      } else {
        setSnapshot(result);
      }
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : String(reason));
    } finally {
      if (backgroundOnly) setStoppingBackground(undefined);
    }
  }

  /** 换模型 / 思考强度 / 交互模式。回带的是智能体自己刷新后的选项，直接替换。 */
  async function changeOption(optionId: string, value: string) {
    if (!session) return;
    const conversationId = session.id;
    setError(null);
    try {
      await setSessionOption({ conversationId, optionId, value });
      // 引擎认了才记：切换被拒还记下来，下次新建会话会套一个同样会被拒的值。
      rememberChoice(session.engineId, optionId, value);
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : String(reason));
    }
  }

  function onScroll() {
    const element = scroller.current;
    if (!element) return;
    const nearBottom = element.scrollHeight - element.scrollTop - element.clientHeight < 80;
    if (selectedChildId) {
      childStick.current = nearBottom;
      setShowChildLatest(!nearBottom);
      return;
    }
    stick.current = nearBottom;
    setShowLatest(!stick.current);
  }

  useEffect(() => {
    if (!active || selectedChildId || !stick.current) return;
    const element = scroller.current;
    if (!element) return;
    element.scrollTop = element.scrollHeight;
  }, [active, selectedChildId, session?.messages, session?.phase, session?.permission, orb]);

  useEffect(() => {
    const scroll = scroller.current;
    const column = readingColumn.current;
    const composer = composerDock.current;
    const frame = scroll?.parentElement;
    if (!active || !scroll || !column || !frame) return;
    const syncLayout = () => {
      const offset = (composer ? Math.max(148, composer.offsetHeight + 42) : 24) + "px";
      if (frame.style.getPropertyValue("--composer-clearance") !== offset) {
        frame.style.setProperty("--composer-clearance", offset);
      }
      const nearBottom = scroll.scrollHeight - scroll.scrollTop - scroll.clientHeight < 80;
      if (selectedChildId) {
        if (childStick.current) scroll.scrollTop = scroll.scrollHeight;
        setShowChildLatest(!childStick.current && !nearBottom);
      } else if (stick.current) {
        scroll.scrollTop = scroll.scrollHeight;
      }
    };
    const observer = new ResizeObserver(syncLayout);
    observer.observe(scroll);
    observer.observe(column);
    if (composer) observer.observe(composer);
    syncLayout();
    return () => observer.disconnect();
  }, [active, selectedChildId]);

  function jumpToLatest() {
    if (selectedChildId) {
      childStick.current = true;
      setShowChildLatest(false);
    } else {
      stick.current = true;
      setShowLatest(false);
    }
    if (scroller.current) scroller.current.scrollTop = scroller.current.scrollHeight;
  }

  function openConversation(id: string | null) {
    stick.current = true;
    onSelect(id);
  }

  async function respondToPermission(choice: "allow" | "deny") {
    if (!session?.turnId || !session.permission) throw new Error("授权请求已结束");
    await answerPermission({
      conversationId: session.id,
      turnId: session.turnId,
      permissionId: session.permission.id,
      choice,
    });
  }

  return (
    <div className="conversation-page" hidden={!active} data-sidebar-hidden={!showSidebar}>
      <WorkspaceSidebar
        sessions={snapshot?.sessions.filter((item) => item.workspace === defaultWorkspace || !hiddenProjects.includes(item.workspace)) ?? []}
        openedProjects={openedProjects}
        defaultWorkspace={defaultWorkspace}
        selectedId={session?.id}
        preview={preview}
        onOpen={openConversation}
        onAddProject={async () => {
          if (await pickWorkspace()) openConversation(null);
        }}
        onNewSession={(path) => setNewSessionProject(path)}
        onRemoveProject={(path) => {
          if (path !== defaultWorkspace) setRemoval({ kind: "project", path, name: workspaceName(path) });
        }}
        onDeleteSession={requestSessionRemoval}
      />
      <RemoveWorkspaceItemDialog
        prompt={active ? removal : null}
        onCancel={() => setRemoval(null)}
        onConfirm={() => void confirmRemoval()}
      />
      <NewSessionDialog
        project={newSessionProject}
        projectLabel={newSessionProject === defaultWorkspace ? "默认工作区" : undefined}
        preferredEngine={pending?.engineId ?? engineId}
        engines={engines}
        onClose={() => setNewSessionProject(null)}
        onStart={({ engineId: chosen, optionPrefs, options }) => {
          const target = newSessionProject;
          setNewSessionProject(null);
          if (!target) return;
          setPending({ engineId: chosen, optionPrefs, options });
          setWorkspace(target);
          if (target !== defaultWorkspace) setOpenedProjects((paths) => (paths.includes(target) ? paths : [...paths, target]));
          openConversation(null);
        }}
      />
      <div className="workspace-conversation"
        data-preview={previewVisible ? "open" : undefined}
        style={{ "--file-preview-width": `min(${previewWidth}px, 72%, calc(100% - 280px))` } as CSSProperties}>
        <ConversationHeader session={session} sidebarExpanded={showSidebar}
          onToggleSidebar={() => setShowSidebar((shown) => !shown)}
          childrenAgents={dshFeed.activity.children} selectedChild={selectedChild}
          backgroundTasks={backgroundTasks} onSelectTask={selectDshChild}
          renderCommandDetails={(task) => {
            const tool = session?.messages.find(({ tool }) => tool?.callId === task.id)?.tool;
            return tool ? <CommandTaskDetails tool={tool} status={task.outcome ?? "状态未确认"} /> : null;
          }}
          onSelectChild={selectDshChild} onReturnToConversation={() => setChildSelection(undefined)}
          onStopChild={childRunning && session?.dshSessionId ? () => void stopChild() : undefined} childStopping={childPhase === "cancelling"}
          previewVisible={previewVisible} onTogglePreview={() => setPreviewVisible((visible) => !visible)} />
        <div className="workspace-frame" data-resizing={resizing || undefined}
          style={{ "--reading-width-preference": `${composerWidth}px` } as CSSProperties}>
          {session && (
            <div className="column-resize-frame">
              {([-1, 1] as const).map((direction) => {
                const edge = direction === -1 ? "left" : "right";
                return <Tooltip asChild content="拖动调整宽度，双击恢复默认" key={edge}>
                  <button type="button" className={`column-resize column-resize-${edge}`}
                    aria-label={direction === -1 ? "调整正文左边缘" : "调整正文右边缘"} {...columnGrip(direction)} />
                </Tooltip>;
              })}
            </div>
          )}
        <div ref={scroller} onScroll={onScroll} className="workspace-thread" data-child-session={Boolean(selectedChild) || undefined}>
          <div ref={readingColumn} className="workspace-column">
            {session && selectedChild ? (
              <>
                <ConversationThread key={selectedChild.id} session={{ messages: childMessages, phase: childPhase }}
                  activePath={openFile?.path ?? null} onOpenFile={(file) => { setOpenFile(file); setPreviewVisible(true); }} />
                {claudeChild ? (
                  childMessages.length === 0 && (
                    childHistory?.error ? <p className="composer-note" role="alert">{childHistory.error}</p>
                    : claudeChild.output && !childRunning && childHistory
                      ? <ConversationThread session={{ phase: "idle", messages: [{ id: selectedChild.id, kind: "assistant", text: claudeChild.output }] }} />
                      : <p className="composer-note" role="status">{childHistory ? "暂无子智能体记录" : "正在读取子智能体记录"}</p>
                  )
                ) : <DshActivity key={selectedChild.id} conversationId={session.id}
                  connected={session.connected} childId={selectedChild.id} feed={childFeed} />}
                {selectedChild.error && <p className="composer-note" role="alert">{selectedChild.error}</p>}
                {childFeed.activity.children.map((nested) => <Button key={nested.id} variant="ghost" size="sm"
                  onClick={() => selectDshChild(nested)}>{dshChildName(nested)} · {dshChildStatus(nested, session.connected)}</Button>)}
              </>
            ) : session ? (
              <ConversationThread key={session.id} session={session} activePath={openFile?.path ?? null}
                onOpenFile={(file) => { setOpenFile(file); setPreviewVisible(true); }} />
            ) : <ConversationEmptyState />}
            {active && !selectedChild && session?.dshSessionId && <DshActivity key={session.dshSessionId}
              conversationId={session.id} connected={session.connected} feed={dshFeed} />}
            {!selectedChild && error ? <p className="composer-note" role="alert">{error}</p> : null}
            {!selectedChild && notice && !/^已(?:拒绝)?授权：/.test(notice) ? <p className="composer-note" role="status">{notice}</p> : null}
          </div>
        </div>
        {session && (selectedChild ? showChildLatest : showLatest) && (
          <div className="conversation-scroll-latest">
            <Tooltip asChild content="回到最新消息">
              <Button type="button" variant="ghost" size="icon-sm" aria-label="回到最新消息"
                onClick={jumpToLatest} icon={<AppIcon name="chevron-down" size={16} />} />
            </Tooltip>
          </div>
        )}
        {!selectedChild && <div ref={composerDock} className="workspace-composer">
          <div className="workspace-composer-stack">
            <div className="composer-activity">
              {orb && !permission && !session?.inquiry && !simulatedPrompt && (
                <StatusPill state={orb} label={backgroundOnly
                  ? composerPhase === "cancelling" ? "正在请求停止" : "后台任务运行中"
                  : session?.phaseLabel || "运行中"}>
                  {active && session?.startedAt != null && (session.turnId || session.turnCompletedAt != null) && (
                    <TurnElapsed key={session.startedAt} start={session.startedAt}
                      end={backgroundOnly ? null : session.turnCompletedAt} />
                  )}
                </StatusPill>
              )}
            </div>
            <Composer
              value={draft}
              placeholder={session ? "继续问" : "写一条消息"}
              canSend={canSend && !simulatedPrompt}
              phase={simulatedPrompt ? "waiting_permission" : composerPhase}
              onChange={setDraft}
              commands={commandState}
              commandPreview={previewCommandState === null ? null : promptPreview}
              onRetryCommands={retryCommands}
              onPick={() => void pickWorkspace()}
              allowPick={!session}
              onSend={() => void send()}
              onStop={() => void stop()}
              permissionPrompt={session?.inquiry ? (
                <InquiryPrompt key={`${session.id}:${session.inquiry.id}`} inquiry={session.inquiry}
                  onAnswer={async (content) => {
                    if (!session.turnId) return;
                    await answerInquiry({
                      conversationId: session.id,
                      turnId: session.turnId,
                      inquiryId: session.inquiry!.id,
                      content,
                    });
                  }} />
              ) : permission ? (
                <PermissionPrompt key={`${session?.id}:${permission.id}`}
                  permission={permission} onAnswer={respondToPermission} />
              ) : simulatedPrompt === "inquiry" ? (
                <InquiryPrompt key={inquiryExample.id} inquiry={inquiryExample}
                  onAnswer={async (content) => {
                    onDismissPromptPreview();
                    if (content) toast.success("已提交模拟回答");
                  }} />
              ) : simulatedPrompt === "permission" ? (
                <PermissionPrompt key={permissionExample.id} permission={permissionExample}
                  onAnswer={async () => onDismissPromptPreview()} />
              ) : null}
              leading={
                session ? (
                  composerMode && <ModePicker mode={composerMode} disabled={controlsDisabled} onOptionChange={changeOption} />
                ) : <>
                  <AgentPicker
                    engines={engines}
                    value={pending?.engineId ?? engineId}
                    onChange={(id) => {
                      // 手动换引擎就等于放弃 `+` 弹窗挑好的那套档位。
                      setPending(null);
                      setEngineId(id);
                    }}
                  />
                  {composerMode && <ModePicker mode={composerMode} disabled={false} onOptionChange={(optionId, value) => {
                    setPending((current) => current ? {
                      ...current,
                      optionPrefs: { ...current.optionPrefs, [optionId]: value },
                    } : current);
                  }} />}
                </>
              }
              controls={
                session ? (
                  <>
                    <ContextUsageRing tokens={session.contextUsage?.used} capacity={session.contextUsage?.capacity}
                      className="prompt-context-control size-6 shrink-0 px-0 [&>span:last-child]:hidden [&>span:first-child]:size-5 [&>span:first-child>svg]:!size-5" />
                    <ModelPicker
                      engineId={session.engineId}
                      model={model}
                      effort={effort}
                      effortHint={!effort ? "当前引擎未提供会话档位" : undefined}
                      loading={!model?.choices.length && !effort?.choices.length && loadingOptionsSession === session.id}
                      onRefresh={() => void loadSessionOptions(session.id, true)}
                      disabled={controlsDisabled}
                      onOptionChange={(optionId, value) => void changeOption(optionId, value)}
                    />
                  </>
                ) : (
                  <Tooltip asChild content={workspace || defaultWorkspace ? "配置模型与思考强度" : "选择工作目录后可配置模型与思考强度"}>
                    <span className="inline-flex shrink-0" tabIndex={!workspace && !defaultWorkspace ? 0 : undefined}>
                      <Button type="button" variant="ghost" size="icon" className="size-8 shrink-0 rounded-full"
                        aria-label="配置模型与思考强度" icon={<AppIcon name="sliders" className="size-4" />}
                        disabled={!workspace && !defaultWorkspace}
                        onClick={() => setNewSessionProject(workspace || defaultWorkspace)} />
                    </span>
                  </Tooltip>
                )
              }
            />
          </div>
        </div>}
        </div>
        {session && openFile ? (
          <FilePreviewPane workspace={session.workspace} file={openFile} visible={previewVisible}
            onClose={() => { setOpenFile(null); setPreviewVisible(false); }}
            onOpen={(file) => { setOpenFile(file); setPreviewVisible(true); }} onWidth={setPreviewWidth} />
        ) : (
          <aside className={`file-preview-pane${previewVisible ? "" : " is-hidden"}`} aria-label="文件预览">
            <FilePreviewResizeHandle onWidth={setPreviewWidth} />
            <div className="file-preview-empty">无内容</div>
          </aside>
        )}
      </div>
    </div>
  );
}
