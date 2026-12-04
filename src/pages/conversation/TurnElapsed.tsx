import { useEffect, useState } from "react";
import { formatTurnElapsed } from "./effects";

export function TurnElapsed({ start, end }: { start: number; end?: number | null }) {
  const [now, setNow] = useState(Date.now);

  useEffect(() => {
    if (end != null) return;
    const tick = () => setNow(Date.now());
    tick();
    const interval = window.setInterval(tick, 250);
    return () => window.clearInterval(interval);
  }, [start, end]);

  return <span className="composer-elapsed">本轮用时 {formatTurnElapsed((end ?? now) - start)}</span>;
}
