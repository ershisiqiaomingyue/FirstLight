// Layro @turbostarter/spokes (Loading UI), MIT License.
// Source: https://github.com/turbostarter/loading-ui/blob/main/src/registry/components/loading-ui/spokes.tsx
import type { ComponentProps } from "react";

export function Spokes({ className, style, ...props }: ComponentProps<"svg">) {
  return (
    <>
      <style>{`
        @keyframes loading-ui-spokes-spin {
          to { transform: rotate(360deg); }
        }
        @media (prefers-reduced-motion: reduce) {
          .firstlight-spokes { animation: none !important; }
        }
      `}</style>
      <svg
        viewBox="0 0 24 24"
        fill="none"
        xmlns="http://www.w3.org/2000/svg"
        className={`firstlight-spokes ${className ?? ""}`}
        style={{
          animationName: "loading-ui-spokes-spin",
          animationDuration: "var(--duration, 1s)",
          animationTimingFunction: "linear",
          animationIterationCount: "infinite",
          ...style,
        }}
        {...props}
      >
        <path
          d="M12 2V6M16.2 7.8L19.1 4.9M18 12H22M16.2 16.2L19.1 19.1M12 18V22M4.9 19.1L7.8 16.2M2 12H6M4.9 4.9L7.8 7.8"
          stroke="currentColor"
          strokeWidth="2"
          strokeLinecap="round"
          strokeLinejoin="round"
        />
      </svg>
    </>
  );
}
