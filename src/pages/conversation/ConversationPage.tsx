import { open } from "@tauri-apps/plugin-dialog";
import { useEffect, useRef, useState } from "react";
import { Alert, AlertDescription } from "rain-ui";
import { answerPermission, cancelTurn, loadSnapshot, saveDraft, submitTurn, watchSnapshot } from "./api";
import { Composer } from "./Composer";
import { ConversationEmptyState, ConversationThread } from "./ConversationThread";
import { isTurnRunning, visibleOrb } from "./effects";
import { WorkspaceSidebar, workspaceName } from "./sidebar/WorkspaceSidebar";
import type { Snapshot } from "./types";
import "./conversation.css";

const defaultEngineId = "mock";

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

  const engine = snapshot?.engines.find((item) => item.id === defaultEngineId);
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
      const targetWorkspace = session ? undefined : workspace || await pickWorkspace();
      if (!session && !targetWorkspace) return;
      const next = await submitTurn({
        requestId: crypto.randomUUID(),
        text: draft.trim(),
        conversationId: session?.id,
        workspace: targetWorkspace ?? undefined,
        engineId: session ? undefined : defaultEngineId,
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
            />
          </div>
        </div>
      </div>
    </div>
  );
}
