import { ThinkingOrb } from "thinking-orbs";
import type { OrbName } from "./effects";

export function StatusPill({
  state,
  label,
  size = "content",
}: {
  state: OrbName;
  label: string;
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
    <span className="agent-status-pill" role="status">
      <ThinkingOrb state={state} size={20} theme="auto" aria-hidden="true" />
      <span>{label}</span>
    </span>
  );
}
