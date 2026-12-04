/** Structured conversations always use the adapter declared by the agent catalog. */
export type AgentSurface = "chat";

/** Old preferences may still contain `cli` or `app`; both now resolve to ACP chat. */
export function surfaceFor(_engineId: string | null | undefined): AgentSurface {
  return "chat";
}
