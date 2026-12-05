import { useEffect, useRef } from "react";
import { AppIcon, Button, Spinner } from "rain-ui";
import type { CommandState, SlashCommand } from "./types";

/**
 * 草稿要不要弹 `/` 菜单。
 *
 * 只有整条草稿是「/ + 一串不含空白也不含斜杠的词」才算在挑指令：正文中间的斜杠、
 * `/usr/bin` 这类路径、以及已经带了参数（`/review main`）都不弹，避免误选。
 */
export function slashQuery(value: string): string | null {
  const match = /^\/([^\s/]*)$/.exec(value);
  return match ? match[1] : null;
}

/** 过滤 + 排序：名字前缀命中排最前，其次名字包含，最后才是描述命中。 */
export function filterCommands(commands: SlashCommand[], query: string): SlashCommand[] {
  const needle = query.trim().toLowerCase();
  if (!needle) return commands;
  const scored: { command: SlashCommand; rank: number }[] = [];
  for (const command of commands) {
    const name = command.name.toLowerCase();
    const rank = name.startsWith(needle)
      ? 0
      : name.includes(needle)
        ? 1
        : command.description.toLowerCase().includes(needle)
          ? 2
          : -1;
    if (rank >= 0) scored.push({ command, rank });
  }
  scored.sort((left, right) => left.rank - right.rank || left.command.name.localeCompare(right.command.name));
  return scored.map((entry) => entry.command);
}

/** 选中一条指令后填进草稿的文本：要参数的补一个空格，光标直接落在参数位。 */
export function slashInsertion(command: SlashCommand): string {
  return command.needsInput ? `/${command.name} ` : `/${command.name}`;
}

export function slashItemId(name: string): string {
  return `composer-slash-${name.replace(/[^\w-]/g, "-")}`;
}

/**
 * 输入区的 `/` 指令菜单。
 *
 * 只负责「长什么样」和指针选择；过滤、高亮和键盘都在 `Composer` 里，因为查询词就是
 * 草稿本身、焦点也必须留在输入框。选中只回填草稿，不发送。
 */
export function SlashCommandMenu({
  state,
  rows,
  query,
  active,
  onActiveChange,
  onPick,
  onRetry,
  onDismiss,
}: {
  state: CommandState;
  /** 已经按 `query` 过滤好的行。 */
  rows: SlashCommand[];
  query: string;
  /** 当前高亮的行下标，`-1` 表示没有可选项。 */
  active: number;
  onActiveChange: (index: number) => void;
  onPick: (command: SlashCommand) => void;
  onRetry: () => void;
  onDismiss: () => void;
}) {
  const busy = state.loading && !state.error;
  const list = useRef<HTMLUListElement>(null);
  // 清单能长到一百多条，方向键一路按下去高亮会跑到可视区外，得跟着滚。
  useEffect(() => {
    if (active < 0) return;
    list.current?.children[active]?.scrollIntoView({ block: "nearest" });
  }, [active]);
  return (
    <div className="composer-slash" id="composer-slash-menu" role="listbox" aria-label="斜杠指令">
      <div className="composer-slash-head">
        <span className="composer-slash-title">
          {query ? `匹配「${query}」` : "可用指令"}
        </span>
        <span className="composer-slash-meta">
          {busy
            ? "读取中"
            : state.error
              ? "读取失败"
              : state.commands
                ? `${rows.length} / ${state.commands.length}`
                : state.timedOut
                  ? "等待超时"
                  : "未申报"}
        </span>
        <button type="button" className="composer-slash-close" aria-label="关闭指令菜单" onClick={onDismiss}>
          <AppIcon name="close" className="size-3.5" aria-hidden="true" />
        </button>
      </div>
      {state.note ? <p className="composer-slash-note">{state.note}</p> : null}
      {busy ? (
        <div className="composer-slash-state" role="status">
          <Spinner size={14} />
          <span>正在读取这个智能体的指令…</span>
        </div>
      ) : state.error ? (
        <div className="composer-slash-state" role="status">
          <div className="composer-slash-state-text">
            <strong>读取指令失败</strong>
            <span>{state.error}</span>
            <span>仍可直接输入并发送。</span>
          </div>
          <Button type="button" variant="secondary" size="sm" onClick={onRetry}>重试</Button>
        </div>
      ) : state.commands === null && state.timedOut ? (
        <div className="composer-slash-state" role="status">
          <div className="composer-slash-state-text">
            <strong>还没等到指令清单</strong>
            <span>引擎没在等待时间内推送清单，这不等于它没有 / 指令。</span>
            <span>仍可直接输入并发送。</span>
          </div>
          <Button type="button" variant="secondary" size="sm" onClick={onRetry}>重试</Button>
        </div>
      ) : state.commands === null ? (
        <div className="composer-slash-state" role="status">
          <div className="composer-slash-state-text">
            <strong>这个智能体没有声明 / 指令</strong>
            <span>仍可直接输入并发送。</span>
          </div>
        </div>
      ) : state.commands.length === 0 ? (
        <div className="composer-slash-state" role="status">
          <div className="composer-slash-state-text">
            <strong>引擎当前没有可用指令</strong>
            <span>它申报了清单，只是现在是空的。</span>
          </div>
        </div>
      ) : rows.length === 0 ? (
        <div className="composer-slash-state" role="status">
          <div className="composer-slash-state-text">
            <strong>没有匹配的指令</strong>
            <span>回车照常发送这条草稿。</span>
          </div>
        </div>
      ) : (
        <ul className="composer-slash-list" ref={list}>
          {rows.map((command, index) => (
            <li key={command.name} role="presentation">
              <button
                type="button"
                id={slashItemId(command.name)}
                role="option"
                aria-selected={index === active}
                className={index === active ? "composer-slash-item composer-slash-item-active" : "composer-slash-item"}
                onMouseMove={() => onActiveChange(index)}
                onMouseDown={(event) => event.preventDefault()}
                onClick={() => onPick(command)}
              >
                <span className="composer-slash-name">/{command.name}</span>
                {command.needsInput ? (
                  <span className="composer-slash-hint">{command.inputHint || "参数"}</span>
                ) : null}
                {command.description ? (
                  <span className="composer-slash-desc" title={command.description}>{command.description}</span>
                ) : null}
              </button>
            </li>
          ))}
        </ul>
      )}
      <p className="composer-slash-foot">方向键选择 · Enter 使用 · Esc 关闭</p>
    </div>
  );
}
