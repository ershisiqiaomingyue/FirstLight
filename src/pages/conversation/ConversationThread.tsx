import { BotAvatar } from "bot-avatars";
import { useId, useState, type ReactNode } from "react";
import { AppIcon, Button, Spinner, Tooltip, UICard } from "rain-ui";
import { isTurnRunning } from "./effects";
import { EditedFileList, TurnDiffCard } from "./TurnDiffRollup";
import { fileChangesFromTools, isCompletedFileEdit, type FileChange } from "./turnEdits";
import type { ChatMessage, Session, ToolCall } from "./types";
import { MessageMarkdown } from "./MessageMarkdown";
import { ResponseStream } from "./ResponseStream";
import { useCopyFeedback } from "./useCopyFeedback";

export function ConversationEmptyState() {
  return (
    <div className="workspace-welcome">
      <div className="mb-4">
        <BotAvatar type="clover" state="default" size={96} aria-label="FirstLight Bot" />
      </div>
      <h1>开始一段对话</h1>
    </div>
  );
}
export function ConversationThread({
  session,
  activePath = null,
  onOpenFile,
}: {
  session: Pick<Session, "messages" | "phase" | "backgroundToolMessageIds">;
  activePath?: string | null;
  onOpenFile?: (file: FileChange) => void;
}) {
  const running = isTurnRunning(session.phase);
  const blocks = toBlocks(session.messages);
  const last = blocks[blocks.length - 1];
  return (
    <div className="workspace-stream" aria-label="对话消息">
      {renderStream(blocks, running, last, new Set(session.backgroundToolMessageIds), activePath, onOpenFile)}
    </div>
  );
}

function renderStream(
  blocks: Block[],
  running: boolean,
  last: Block | undefined,
  backgroundToolIds: ReadonlySet<string>,
  activePath: string | null,
  onOpenFile?: (file: FileChange) => void,
): ReactNode[] {
  const rows: { id: string; kind: "user" | "assistant"; nodes: ReactNode[] }[] = [];
  let turn: ReactNode[] = [];
  let turnId = "";
  let turnEdits: ToolCall[] = [];
  let replies: Block[] = [];
  let backgroundAgents: ToolCall[] = [];
  let hasBackground = false;
  const pushTurn = (pending = false) => {
    if (turnEdits.length) {
      const files = fileChangesFromTools(turnEdits);
      turnEdits = [];
      if (files.length) pushPiece(`files-${turnId || files[0].path}`, <TurnDiffCard key={`files-${turnId || files[0].path}`}
        files={files} activePath={activePath} onOpen={onOpenFile}
        showCopy={!replies.length && !pending && !hasBackground} />);
    }
    if (!turn.length) return;
    for (const tool of backgroundAgents) {
      turn.push(<BackgroundTaskRun key={`background-${tool.callId}`} tool={tool} />);
    }
    if (!pending && !hasBackground && replies.length) {
      turn.push(<MessageActions key="actions" text={replies.map((reply) => reply.text).join("\n\n")}
        completedAt={replies.at(-1)?.completedAt} />);
    }
    rows.push({ id: turnId, kind: "assistant", nodes: turn });
    turn = [];
    replies = [];
    backgroundAgents = [];
    hasBackground = false;
  };
  const pushPiece = (id: string, node: ReactNode) => {
    if (!turn.length) turnId = id;
    turn.push(node);
  };
  let process: Block[] = [];
  const flush = () => {
    if (!process.length) return;
    const tools = process.filter((block) => block.kind === "tool").length;
    const live = running && process.some((block) => block === last);
    const spent = processElapsed(process) ?? 0;
    const background = process.filter((block) => backgroundToolIds.has(block.id)).length;
    hasBackground ||= background > 0;
    for (const block of process) {
      if (block.tool && isCompletedFileEdit(block.tool)) turnEdits.push(block.tool);
      if (block.tool?.backgroundAgentTitle) backgroundAgents.push(block.tool);
    }
    pushPiece(process[0].id, <ProcessRun key={process[0].id} blocks={process} tools={tools} spent={spent} live={live} background={background} activePath={activePath} onOpenFile={onOpenFile} />);
    process = [];
  };
  for (const block of blocks) {
    if (block.kind === "thought" || block.kind === "tool") {
      process.push(block);
      continue;
    }
    flush();
    if (block.kind === "user") {
      pushTurn();
      rows.push({
        id: block.id,
        kind: "user",
        nodes: [
          <article key={block.id} className="conversation-message-row" aria-label="你的消息">
            <div className="workspace-user-bubble"><MessageMarkdown text={block.text} /></div>
            <MessageActions text={block.text} completedAt={block.completedAt} />
          </article>,
        ],
      });
      continue;
    }
    if (block.kind === "system") {
      const text = block.text === "原模型已下线。已建立新的 DeepSeek 引擎会话，先前消息仍可查看，新会话的上下文从本轮开始。"
        ? "当前配置中找不到旧会话使用的模型，已用当前模型继续。先前消息仍可查看，模型上下文从本轮开始。"
        : block.text;
      pushPiece(block.id, (
        <aside key={block.id} aria-label="系统提示"
          className="flex items-start gap-2 rounded-[var(--radius-control)] border border-border bg-muted/30 px-3 py-2 text-xs leading-relaxed text-muted-foreground">
          <AppIcon name="info" size={14} className="mt-0.5 shrink-0" aria-hidden />
          <p>{text}</p>
        </aside>
      ));
      continue;
    }
    replies.push(block);
    pushPiece(
      block.id,
      <div key={block.id} className="workspace-reply">
        {running && block === last ? <ResponseStream text={block.text} /> : <MessageMarkdown text={block.text} />}
      </div>,
    );
  }
  flush();
  pushTurn(running);
  return rows.map((row) => row.kind === "user"
    ? <div key={row.id} className="workspace-user">{row.nodes}</div>
    : <article key={row.id} className="workspace-turn conversation-message-row" aria-label="助手回复">{row.nodes}</article>);
}

