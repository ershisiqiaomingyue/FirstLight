import { open } from "@tauri-apps/plugin-dialog";
import { useEffect, useRef, useState } from "react";
import { Alert, AlertDescription } from "rain-ui";
import {
  answerPermission,
  cancelTurn,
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
import { AgentPicker, SessionControls } from "./pickers";
import { WorkspaceSidebar, workspaceName } from "./sidebar/WorkspaceSidebar";
import { chatEngines, subscribeAgentModes } from "../settings/agentMode";
import type { Snapshot } from "./types";
import "./conversation.css";

export function ConversationPage({ active, preview, beamEnabled, selectedId, onSelect }: {
  active: boolean;
  preview: boolean;
  beamEnabled: boolean;
  selectedId: string | null;
  onSelect: (id: string | null) => void;
}) {
  const [snapshot, setSnapshot] = useState<Snapshot | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [draft, setDraft] = useState("");
  const [workspace, setWorkspace] = useState("");
  const [openedProjects, setOpenedProjects] = useState<string[]>([]);
  const [engineId, setEngineId] = useState("");
  const [submitting, setSubmitting] = useState(false);
  const submissionInFlight = useRef(false);
  const skipSave = useRef(true);
  const scroller = useRef<HTMLDivElement>(null);
  const stick = useRef(true);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    loadSnapshot().then(setSnapshot).catch((reason: unknown) => {
      setError(reason instanceof Error ? reason.message : String(reason));
    });
    watchSnapshot(setSnapshot).then((stop) => {
      unlisten = stop;
    }).catch((reason: unknown) => {
      setError(reason instanceof Error ? reason.message : String(reason));
    });
    return () => unlisten?.();
  }, []);

  const session = snapshot?.sessions.find((item) => item.id === selectedId) ?? null;
  // 设置里把某个智能体改成「CLI」，这里就不再列它。
  const engines = chatEngines(snapshot?.engines ?? []);

  const [, bumpAgentModes] = useState(0);
  useEffect(() => subscribeAgentModes(() => bumpAgentModes((value) => value + 1)), []);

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

  const engine = engines.find((item) => item.id === (session?.engineId ?? engineId));
  const orb = session ? visibleOrb(session.phase, session.orb) : null;
  const canSend = draft.trim().length > 0 && !submitting && !(session && isTurnRunning(session.phase));

  async function pickWorkspace() {
    try {
      const picked = await open({ directory: true, multiple: false, title: "选择工作区" });
      if (typeof picked !== "string") return null;
      setWorkspace(picked);
      setOpenedProjects((paths) => paths.includes(picked) ? paths : [...paths, picked]);
      return picked;
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : String(reason));
      return null;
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
      // 没选过目录就直接发：后端会把空工作区落到主目录，别在发送途中弹系统选择框。
      const targetWorkspace = session ? undefined : workspace.trim() || undefined;
      const targetEngine = session?.engineId ?? engineId;
      const next = await submitTurn({
        requestId: crypto.randomUUID(),
        text: draft.trim(),
        conversationId: session?.id,
        workspace: targetWorkspace ?? undefined,
        engineId: session ? undefined : engineId || undefined,
        // 新会话一连上就套用这台引擎上次的档位：默认模型不一定可用，先切好再发。
        optionPrefs: session ? undefined : rememberedChoices(targetEngine),
      });
      setSnapshot(next);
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
    <div className="conversation-page" hidden={!active}>
      <WorkspaceSidebar
        sessions={snapshot?.sessions ?? []}
        openedProjects={openedProjects}
        selectedId={session?.id}
        preview={preview}
        onOpen={openConversation}
        onAddProject={async () => {
          if (await pickWorkspace()) openConversation(null);
        }}
      />
      <div className="workspace-conversation">
        <div ref={scroller} onScroll={onScroll} className="workspace-thread">
          <div className="mx-auto flex min-h-full w-full max-w-3xl flex-col px-6 py-6">
            {session ? (
              <>
                <header className="mb-6">
                  <h1 className="truncate text-base font-medium text-foreground">{session.title}</h1>
                  <p className="mt-1 truncate text-xs text-muted-foreground">
                    {workspaceName(session.workspace)} · {session.engineName}
                    {!orb && session.phaseLabel ? ` · ${session.phaseLabel}` : ""}
                  </p>
                </header>
                <ConversationThread session={session} orb={orb} onAnswer={respondToPermission} />
              </>
            ) : <ConversationEmptyState />}
          </div>
        </div>
        <div className="workspace-composer">
          <div className="mx-auto flex w-full max-w-3xl flex-col gap-2">
            {error ? <Alert variant="destructive"><AlertDescription>{error}</AlertDescription></Alert> : null}
            {/* 引擎自己的说明（失败原因、用量行）。之前只存不显示，出错看起来像没反应。 */}
            {session?.notice ? (
              <p className="px-1 text-xs text-muted-foreground" role="status">
                {session.notice}
              </p>
            ) : null}
            <Composer
              value={draft}
              placeholder={session ? "继续问" : "写一条消息"}
              canSend={canSend}
              beamEnabled={beamEnabled}
              phase={session?.phase}
              onChange={setDraft}
              onPick={() => void pickWorkspace()}
              allowPick={!session}
              onSend={() => void send()}
              onStop={() => void stop()}
              leading={
                <AgentPicker
                  engines={engines}
                  value={session?.engineId ?? engineId}
                  // 会话建好之后引擎就跟着会话走：换引擎等于换会话，这一版先锁住。
                  disabled={Boolean(session)}
                  onChange={setEngineId}
                />
              }
              controls={
                session ? (
                  <SessionControls
                    session={session}
                    engineName={session.engineName}
                    // 一轮还没跑完就换档，容易和正在进行的回复打架，先只让空闲时改。
                    disabled={isTurnRunning(session.phase)}
                    onOptionChange={(optionId, value) => void changeOption(optionId, value)}
                  />
                ) : null
              }
            />
          </div>
        </div>
      </div>
    </div>
  );
}
