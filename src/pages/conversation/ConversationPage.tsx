import { ask, open } from "@tauri-apps/plugin-dialog";
import { useEffect, useRef, useState } from "react";
import { Alert, AlertDescription, AppIcon, Button, ContextUsageRing, DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from "rain-ui";
import {
  answerPermission,
  cancelTurn,
  deleteConversation,
  loadDefaultWorkspace,
  loadSnapshot,
  saveDraft,
  setSessionOption,
  submitTurn,
  watchSnapshot,
} from "./api";
import { Composer } from "./Composer";
import { ConversationEmptyState, ConversationThread } from "./ConversationThread";
import { isTurnRunning, visibleOrb } from "./effects";
import { rememberedChoices, rememberChoice } from "./enginePrefs";
import { NewSessionDialog } from "./NewSessionDialog";
import { AgentPicker, ModePicker, ModelPicker } from "./pickers";
import { WorkspaceSidebar } from "./sidebar/WorkspaceSidebar";
import { chatEngines, subscribeAgentModes } from "../settings/agentMode";
import type { Session, Snapshot } from "./types";
import "./conversation.css";

/** 侧栏的「项目」是用户自己打开的目录，跟会话无关，所以自己存一份。 */
const PROJECTS_KEY = "firstlight.opened-projects";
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

export function ConversationPage({ active, preview, selectedId, onSelect }: {
  active: boolean;
  preview: boolean;
  selectedId: string | null;
  onSelect: (id: string | null) => void;
}) {
  const [snapshot, setSnapshot] = useState<Snapshot | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [draft, setDraft] = useState("");
  const [workspace, setWorkspace] = useState("");
  const [openedProjects, setOpenedProjects] = useState<string[]>(loadProjects);
  const [hiddenProjects, setHiddenProjects] = useState(() => loadProjects(HIDDEN_PROJECTS_KEY));
  const [defaultWorkspace, setDefaultWorkspace] = useState("");
  const [showSidebar, setShowSidebar] = useState(true);
  const [engineId, setEngineId] = useState("");
  const [submitting, setSubmitting] = useState(false);
  /** 目录行 `+` 选好的智能体与档位，等第一条消息发出去才真正建会话。 */
  const [pending, setPending] = useState<{ engineId: string; optionPrefs: Record<string, string> } | null>(null);
  const [newSessionProject, setNewSessionProject] = useState<string | null>(null);
  const submissionInFlight = useRef(false);
  const skipSave = useRef(true);
  const scroller = useRef<HTMLDivElement>(null);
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
  const mode = session?.options.find((option) => option.kind === "mode");
  const model = session?.options.find((option) => option.kind === "model");
  const effort = session?.options.find((option) => option.kind === "effort");
  const controlsDisabled = !!session && isTurnRunning(session.phase);
  // 设置里把某个智能体改成「CLI」，这里就不再列它。
  const engines = chatEngines(snapshot?.engines ?? []);

  const [, bumpAgentModes] = useState(0);
  useEffect(() => subscribeAgentModes(() => bumpAgentModes((value) => value + 1)), []);

  useEffect(() => saveProjects(openedProjects), [openedProjects]);
  useEffect(() => saveProjects(hiddenProjects, HIDDEN_PROJECTS_KEY), [hiddenProjects]);

  // 没主动选过就用第一个能对话的引擎，免得空着选择器、发送时才报「未就绪」。
  useEffect(() => {
    if (engineId) return;
    const ready = engines.find((item) => item.status === "ready");
    if (ready) setEngineId(ready.id);
  }, [engines, engineId]);

  useEffect(() => {
    stick.current = true;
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
  const orb = session ? visibleOrb(session.phase, session.orb) : null;
  const canSend = draft.trim().length > 0 && !submitting && !(session && isTurnRunning(session.phase));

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

  async function removeSession(item: Session) {
    try {
      if (!await ask(`删除「${item.title}」？`, { title: "删除对话", kind: "warning" })) return;
      setSnapshot(await deleteConversation(item.id));
      if (selectedId === item.id) onSelect(null);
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
      const next = await submitTurn({
        requestId: crypto.randomUUID(),
        text: draft.trim(),
        conversationId: session?.id,
        workspace: targetWorkspace ?? undefined,
        engineId: session ? undefined : targetEngine || undefined,
        // 新会话一连上就套用档位：`+` 弹窗里挑的优先，没挑过就用这台引擎上次的。
        optionPrefs: session ? undefined : { ...rememberedChoices(targetEngine), ...pending?.optionPrefs },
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
      const options = await setSessionOption({ conversationId, optionId, value });
      // 引擎认了才记：切换被拒还记下来，下次新建会话会套一个同样会被拒的值。
      rememberChoice(session.engineId, optionId, value);
      setSnapshot((current) =>
        current
          ? {
              ...current,
              sessions: current.sessions.map((item) =>
                item.id === conversationId ? { ...item, options } : item,
              ),
            }
          : current,
      );
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : String(reason));
    }
  }

  function onScroll() {
    const element = scroller.current;
    if (!element) return;
    stick.current = element.scrollHeight - element.scrollTop - element.clientHeight < 80;
  }

  useEffect(() => {
    if (!active || !stick.current) return;
    const element = scroller.current;
    if (!element) return;
    element.scrollTop = element.scrollHeight;
  }, [active, session?.messages, session?.phase, session?.permission, orb]);

  function openConversation(id: string | null) {
    stick.current = true;
    onSelect(id);
  }

  function respondToPermission(choice: "allow" | "deny") {
    if (!session?.turnId || !session.permission) return;
    answerPermission({
      conversationId: session.id,
      turnId: session.turnId,
      permissionId: session.permission.id,
      choice,
    }).catch((reason: unknown) => {
      setError(reason instanceof Error ? reason.message : String(reason));
    });
  }

  return (
    <div className="conversation-page" hidden={!active} data-sidebar-hidden={!showSidebar && !!session}>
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
        onRemoveProject={removeProject}
        onDeleteSession={(item) => void removeSession(item)}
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
        {session && <header className="conversation-header">
          <AppIcon name="folder" size={16} aria-hidden />
          <h1 className="min-w-0 flex-1 truncate text-sm font-medium" title={session.title}>{session.title}</h1>
          <DropdownMenu>
            <DropdownMenuTrigger asChild>
              <Button variant="ghost" size="icon-xs" aria-label="对话操作" icon={<AppIcon name="more" />} />
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end">
              <DropdownMenuItem onSelect={() => void copyText(session.title)}>复制标题</DropdownMenuItem>
              <DropdownMenuItem disabled={controlsDisabled} onSelect={() => void removeSession(session)}>删除对话</DropdownMenuItem>
            </DropdownMenuContent>
          </DropdownMenu>
          <Button variant="ghost" size="icon-xs" aria-label="复制对话内容" title="复制对话内容"
            icon={<AppIcon name="copy" />} onClick={() => void copyText(session.messages
              .filter((message) => message.kind === "user" || message.kind === "assistant")
              .map((message) => message.text).join("\n\n"))} />
          <Button variant="ghost" size="icon-xs" aria-label="对话侧栏" aria-pressed={showSidebar}
            title={showSidebar ? "隐藏对话侧栏" : "显示对话侧栏"}
            icon={<AppIcon name="panel-left" />} onClick={() => setShowSidebar((shown) => !shown)} />
        </header>}
        <div ref={scroller} onScroll={onScroll} className="workspace-thread">
          <div className="mx-auto flex min-h-full w-full max-w-3xl flex-col px-6 py-6">
            {session ? (
              <>
                <ConversationThread session={session} orb={orb} onAnswer={respondToPermission} />
              </>
            ) : <ConversationEmptyState />}
          </div>
        </div>
        <div className="workspace-composer">
          <div className="mx-auto flex w-full max-w-3xl flex-col gap-2">
            {error ? <Alert variant="destructive"><AlertDescription>{error}</AlertDescription></Alert> : null}
            {session?.notice ? (
              <p className="px-1 text-xs text-muted-foreground" role="status">
                {session.notice}
              </p>
            ) : null}
            <Composer
              value={draft}
              placeholder={session ? "继续问" : "写一条消息"}
              canSend={canSend}
              phase={session?.phase}
              onChange={setDraft}
              onPick={() => void pickWorkspace()}
              allowPick={!session}
              onSend={() => void send()}
              onStop={() => void stop()}
              leading={
                session ? (
                  <>
                    {mode && <ModePicker mode={mode} disabled={controlsDisabled} onOptionChange={changeOption} />}
                    <ContextUsageRing tokens={session.contextUsage?.used} capacity={session.contextUsage?.capacity}
                      className="shrink-0 [&>span:last-child]:hidden" />
                  </>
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
                  <ModelPicker
                    engineId={session.engineId}
                    model={model}
                    effort={effort}
                    effortHint={!effort ? "当前引擎未提供会话档位" : undefined}
                    disabled={controlsDisabled}
                    onOptionChange={(optionId, value) => void changeOption(optionId, value)}
                  />
                ) : (
                  <Button variant="ghost" size="icon-xs" aria-label="配置模型与思考强度"
                    title="配置模型与思考强度" icon={<AppIcon name="sliders" />}
                    disabled={!workspace && !defaultWorkspace}
                    onClick={() => setNewSessionProject(workspace || defaultWorkspace)} />
                )
              }
            />
          </div>
        </div>
      </div>
    </div>
  );
}
