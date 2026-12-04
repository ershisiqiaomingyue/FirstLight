import type { CSSProperties } from "react";
import { cn } from "rain-ui";

/**
 * 环形进度条。更新进度统一用它，替代原来的横条 `<progress>`。
 *
 * 由 `pnpm dlx layro-cli add @magicuidesign/animated-circular-progress-bar` 落盘，
 * 相对原始组件只有三处适配：
 * 1. `cn` 改为复用 Rain UI 导出的那份（同一份 clsx + tailwind-merge），不另建 `src/lib/utils.ts`；
 * 2. `delay-(--delay)`、`duration-(--transition-length)` 是 Tailwind v4 语法，项目是 v3，
 *    改成 `delay-[var(--delay)]`、`duration-[var(--transition-length)]`；
 * 3. 补 `showValue`，用来在只有阶段、没有实测百分比的地方只画环不显示数字。
 *
 * 外径和中间数字用调用方的 `className` 覆盖（`cn` 走 tailwind-merge，不会和 `size-40`、`text-2xl` 打架）。
 * 轨道色传 `hsl(var(--muted-foreground) / 0.25)` 这类半透明语义色，比实心 token 更接近参考图里的浅色底环。
 */
interface AnimatedCircularProgressBarProps {
  max?: number;
  min?: number;
  value: number;
  gaugePrimaryColor: string;
  gaugeSecondaryColor: string;
  className?: string;
  /** 是否显示中间的数字。环太小放不下数字时（如按钮内的 16px 环）传 false。 */
  showValue?: boolean;
}

export function AnimatedCircularProgressBar({
  max = 100,
  min = 0,
  value = 0,
  gaugePrimaryColor,
  gaugeSecondaryColor,
  className,
  showValue = true,
}: AnimatedCircularProgressBarProps) {
  const circumference = 2 * Math.PI * 45;
  const percentPx = circumference / 100;
  const currentPercent = Math.round(((value - min) / (max - min)) * 100);

  return (
    <div
      className={cn(
        "relative size-40 text-2xl font-semibold",
        "motion-reduce:[&_circle]:!transition-none",
        className,
      )}
      style={
        {
          "--circle-size": "100px",
          "--circumference": circumference,
          "--percent-to-px": `${percentPx}px`,
          "--gap-percent": "5",
          "--offset-factor": "0",
          "--transition-length": "1s",
          "--transition-step": "200ms",
          "--delay": "0s",
          "--percent-to-deg": "3.6deg",
          transform: "translateZ(0)",
        } as CSSProperties
      }
    >
      <svg fill="none" className="size-full" strokeWidth="2" viewBox="0 0 100 100">
        {currentPercent <= 90 && currentPercent >= 0 && (
          <circle
            cx="50"
            cy="50"
            r="45"
            strokeWidth="10"
            strokeDashoffset="0"
            strokeLinecap="round"
            strokeLinejoin="round"
            className="opacity-100"
            style={
              {
                stroke: gaugeSecondaryColor,
                "--stroke-percent": 90 - currentPercent,
                "--offset-factor-secondary": "calc(1 - var(--offset-factor))",
                strokeDasharray:
                  "calc(var(--stroke-percent) * var(--percent-to-px)) var(--circumference)",
                transform:
                  "rotate(calc(1turn - 90deg - (var(--gap-percent) * var(--percent-to-deg) * var(--offset-factor-secondary)))) scaleY(-1)",
                transition: "all var(--transition-length) ease var(--delay)",
                transformOrigin: "calc(var(--circle-size) / 2) calc(var(--circle-size) / 2)",
              } as CSSProperties
            }
          />
        )}
        <circle
          cx="50"
          cy="50"
          r="45"
          strokeWidth="10"
          strokeDashoffset="0"
          strokeLinecap="round"
          strokeLinejoin="round"
          className="opacity-100"
          style={
            {
              stroke: gaugePrimaryColor,
              "--stroke-percent": currentPercent,
              strokeDasharray:
                "calc(var(--stroke-percent) * var(--percent-to-px)) var(--circumference)",
              transition:
                "var(--transition-length) ease var(--delay),stroke var(--transition-length) ease var(--delay)",
              transitionProperty: "stroke-dasharray,transform",
              transform:
                "rotate(calc(-90deg + var(--gap-percent) * var(--offset-factor) * var(--percent-to-deg)))",
              transformOrigin: "calc(var(--circle-size) / 2) calc(var(--circle-size) / 2)",
            } as CSSProperties
          }
        />
      </svg>
      {showValue && (
        <span
          data-current-value={currentPercent}
          className="animate-in fade-in absolute inset-0 m-auto size-fit delay-[var(--delay)] duration-[var(--transition-length)] ease-linear motion-reduce:animate-none"
        >
          {currentPercent}
        </span>
      )}
    </div>
  );
}