const messageDate = new Intl.DateTimeFormat("zh-CN", { dateStyle: "medium", timeStyle: "medium" });

// Ported from Orca's NativeChatBackgroundTaskRun (MIT, Copyright 2026 Lovecast Inc.).
// Keep captured command output behind a disclosure and the task state on the row.
export function CommandTaskDetails({ tool, status }: { tool: ToolCall; status: string }) {
  const input = tool.input as { command?: unknown } | null;
  const command = typeof input?.command === "string" ? input.command : null;
  const result = tool.output;
  return (
    <section className="px-2 py-2 text-sm" aria-label="后台命令详情">
      <header className="mb-2 flex items-start gap-2">
        <span className="min-w-0 flex-1 [overflow-wrap:anywhere]">{tool.backgroundAgentTitle}</span>
        <span className="shrink-0 text-xs text-muted-foreground">{status}</span>
        {!!tool.exitCode && <span className="shrink-0 text-xs text-destructive">退出码 {tool.exitCode}</span>}
      </header>
      {command && <pre className="fl-tool-output whitespace-pre-wrap" aria-label="命令">{command}</pre>}
      <p className="mb-1 mt-2 text-xs text-muted-foreground">输出</p>
      {result ? <pre className="fl-tool-output whitespace-pre-wrap" aria-label="命令输出">{result}</pre>
        : <p className="text-xs text-muted-foreground">{tool.state === "running" ? "等待命令输出" : "没有输出"}</p>}
    </section>
  );
}

function BackgroundTaskRun({ tool }: { tool: ToolCall }) {
  const command = tool.backgroundTaskKind === "command" || (!tool.backgroundTaskKind && tool.command);
  const status = tool.state === "running" ? "运行中"
    : tool.state === "completed" ? "已完成"
    : tool.state === "failed" ? "失败"
    : tool.state === "cancelled" ? "已停止" : "状态未确认";
  const output = ["completed", "failed", "cancelled"].includes(tool.state) ? tool.output : null;
  const input = tool.input as { command?: unknown } | null;
  const commandText = command && typeof input?.command === "string" ? input.command : null;
  const label = command ? "后台命令" : "子智能体";
  const header = <>
    {tool.state === "running" ? <Spinner size={14} /> : <AppIcon name={command ? "terminal" : "bot"} size={14} aria-hidden />}
    <span className="min-w-0 truncate">{tool.backgroundAgentTitle}</span>
    <span className="ml-auto shrink-0 text-xs text-muted-foreground" role="status">{status}</span>
    {command && !!tool.exitCode && <span className="shrink-0 text-xs text-destructive">退出码 {tool.exitCode}</span>}
  </>;
  const id = `conversation-task-${tool.callId}`;
  if (!output) {
    return <div id={id} tabIndex={-1} aria-label={label} className="flex min-h-6 min-w-0 items-center gap-2 text-sm text-muted-foreground">{header}</div>;
  }
  return (
    <details id={id} tabIndex={-1} aria-label={label} open={!command} className="conversation-background-task group min-w-0">
      <summary className="flex min-h-6 min-w-0 cursor-pointer list-none items-center gap-2 rounded-[var(--radius-control)] text-sm text-muted-foreground hover:text-foreground focus-visible:outline focus-visible:outline-2 focus-visible:outline-ring">
        {header}
        <AppIcon name="chevron-right" size={13} className="shrink-0 group-open:rotate-90" aria-hidden />
      </summary>
      {command ? (
        <div className="fl-tool-output ml-6 mt-1" aria-label="命令输出">
          {commandText && <div className="mb-1 border-b border-border pb-1">{commandText}</div>}
          <pre className="whitespace-pre-wrap [overflow-wrap:anywhere]">{output}</pre>
        </div>
      ) : <div className="workspace-reply ml-6 mt-1"><MessageMarkdown text={output} /></div>}
    </details>
  );
}

