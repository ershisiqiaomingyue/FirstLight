import { open } from "@tauri-apps/plugin-dialog";
import { useEffect, useRef, useState, type CSSProperties } from "react";
import { AppIcon, Button, ContextUsageRing, Tooltip } from "rain-ui";
import {
  answerPermission,
  cancelTurn,
  deleteConversation,
  engineOptions,
  loadDefaultWorkspace,
  loadSnapshot,
  refreshSessionOptions,
  saveDraft,
  setSessionOption,
  submitTurn,
  watchSnapshot,
} from "./api";
import { Composer } from "./Composer";
import { ConversationHeader } from "./ConversationHeader";
import { ConversationEmptyState, ConversationThread } from "./ConversationThread";
import { isTurnRunning, visibleOrb } from "./effects";
import { rememberedChoices, rememberChoice } from "./enginePrefs";
import { NewSessionDialog } from "./NewSessionDialog";
import { PermissionPrompt } from "./PermissionPrompt";
import { AgentPicker, ModePicker, ModelPicker } from "./pickers";
import { WorkspaceSidebar, workspaceName } from "./sidebar/WorkspaceSidebar";
import { RemoveWorkspaceItemDialog } from "./RemoveWorkspaceItemDialog";
import { StatusPill } from "./StatusPill";
import { chatEngines, subscribeAgentModes } from "../settings/agentMode";
import type { Permission, Session, Snapshot } from "./types";
import "./conversation.css";

/** 侧栏的「项目」是用户自己打开的目录，跟会话无关，所以自己存一份。 */
const PROJECTS_KEY = "firstlight.opened-projects";
const COMPOSER_WIDTH_KEY = "firstlight.composer-width";
const DEFAULT_READING_WIDTH = 640;
const MAX_WIDTH_SIDE_GAP = 100;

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

