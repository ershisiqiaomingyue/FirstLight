const ACTIVE = new Set(["starting", "composing", "tool", "cancelling"]);
const ANIMATED = new Set(["starting", "composing", "tool"]);

const ORB_STATES = [
  "working",
  "searching",
  "solving",
  "listening",
  "connecting",
  "weaving",
  "composing",
  "breathing",
  "shaping",
] as const;

export type OrbName = (typeof ORB_STATES)[number];

export function isTurnRunning(phase: string): boolean {
  return ACTIVE.has(phase) || phase === "waiting_permission";
}

export function promptBeams(phase: string | undefined, canSend: boolean, reducedMotion: boolean) {
  const active = !reducedMotion && (canSend || (phase !== undefined && ANIMATED.has(phase)));
  return { composer: active, action: active };
}

export function visibleOrb(phase: string, orb: string): OrbName | null {
  if (phase === "waiting_permission") return "listening";
  if (!ACTIVE.has(phase)) return null;
  return (ORB_STATES as readonly string[]).includes(orb) ? (orb as OrbName) : "working";
}

export function sessionMarker(phase: string): string | null {
  if (phase === "waiting_permission") return "待审批";
  if (ACTIVE.has(phase)) return "运行中";
  return null;
}
