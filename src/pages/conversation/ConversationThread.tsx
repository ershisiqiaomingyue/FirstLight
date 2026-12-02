import { BotAvatar } from "bot-avatars";
import { DistortionWave } from "distortion-waves";
import { useEffect, useRef, useState } from "react";
import { AppIcon, Button, UICard } from "rain-ui";
import { ThinkingOrb } from "thinking-orbs";
import type { OrbName } from "./effects";
import type { Session } from "./types";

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
  return (
    <div className="flex flex-col gap-4">
      {session.messages.filter((message) => message.text && !(hideLiveTool && message.kind === "tool")).map((message) => {
        if (message.kind === "user") {
          return (
            <div key={message.id} className="flex justify-end">
              <div className="max-w-xl whitespace-pre-wrap rounded-panel bg-secondary px-3 py-2 text-sm leading-relaxed text-foreground">
                {message.text}
              </div>
            </div>
          );
        }
        if (message.kind === "tool") {
          return (
            <div key={message.id} className="flex items-center gap-2 text-sm text-muted-foreground">
              <AppIcon name="folder" className="size-3.5" />
              <span>{message.text}</span>
            </div>
          );
        }
        return (
          <p key={message.id} className="max-w-2xl whitespace-pre-wrap text-sm leading-relaxed text-foreground">
            {message.text}
          </p>
        );
      })}
      {orb ? (
        <div className="flex items-center gap-3 text-sm text-muted-foreground">
          <ThinkingOrb state={orb} size={64} theme="dark" aria-label={session.phaseLabel} />
          <span>{session.phaseLabel}</span>
        </div>
      ) : null}
      {session.permission ? <PermissionCard permission={session.permission} onAnswer={onAnswer} /> : null}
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