function MessageEndTime({ completedAt }: { completedAt?: number | null }) {
  if (completedAt == null) return null;
  const date = new Date(completedAt);
  if (!Number.isFinite(date.getTime())) return null;
  return <time className="conversation-message-time" dateTime={date.toISOString()}>{messageDate.format(date)}</time>;
}

function MessageActions({ text, completedAt }: { text: string; completedAt?: number | null }) {
  const { copied, copy, failure } = useCopyFeedback();
  return (
      <footer className="conversation-message-actions">
          <Tooltip asChild content={failure || (copied ? "已复制" : "复制消息")}>
            <Button type="button" variant="ghost" size="icon-xs"
              aria-label={copied ? "已复制" : "复制消息"} onClick={() => void copy(text)}
              icon={<AppIcon name={copied ? "check" : "copy"} size={13} />} />
          </Tooltip>
        <MessageEndTime completedAt={completedAt} />
        {failure && <span role="alert">{failure}</span>}
      </footer>
  );
}

function ProcessRun({ blocks, tools, spent, live, background, activePath, onOpenFile }: {
  blocks: Block[];
  tools: number;
  spent: number;
  live: boolean;
  background: number;
  activePath: string | null;
  onOpenFile?: (file: FileChange) => void;
}) {
  const [expanded, setExpanded] = useState<boolean>();
  const open = expanded ?? (live || background > 0);
  const detailId = useId();
  const last = blocks[blocks.length - 1];
  const timing = formatDuration(spent);
  return (
    <section className={`fl-run${open ? " is-open" : ""}${live ? " is-live" : ""}`}>
      <button type="button" className="fl-run-summary" aria-controls={detailId} aria-expanded={open} onClick={() => setExpanded(!open)}>
        <AppIcon name={open ? "chevron-down" : "chevron-right"} size={14} />
        <b>执行过程 · {tools} 步</b>
        {background > 0 && <span className="fl-run-time"><Spinner size={13} />后台运行 {background} 项</span>}
        {timing ? <span className="fl-run-time"><AppIcon name="clock" size={13} />{timing}</span> : null}
      </button>
      {open ? (
        <div id={detailId} className="fl-run-body">
          {processNodes(blocks, live, last, activePath, onOpenFile)}
        </div>
      ) : null}
    </section>
  );
}

/** 渲染用的块：连续的同一条思考流合并成一段，别一个 chunk 一段。 */
interface Block {
  kind: string;
  id: string;
  text: string;
  tool?: ChatMessage["tool"];
  startedAt?: number | null;
  completedAt?: number | null;
}

function processNodes(
  blocks: Block[],
  live: boolean,
  last: Block | undefined,
  activePath: string | null,
  onOpenFile?: (file: FileChange) => void,
): ReactNode[] {
  const nodes: ReactNode[] = [];
  let edits: ToolCall[] = [];
  const flushEdits = () => {
    if (!edits.length) return;
    const files = fileChangesFromTools(edits);
    const key = edits[0].callId || files[0]?.path || "edits";
    if (files.length) nodes.push(<EditedFileList key={key} files={files} activePath={activePath} onOpen={onOpenFile} />);
    edits = [];
  };
  for (const block of blocks) {
    if (block.kind === "tool" && block.tool && isCompletedFileEdit(block.tool)) {
      edits.push(block.tool);
      continue;
    }
    flushEdits();
    nodes.push(block.kind === "thought"
      ? <ThoughtBlock key={block.id} text={block.text} running={live && block === last} startedAt={block.startedAt} completedAt={block.completedAt} />
      : <ToolStep key={block.id} text={block.text} tool={block.tool} />);
  }
  flushEdits();
  return nodes;
}