export function ConversationPage({ active, preview, permissionPreview, onDismissPermissionPreview, selectedId, onSelect }: {
  active: boolean;
  preview: boolean;
  permissionPreview: boolean;
  onDismissPermissionPreview: () => void;
  selectedId: string | null;
  onSelect: (id: string | null) => void;
}) {
  const [snapshot, setSnapshot] = useState<Snapshot | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [composerWidth, setComposerWidth] = useState(loadComposerWidth);
  const [resizing, setResizing] = useState(false);
  const stopColumnDrag = useRef<(() => void) | null>(null);
  const refreshedDshSessions = useRef(new Set<string>());
  const [draft, setDraft] = useState("");
  const [workspace, setWorkspace] = useState("");
  const [openedProjects, setOpenedProjects] = useState<string[]>(loadProjects);
  const [hiddenProjects, setHiddenProjects] = useState(() => loadProjects(HIDDEN_PROJECTS_KEY));
  const [defaultWorkspace, setDefaultWorkspace] = useState("");
  const [showSidebar, setShowSidebar] = useState(true);
  const [showLatest, setShowLatest] = useState(false);
  const [engineId, setEngineId] = useState("");
  const [submitting, setSubmitting] = useState(false);
  /** 目录行 `+` 选好的智能体与档位，等第一条消息发出去才真正建会话。 */
  const [pending, setPending] = useState<{ engineId: string; optionPrefs: Record<string, string> } | null>(null);
  const [newSessionProject, setNewSessionProject] = useState<string | null>(null);
  const [removal, setRemoval] = useState<
    { kind: "conversation"; id: string; name: string } |
    { kind: "project"; path: string; name: string } | null
  >(null);
  const submissionInFlight = useRef(false);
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
  useEffect(() => {
    if (!active || !session || session.engineId !== "dsh" || refreshedDshSessions.current.has(session.id)) return;
    const conversationId = session.id;
    refreshedDshSessions.current.add(conversationId);
    void refreshSessionOptions(conversationId).catch((reason: unknown) => {
      refreshedDshSessions.current.delete(conversationId);
      setError(reason instanceof Error ? reason.message : String(reason));
    });
  }, [active, session?.id, session?.engineId]);
  const permission = session?.permission;
  const simulatedPermission = permissionPreview && !permission;
  const notice = session?.notice;
  const mode = session?.options.find((option) => option.kind === "mode");
  const model = session?.options.find((option) => option.kind === "model");
  const effort = session?.options.find((option) => option.kind === "effort");
  const controlsDisabled = !!session && isTurnRunning(session.phase);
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
  const canPrewarm = active && engines.some((item) => item.id === prewarmEngineId && item.status === "ready");
  useEffect(() => {
    if (!canPrewarm) return;
    const timer = window.setTimeout(() => {
      void engineOptions(prewarmEngineId).catch(() => undefined);
    }, 300);
    return () => window.clearTimeout(timer);
  }, [canPrewarm, prewarmEngineId]);

  const orb = session ? visibleOrb(session.phase, session.orb) : null;
  const canSend = draft.trim().length > 0 && !submitting && !(session && isTurnRunning(session.phase));

  useEffect(() => {
    try {
      window.localStorage.setItem(COMPOSER_WIDTH_KEY, String(composerWidth));
    } catch {
      // 存储偏好不可用时仍可调整当前宽度。
    }
  }, [composerWidth]);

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
      return;
    }
    try {
      setSnapshot(await deleteConversation(removal.id));
      if (selectedId === removal.id) onSelect(null);
    } catch (reason) {
      setError(String(reason));
    }
  }

  async function copyText(value: string) {
    try {
      await navigator.clipboard.writeText(value);
    } catch (reason) {
      setError(String(reason));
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
    try {
      // 空路径由后端解析为当前通道的默认工作区。
      const targetWorkspace = session ? undefined : workspace.trim() || undefined;
      const targetEngine = session?.engineId ?? pending?.engineId ?? engineId;
      const kept: Record<string, string> = {};
      for (const option of session?.options ?? []) {
        if (option.current) kept[option.id] = option.current;
      }
      const next = await submitTurn({
        requestId: crypto.randomUUID(),
        text: draft.trim(),
        conversationId: session?.id,
        workspace: targetWorkspace ?? undefined,
        engineId: session ? undefined : targetEngine || undefined,
        // DeepSeek 已有会话以本会话的选项为准。本机偏好用于新会话。
        optionPrefs: session?.engineId === "dsh"
          ? kept
          : pending?.optionPrefs ?? { ...kept, ...rememberedChoices(targetEngine) },
      });
      setSnapshot(next);
      setPending(null);
      const created = session?.id ?? next.sessions[0]?.id ?? null;
      onSelect(created);
      setDraft((current) => current === draft ? "" : current);
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : String(reason));
    } finally {
      submissionInFlight.current = false;
      setSubmitting(false);
    }
  }

  async function stop() {
    if (!session?.turnId) return;
    try {
      setSnapshot(await cancelTurn(session.id, session.turnId));
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : String(reason));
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
    stick.current = element.scrollHeight - element.scrollTop - element.clientHeight < 80;
    setShowLatest(!stick.current);
  }

  useEffect(() => {
    if (!active || !stick.current) return;
    const element = scroller.current;
    if (!element) return;
    element.scrollTop = element.scrollHeight;
  }, [active, session?.messages, session?.phase, session?.permission, orb]);

  useEffect(() => {
    const scroll = scroller.current;
    const column = readingColumn.current;
    const composer = composerDock.current;
    const frame = scroll?.parentElement;
    if (!active || !scroll || !column || !composer || !frame) return;
    const syncLayout = () => {
      const offset = Math.max(148, composer.offsetHeight + 42) + "px";
      if (frame.style.getPropertyValue("--composer-clearance") !== offset) {
        frame.style.setProperty("--composer-clearance", offset);
      }
      if (stick.current) scroll.scrollTop = scroll.scrollHeight;
    };
    const observer = new ResizeObserver(syncLayout);
    observer.observe(scroll);
    observer.observe(column);
    observer.observe(composer);
    syncLayout();
    return () => observer.disconnect();
  }, [active]);

  function jumpToLatest() {
    stick.current = true;
    setShowLatest(false);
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
        onStart={({ engineId: chosen, optionPrefs }) => {
          const target = newSessionProject;
          setNewSessionProject(null);
          if (!target) return;
          setPending({ engineId: chosen, optionPrefs });
          setWorkspace(target);
          if (target !== defaultWorkspace) setOpenedProjects((paths) => (paths.includes(target) ? paths : [...paths, target]));
          openConversation(null);
        }}
      />
      <div className="workspace-conversation">
        <ConversationHeader session={session} sidebarExpanded={showSidebar}
          onToggleSidebar={() => setShowSidebar((shown) => !shown)}
          onCopy={(text) => void copyText(text)} onDelete={requestSessionRemoval} busy={controlsDisabled} />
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
        <div ref={scroller} onScroll={onScroll} className="workspace-thread">
          <div ref={readingColumn} className="workspace-column">
            {session ? (
              <ConversationThread key={session.id} session={session} />
            ) : <ConversationEmptyState />}
            {error ? <p className="composer-note" role="alert">{error}</p> : null}
            {notice && !/^已(?:拒绝)?授权：/.test(notice) ? <p className="composer-note" role="status">{notice}</p> : null}
          </div>
        </div>
        {session && showLatest && (
          <div className="conversation-scroll-latest">
            <Tooltip asChild content="回到最新消息">
              <Button type="button" variant="ghost" size="icon-sm" aria-label="回到最新消息"
                onClick={jumpToLatest} icon={<AppIcon name="chevron-down" size={16} />} />
            </Tooltip>
          </div>
        )}
        <div ref={composerDock} className="workspace-composer">
          <div className="workspace-composer-stack">
            {orb && !permission && !simulatedPermission ? (
              <div className="composer-activity">
                <StatusPill state={orb} label={session?.phaseLabel || "运行中"} />
              </div>
            ) : null}
            <Composer
              value={draft}
              placeholder={session ? "继续问" : "写一条消息"}
              canSend={canSend && !simulatedPermission}
              phase={simulatedPermission ? "waiting_permission" : session?.phase}
              onChange={setDraft}
              onPick={() => void pickWorkspace()}
              allowPick={!session}
              onSend={() => void send()}
              onStop={() => void stop()}
              permissionPrompt={permission ? (
                <PermissionPrompt key={`${session?.id}:${permission.id}`}
                  permission={permission} onAnswer={respondToPermission} />
              ) : simulatedPermission ? (
                <PermissionPrompt key={permissionExample.id} permission={permissionExample}
                  onAnswer={async () => onDismissPermissionPreview()} />
              ) : null}
              leading={
                session ? (
                  mode && <ModePicker mode={mode} disabled={controlsDisabled} onOptionChange={changeOption} />
                ) : <AgentPicker
                  engines={engines}
                  value={pending?.engineId ?? engineId}
                  onChange={(id) => {
                    // 手动换引擎就等于放弃 `+` 弹窗挑好的那套档位。
                    setPending(null);
                    setEngineId(id);
                  }}
                />
              }
              controls={
                session ? (
                  <>
                    <ContextUsageRing tokens={session.contextUsage?.used} capacity={session.contextUsage?.capacity}
                      className="size-6 shrink-0 px-0 [&>span:last-child]:hidden [&>span:first-child]:size-5 [&>span:first-child>svg]:!size-5" />
                    <ModelPicker
                      engineId={session.engineId}
                      model={model}
                      effort={effort}
                      effortHint={!effort ? "当前引擎未提供会话档位" : undefined}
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
        </div>
        </div>
      </div>
    </div>
  );
}
