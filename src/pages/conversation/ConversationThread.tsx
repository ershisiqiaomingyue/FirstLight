import { BotAvatar } from "bot-avatars";
import { DistortionWave } from "distortion-waves";
import { useEffect, useRef, useState } from "react";
import { AppIcon, Button, UICard } from "rain-ui";
import { ThinkingOrb } from "thinking-orbs";
import { isTurnRunning, type OrbName } from "./effects";
import type { ChatMessage, Session } from "./types";

export function ConversationEmptyState() {
  return (
    <div className="workspace-welcome">
      <div className="mb-4">
        <BotAvatar type="clover" state="default" size={96} aria-label="FirstLight Bot" />
      </div>
      <h1>开始一段对话</h1>
    </div>
  );
}

export function ConversationThread({
  session,
  orb,
  onAnswer,
}: {
  session: Session;
  orb: OrbName | null;
  onAnswer: (choice: "allow" | "deny") => void;
}) {
  const hideLiveTool = session.phase === "tool";
  const running = isTurnRunning(session.phase);
  const blocks = toBlocks(session.messages, hideLiveTool);
  const last = blocks[blocks.length - 1];
  return (
    <div className="flex flex-col gap-4">
      {blocks.map((block) => {
        if (block.kind === "thought") {
          // 思考过程单独成块、默认折起来，否则它和正文连成一大段，
          // 看着像回答里混了自言自语。
          return (
            <ThoughtBlock
              key={block.id}
              text={block.text}
              running={running && block === last}
            />
          );
        }
        if (block.kind === "user") {
          return (
            <div key={block.id} className="flex justify-end">
              <div className="max-w-xl whitespace-pre-wrap rounded-panel bg-secondary px-3 py-2 text-sm leading-relaxed text-foreground">
                {block.text}
              </div>
            </div>
          );
        }
        if (block.kind === "tool") {
          return (
            <div key={block.id} className="flex items-center gap-2 text-sm text-muted-foreground">
              <AppIcon name="folder" className="size-3.5" />
              <span>{block.text}</span>
            </div>
          );
        }
        return (
          <p key={block.id} className="max-w-2xl whitespace-pre-wrap text-sm leading-relaxed text-foreground">
            {block.text}
          </p>
        );
      })}
      {orb ? (
        <div className="flex items-center gap-2 text-xs text-muted-foreground" role="status">
          {/* 旁边的文字已经说了当前在做什么，读屏再念一遍 orb 只是重复。 */}
          <ThinkingOrb state={orb} size={20} theme="auto" aria-hidden="true" />
          <span>{session.phaseLabel}</span>
        </div>
      ) : null}
      {session.permission ? <PermissionCard permission={session.permission} onAnswer={onAnswer} /> : null}
    </div>
  );
}

/** 渲染用的块：连续的同一条思考流合并成一段，别一个 chunk 一段。 */
interface Block {
  kind: string;
  id: string;
  text: string;
}

function toBlocks(messages: ChatMessage[], hideLiveTool: boolean): Block[] {
  const blocks: Block[] = [];
  for (const message of messages) {
    if (!message.text) continue;
    if (hideLiveTool && message.kind === "tool") continue;
    const previous = blocks[blocks.length - 1];
    if (message.kind === "thought" && previous?.kind === "thought") {
      previous.text += message.text;
      continue;
    }
    blocks.push({ kind: message.kind, id: message.id, text: message.text });
  }
  return blocks;
}

function ThoughtBlock({ text, running }: { text: string; running: boolean }) {
  // 跑到一半时先展开，让用户看得见引擎在想什么；跑完了收起主动权交给用户。
  const [open, setOpen] = useState(running);
  return (
    <div className="flex flex-col gap-1">
      <button
        type="button"
        onClick={() => setOpen((value) => !value)}
        aria-expanded={open}
        className="inline-flex w-fit items-center gap-1 rounded-full text-xs text-muted-foreground transition-colors hover:text-foreground focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
      >
        <AppIcon name={open ? "chevron-down" : "chevron-right"} className="size-3" aria-hidden="true" />
        {running ? "正在思考" : "思考过程"}
      </button>
      {open ? (
        <p className="max-w-2xl whitespace-pre-wrap border-l border-border pl-3 text-xs leading-relaxed text-muted-foreground">
          {text}
        </p>
      ) : null}
    </div>
  );
}

function PermissionCard({
  permission,
  onAnswer,
}: {
  permission: Session["permission"] & object;
  onAnswer: (choice: "allow" | "deny") => void;
}) {
  const [choice, setChoice] = useState<"allow" | "deny" | null>(null);
  const sent = useRef(false);

  useEffect(() => {
    setChoice(null);
    sent.current = false;
  }, [permission.id]);

  return (
    <DistortionWave
      revealed={choice !== null}
      type="vertical"
      palette="mono"
      className="max-w-xl"
      style={{ borderRadius: 14 }}
      onFinish={(revealed) => {
        if (revealed && choice && !sent.current) {
          sent.current = true;
          onAnswer(choice);
        }
      }}
      revealedContent={(
        <UICard className="bg-card p-4 text-sm text-foreground">
          {choice === "allow" ? "已允许本次" : "已拒绝"} · {permission.path}
        </UICard>
      )}
    >
      <UICard className="bg-card p-4">
        <div className="text-sm font-medium text-foreground">需要授权</div>
        <p className="mt-1 text-sm leading-relaxed text-muted-foreground">{permission.detail}</p>
        <p className="mt-2 font-mono text-xs text-foreground">{permission.path}</p>
        <div className="mt-4 flex gap-2">
          <Button variant="primary" onClick={() => setChoice("allow")}>允许本次</Button>
          <Button onClick={() => setChoice("deny")}>拒绝</Button>
        </div>
      </UICard>
    </DistortionWave>
  );
}