function toBlocks(messages: ChatMessage[]): Block[] {
  const blocks: Block[] = [];
  for (const message of messages) {
    if (!message.text && !message.tool) continue;
    const previous = blocks[blocks.length - 1];
    if (message.kind === "thought" && previous?.kind === "thought" && !previous.tool) {
      previous.text += message.text;
      previous.completedAt = message.completedAt ?? previous.completedAt;
      continue;
    }
    blocks.push({
      kind: message.kind,
      id: message.id,
      text: message.text,
      tool: message.tool,
      startedAt: message.tool?.startedAt ?? message.startedAt,
      completedAt: message.tool?.completedAt ?? message.completedAt,
    });
  }
  return blocks;
}

function blockElapsed(block: Block): number {
  if (typeof block.tool?.durationMs === "number") return block.tool.durationMs;
  if (typeof block.startedAt === "number" && typeof block.completedAt === "number" && block.completedAt >= block.startedAt) {
    return block.completedAt - block.startedAt;
  }
  return 0;
}

function formatDuration(durationMs: number | null | undefined): string | null {
  if (typeof durationMs !== "number" || !Number.isFinite(durationMs) || durationMs <= 0) return null;
  if (durationMs < 1000) return `${Math.round(durationMs)}ms`;
  const seconds = durationMs / 1000;
  if (seconds < 60) return `${seconds >= 10 ? Math.round(seconds) : Math.round(seconds * 10) / 10}s`;
  const minutes = Math.floor(seconds / 60);
  const rest = Math.round(seconds % 60);
  return `${minutes}m ${rest}s`;
}

function processElapsed(blocks: Block[]): number | null {
  const starts = blocks.flatMap((block) => typeof block.startedAt === "number" ? [block.startedAt] : []);
  const ends = blocks.flatMap((block) => typeof block.completedAt === "number" ? [block.completedAt] : []);
  if (starts.length > 0 && ends.length > 0) {
    const span = Math.max(...ends) - Math.min(...starts);
    if (span > 0) return span;
  }
  const sum = blocks.reduce((total, block) => total + blockElapsed(block), 0);
  return sum > 0 ? sum : null;
}

function parseTool(text: string) {
  const [header, ...sections] = text.split(/\n§(params|out|fail)\n/);
  const [headline, ...output] = header.split("\n");
  const values = new Map<string, string>();
  for (let index = 0; index < sections.length; index += 2) {
    values.set(sections[index], sections[index + 1]);
  }
  return {
    headline: headline.trim() || "工具",
    params: values.get("params")?.trim() ?? "",
    failed: values.has("fail") || headline.endsWith(" · 失败"),
    output: values.get("fail") || values.get("out") || output.join("\n"),
  };
}

