import { useEffect, useRef, useState } from "react";
import { MessageMarkdown } from "./MessageMarkdown";

const segmenter = new Intl.Segmenter(undefined, { granularity: "grapheme" });
const frameInterval = 24;
const catchUpFrames = 24;

// Response Stream's typewriter pattern, driven by the accumulated reply from ACP.
export function ResponseStream({ text, plain = false }: { text: string; plain?: boolean }) {
  const [displayed, setDisplayed] = useState("");
  const visible = useRef("");
  const lastFrame = useRef(0);

  useEffect(() => {
    const motion = window.matchMedia("(prefers-reduced-motion: reduce)");
    const segments = segmenter.segment(text);
    let frame = 0;

    function reveal(next: string) {
      visible.current = next;
      setDisplayed(next);
    }

    function advance(now: number) {
      if (now - lastFrame.current >= frameInterval) {
        lastFrame.current = now;
        let end = visible.current.length;
        // Catch up to bursts while keeping normal chunks at one character per step.
        const count = Math.ceil((text.length - end) / catchUpFrames);
        for (let index = 0; index < count && end < text.length; index++) {
          const segment = segments.containing(end);
          end = segment ? segment.index + segment.segment.length : text.length;
        }
        reveal(text.slice(0, end));
      }
      if (visible.current.length < text.length) frame = requestAnimationFrame(advance);
    }

    function sync() {
      cancelAnimationFrame(frame);
      if (motion.matches || !text.startsWith(visible.current)) {
        reveal(text);
      } else if (visible.current.length < text.length) {
        frame = requestAnimationFrame(advance);
      }
    }

    sync();
    motion.addEventListener("change", sync);
    return () => {
      cancelAnimationFrame(frame);
      motion.removeEventListener("change", sync);
    };
  }, [text]);

  const current = text.startsWith(displayed) ? displayed : text;
  return plain ? <>{current.trimEnd()}</> : <MessageMarkdown text={current} />;
}
