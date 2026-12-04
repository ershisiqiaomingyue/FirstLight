import type { ReactNode } from "react";
import { ThinkingOrb } from "thinking-orbs";
import type { OrbName } from "./effects";

export function StatusPill({
  state,
  label,
  children,
  size = "content",
}: {
  state: OrbName;
  label: string;
  children?: ReactNode;
  size?: "nav" | "content";
}) {
  if (size === "nav") {
    return (
      <span className="agent-status-icon" role="img" aria-label={label}>
        <ThinkingOrb state={state} size={20} theme="auto" aria-hidden="true" style={{ width: 14, height: 14 }} />
      </span>
    );
  }
  return (
    <span className="agent-status-pill">
      <ThinkingOrb state={state} size={20} theme="auto" aria-hidden="true" />
      <span className="agent-status-label" role="status">{label}</span>
      {children}
    </span>
  );
}
