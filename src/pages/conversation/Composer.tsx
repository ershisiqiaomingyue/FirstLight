import { BorderBeam } from "border-beam";
import { useEffect, useRef, useState, type KeyboardEvent, type ReactNode } from "react";
import { AppIcon, Button, Textarea, Tooltip } from "rain-ui";
import { isTurnRunning, promptBeams } from "./effects";

function useReducedMotion() {
  const query = "(prefers-reduced-motion: reduce)";
  const [reduced, setReduced] = useState(() => window.matchMedia(query).matches);
  useEffect(() => {
    const preference = window.matchMedia(query);
    const update = () => setReduced(preference.matches);
    preference.addEventListener("change", update);
    update();
    return () => preference.removeEventListener("change", update);
  }, []);
  return reduced;
}

export function Composer({
  value,
  placeholder,
  canSend,
  phase,
  onChange,
  onPick,
  onSend,
  onStop,
  allowPick,
  leading,
  controls,
  permissionPrompt,
}: {
  value: string;
  placeholder: string;
  canSend: boolean;
  phase: string | undefined;
  onChange: (value: string) => void;
  onPick: () => void;
  onSend: () => void;
  onStop: () => void;
  allowPick: boolean;
  /** 智能体选择器，跟「选择目录」一起排在左边：名字长短不一时右边才有余量。 */
  leading?: ReactNode;
  /** 模式 / 模型 / 思考强度选择器，排在发送键左边。 */
  controls?: ReactNode;
  permissionPrompt?: ReactNode;
}) {
  const composing = useRef(false);
  const busy = phase !== undefined && isTurnRunning(phase);

  function onKeyDown(event: KeyboardEvent<HTMLTextAreaElement>) {
    if (event.key !== "Enter" || event.shiftKey || composing.current || event.nativeEvent.isComposing) return;
    event.preventDefault();
    event.currentTarget.form?.requestSubmit();
  }

  const reducedMotion = useReducedMotion();
  const beams = promptBeams(phase, canSend, reducedMotion);
  const actionLabel = phase === "cancelling" ? "正在停止" : busy ? "停止" : "发送";
  const actionDisabled = busy ? phase === "cancelling" : !canSend;
  return (
    <BorderBeam
      active={beams.composer}
      theme="dark"
      strength={0.65}
      borderRadius={28}
      className="mx-auto w-full"
      data-prompt-beam="composer"
    >
      <form
        className="prompt-form"
        onSubmit={(event) => {
          event.preventDefault();
          if (!busy && canSend) onSend();
        }}
      >
        {permissionPrompt ?? <>
          <Textarea
            value={value}
            placeholder={placeholder}
            aria-label="消息"
            className="composer-input resize-none border-0 bg-transparent px-0 py-1 text-sm text-foreground shadow-none focus-visible:shadow-none"
            onChange={(event) => onChange(event.target.value)}
            onKeyDown={onKeyDown}
            onCompositionStart={() => { composing.current = true; }}
            onCompositionEnd={() => { composing.current = false; }}
          />
          <div className="mt-2 flex items-center justify-between gap-2">
            <div className="flex min-w-0 items-center gap-1.5">
              <Tooltip asChild content={allowPick ? "选择目录" : "当前对话已固定工作目录"}>
              <span className="inline-flex shrink-0" tabIndex={allowPick ? undefined : 0}>
              <Button
                type="button"
                variant="secondary"
                icon={<AppIcon name="plus" />}
                aria-label="选择目录"
                disabled={!allowPick}
                onClick={onPick}
                className="prompt-control rounded-full shadow-none shrink-0"
              />
              </span>
              </Tooltip>
              {leading}
            </div>
            <div className="flex min-w-0 shrink-0 items-center justify-end gap-1.5">
              {controls}
              <BorderBeam
                active={beams.action}
                size="pulse-inner"
                theme="dark"
                strength={0.85}
                borderRadius={16}
                className="inline-flex size-8 shrink-0"
                data-prompt-beam="action"
              >
                <Tooltip asChild content={!busy && !canSend ? "输入消息后发送" : actionLabel}>
                <span className="inline-flex size-8" tabIndex={actionDisabled ? 0 : undefined}>
                <Button
                  type={busy ? "button" : "submit"}
                  variant="secondary"
                  size="icon"
                  icon={<AppIcon name={busy ? "square-fill" : "send"} className="size-4" aria-hidden="true" />}
                  aria-label={actionLabel}
                  disabled={actionDisabled}
                  onClick={busy ? onStop : undefined}
                  className={!busy && canSend ? "prompt-action prompt-action-ready" : "prompt-action"}
                />
                </span>
                </Tooltip>
              </BorderBeam>
            </div>
          </div>
        </>}
      </form>
    </BorderBeam>
  );
}
