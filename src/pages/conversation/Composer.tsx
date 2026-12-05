import { BorderBeam } from "border-beam";
import { useEffect, useMemo, useRef, useState, type KeyboardEvent, type ReactNode } from "react";
import { AppIcon, Button, Textarea, Tooltip } from "rain-ui";
import { isTurnRunning, promptBeams } from "./effects";
import { filterCommands, slashInsertion, slashItemId, slashQuery, SlashCommandMenu } from "./SlashCommands";
import type { CommandState, SlashCommand } from "./types";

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
  commands,
  onRetryCommands,
  commandPreview,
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
  /** 当前目标的 `/` 指令清单。`null` / 缺省表示引擎没申报，也就不用菜单。 */
  commands?: CommandState | null;
  /** 读清单失败后手动重试。 */
  onRetryCommands?: () => void;
  /**
   * Debug 预览用：带上预览标识（如 `commands-empty`）就把菜单摊开、草稿走本地那份。
   * 传的是标识而不是布尔值——换一个预览标识等于换一份示例数据，草稿和「已关闭」都得跟着重置。
   */
  commandPreview?: string | null;
}) {
  const composing = useRef(false);
  const input = useRef<HTMLTextAreaElement>(null);
  const [highlight, setHighlight] = useState(0);
  // 记住 Esc 是在哪个查询词上按的：草稿一变查询词就变，菜单自然重新弹出来。
  const [dismissed, setDismissed] = useState<string | null>(null);
  /**
   * Debug 预览：清单是示例数据，草稿也用本地那份。预览不能顺手把示例指令填进用户真实
   * 草稿，更不能让回车把示例当消息发出去。
   */
  const previewing = commandPreview != null;
  const [previewDraft, setPreviewDraft] = useState("/");
  const [previewClosed, setPreviewClosed] = useState(false);
  useEffect(() => {
    if (commandPreview == null) return;
    setPreviewDraft("/");
    setPreviewClosed(false);
    setHighlight(0);
  }, [commandPreview]);
  const busy = phase !== undefined && isTurnRunning(phase);

  const text = previewing ? previewDraft : value;
  const query = slashQuery(text);
  const menuOpen = Boolean(commands) && !permissionPrompt
    && (previewing ? !previewClosed : query !== null && dismissed !== query);
  const rows = useMemo(() => {
    const declared = commands?.commands;
    if (!declared) return [];
    return query ? filterCommands(declared, query) : declared;
  }, [commands, query]);
  const active = rows.length === 0 ? -1 : Math.min(highlight, rows.length - 1);

  useEffect(() => { setHighlight(0); }, [query]);

  /** 预览写的是一份本地草稿，真实草稿只走 `onChange`。 */
  function writeDraft(next: string) {
    if (previewing) {
      setPreviewDraft(next);
      return;
    }
    onChange(next);
  }

  /** 选中只是回填草稿：不发送，焦点和光标都回到输入框。 */
  function pick(command: SlashCommand) {
    const text = slashInsertion(command);
    writeDraft(text);
    // 无参数指令回填后仍匹配查询词（/cua-spaces 命中 cua-spaces），不记下来菜单会原地重开、
    // Enter 再次选中同一条而发不出去。等用户再改一个字，查询词变了才重新弹出。
    if (!previewing) setDismissed(slashQuery(text));
    setHighlight(0);
    requestAnimationFrame(() => {
      const element = input.current;
      if (!element) return;
      element.focus();
      element.setSelectionRange(text.length, text.length);
    });
  }

  function closeMenu() {
    if (previewing) {
      setPreviewClosed(true);
      return;
    }
    setDismissed(query);
  }

  function onKeyDown(event: KeyboardEvent<HTMLTextAreaElement>) {
    const typing = !composing.current && !event.nativeEvent.isComposing;
    if (menuOpen && typing) {
      // 没有可选项时不拦方向键：读取中、读失败、未申报、空清单这些状态下光标还要能挪。
      if ((event.key === "ArrowDown" || event.key === "ArrowUp") && rows.length > 0) {
        event.preventDefault();
        const step = event.key === "ArrowDown" ? 1 : -1;
        setHighlight((current) => (Math.min(current, rows.length - 1) + step + rows.length) % rows.length);
        return;
      }
      if (event.key === "Escape") {
        event.preventDefault();
        closeMenu();
        return;
      }
    }
    if (event.key !== "Enter" || event.shiftKey || !typing) return;
    // 菜单里选中时 Enter 只是用这条指令；没有可选项就照常发送，手写的未申报指令也能发走。
    if (menuOpen && active >= 0) {
      event.preventDefault();
      pick(rows[active]);
      return;
    }
    event.preventDefault();
    // 预览里的回车不发送：那些是示例数据，发出去就成了真对话。
    if (previewing) return;
    event.currentTarget.form?.requestSubmit();
  }

  const reducedMotion = useReducedMotion();
  const beams = promptBeams(phase, canSend, reducedMotion);
  const actionLabel = phase === "cancelling" ? "正在停止" : busy ? "停止" : "发送";
  const actionDisabled = busy ? phase === "cancelling" : !canSend;
  return (
    <div className="composer-shell mx-auto w-full">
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
            // 预览里的发送键不改真实对话：示例数据不进引擎。
            if (!busy && canSend && !previewing) onSend();
          }}
        >
          {permissionPrompt ?? <>
            <Textarea
              ref={input}
              value={text}
              placeholder={placeholder}
              aria-label="消息"
              aria-expanded={menuOpen}
              aria-controls={menuOpen ? "composer-slash-menu" : undefined}
              aria-activedescendant={menuOpen && active >= 0 ? slashItemId(rows[active].name) : undefined}
              className="composer-input resize-none border-0 bg-transparent px-0 py-1 text-sm text-foreground shadow-none focus-visible:shadow-none"
              onChange={(event) => writeDraft(event.target.value)}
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
      {menuOpen && commands ? (
        <SlashCommandMenu
          state={commands}
          rows={rows}
          query={query ?? ""}
          active={active}
          onActiveChange={setHighlight}
          onPick={pick}
          onRetry={() => onRetryCommands?.()}
          onDismiss={closeMenu}
        />
      ) : null}
    </div>
  );
}
