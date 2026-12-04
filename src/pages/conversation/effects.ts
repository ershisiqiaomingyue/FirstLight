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

export function formatTurnElapsed(milliseconds: number): string {
  const total = Math.floor(Math.max(0, milliseconds) / 1000);
  const hours = Math.floor(total / 3600);
  const minutes = Math.floor(total / 60) % 60;
  const seconds = total % 60;
  if (hours) return `${hours}小时 ${minutes}分 ${seconds}秒`;
  if (minutes) return `${minutes}分 ${seconds}秒`;
  return `${seconds}秒`;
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