function ToolStep({ text, tool }: { text: string; tool?: ChatMessage["tool"] }) {
  const detailId = useId();
  const paramsId = useId();
  const legacy = tool ? null : parseTool(text);
  const headline = tool?.label || legacy?.headline || "工具";
  const state = tool?.state === "failed" || legacy?.failed ? "error"
    : tool?.state === "running" || tool?.state === "interrupted" ? tool.state : "done";
  const description = tool?.description?.trim();
  const rawOutput = tool?.output ?? legacy?.output ?? "";
  const output = rawOutput.trim() && rawOutput.trim() !== description ? rawOutput : "";
  const input = tool?.input;
  const serializedInput = typeof input === "string" ? input : JSON.stringify(input ?? {}, null, 2);
  const params = tool?.command ? tool.title : legacy?.params || (serializedInput === "{}" ? "" : serializedInput);
  const hasDetails = Boolean(params || output);
  const [expanded, setExpanded] = useState<boolean>();
  const open = hasDetails && (expanded ?? false);
  const [paramsOpen, setParamsOpen] = useState(false);
  const lines = output ? output.trimEnd().split("\n").length : 0;
  const timing = formatDuration(tool?.durationMs);
  const summary = (
    <>
      <span className="fl-step-icon" aria-hidden="true">
        {state === "running" ? <Spinner size={14} /> : <AppIcon name={toolIcon(tool?.icon || tool?.name || headline)} size={14} />}
      </span>
      <span className="fl-tool-label">
        <b>{headline}</b>
        {description && <span className="fl-tool-desc">{description}</span>}
      </span>
      <span className="fl-tool-meta">
        {state === "error" && <small>失败</small>}
        {state === "interrupted" && <small>已中断</small>}
        {timing && <small>{timing}</small>}
        {lines > 0 && <small>{lines} 行</small>}
      </span>
      {hasDetails && <AppIcon name={open ? "chevron-down" : "chevron-right"} size={14} className="fl-disclosure" />}
    </>
  );
  return (
    <div className="fl-tool" data-state={state} aria-busy={state === "running"}>
      <Tooltip asChild content={description ? `${headline} · ${description}` : headline}>
        {hasDetails ? (
          <button type="button" className="fl-tool-summary" aria-expanded={open} aria-controls={detailId} onClick={() => setExpanded(!open)}>
            {summary}
          </button>
        ) : <div className="fl-tool-summary">{summary}</div>}
      </Tooltip>
      {open ? (
        <div id={detailId} className="fl-tool-body">
          {params ? (
            <div className="fl-params">
              <button type="button" className="fl-params-summary" aria-expanded={paramsOpen} aria-controls={paramsId} onClick={() => setParamsOpen((value) => !value)}>
                <AppIcon name={paramsOpen ? "chevron-down" : "chevron-right"} size={13} className="fl-disclosure" />
                参数
              </button>
              {paramsOpen ? <pre id={paramsId} className="fl-tool-output" data-terminal={tool?.command || undefined} tabIndex={0}><code>{params}</code></pre> : null}
            </div>
          ) : null}
          {output ? <pre className="fl-tool-output" data-terminal={tool?.command || undefined} tabIndex={0}><code>{output}</code></pre> : null}
        </div>
      ) : null}
    </div>
  );
}

function toolIcon(name: string): "search" | "globe" | "terminal" | "file-pen" | "file-text" | "clipboard-list" | "folder" | "wrench" {
  if (name === "search" || name === "globe" || name === "terminal" || name === "file-pen" || name === "file-text" || name === "clipboard-list" || name === "folder") {
    return name;
  }
  const tool = name.split("(")[0]?.trim().toLowerCase() ?? "";
  if (/search|grep|find|glob/.test(tool)) return "search";
  if (/fetch|web|http/.test(tool)) return "globe";
  if (/shell|bash|powershell|terminal|exec/.test(tool)) return "terminal";
  if (/write|edit|patch/.test(tool)) return "file-pen";
  if (/read|file|list/.test(tool)) return "file-text";
  if (/plan/.test(tool)) return "clipboard-list";
  return "wrench";
}

function ThoughtBlock({
  text,
  running,
  startedAt,
  completedAt,
}: {
  text: string;
  running: boolean;
  startedAt?: number | null;
  completedAt?: number | null;
}) {
  const [expanded, setExpanded] = useState<boolean>();
  const open = expanded ?? running;
  const detailId = useId();
  const timing = formatDuration(
    typeof startedAt === "number" && typeof completedAt === "number" ? completedAt - startedAt : null,
  );
  return (
    <div className={`fl-thought${open ? " is-open" : ""}`}>
      <button
        type="button"
        onClick={() => setExpanded(!open)}
        aria-controls={detailId}
        aria-expanded={open}
        className="fl-thought-summary"
      >
        <span className="fl-step-icon" data-thinking={running || undefined} aria-hidden="true">
          <AppIcon name="brand" size={14} />
        </span>
        <span>
          {running ? "思考中" : "思考过程"} · {text.trim().length} 字
          {timing ? ` · ${timing}` : ""}
        </span>
        <AppIcon name={open ? "chevron-down" : "chevron-right"} size={13} className="fl-disclosure" />
      </button>
      {open ? (
        <UICard id={detailId} className="fl-thought-body" tabIndex={0} aria-label="思考详情">
          <div className="fl-thought-text">
            {running ? <ResponseStream text={text} plain /> : text.trimEnd()}
          </div>
        </UICard>
      ) : null}
    </div>
  );
}
