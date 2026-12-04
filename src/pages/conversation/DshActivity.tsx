import { invoke } from "@tauri-apps/api/core";
import { useEffect, useMemo, useState } from "react";
import { Button, UICard } from "rain-ui";
import { toast } from "sonner";
import type { ChatMessage, ToolCall } from "./types";

type Data = Record<string, unknown>;
type Entry =
  | { kind: "child"; id: string }
  | { kind: "childState"; id: string; status: string; outcome?: string }
  | { kind: "childControl"; id: string; error: string }
  | { kind: "attachment" }
  | { kind: "event"; seq: number; type: string; data: Data; observedAt?: number }
  | { kind: "stream"; phase: string; text?: string }
  | { kind: "jobState"; id: string; status: string; progress?: string; detail?: string }
  | { kind: "jobControl"; id: string; error: string }
  | { kind: "jobOutput"; id: string; chunks: Data[]; lossy?: boolean };
type Page = { next: number; more: boolean; records: Entry[] };
type Job = { id: string; title: string; status: string; progress?: string; detail?: string; error?: string; output: string };
type Props = { conversationId: string; connected: boolean; childId?: string };
export type DshChild = { id: string; name?: string; status?: string; outcome?: string; error?: string };
type Feed = ReturnType<typeof useDshActivity>;

const textOf = (value: unknown) => typeof value === "string" ? value : "";
const objectOf = (value: unknown): Data =>
  value && typeof value === "object" && !Array.isArray(value) ? value as Data : {};

function project(records: Entry[]) {
  const children = new Map<string, DshChild>();
  const jobs = new Map<string, Job>();
  const timeline = new Map<number, Extract<Entry, { kind: "event" }>>();
  const activeTools = new Map<string, string>();
  let reasoning = "";
  let turnStatus: DshChild["status"];
  let outcome: DshChild["outcome"];
  for (const row of records) {
    if (row.kind === "attachment") {
      for (const job of jobs.values()) {
        if (job.status === "running" || job.status === "stopping") job.status = "disconnected";
      }
      for (const child of children.values()) child.status = undefined;
      activeTools.clear();
      turnStatus = undefined;
      outcome = undefined;
      reasoning = "";
    }
    if (row.kind === "child" && !children.has(row.id)) children.set(row.id, { id: row.id });
    if (row.kind === "childState") {
      children.set(row.id, { ...children.get(row.id), id: row.id, status: row.status, outcome: row.outcome, error: undefined });
    }
    if (row.kind === "childControl") {
      children.set(row.id, { ...children.get(row.id), id: row.id, error: row.error });
    }
    if (row.kind === "stream") {
      reasoning = row.phase === "reasoning" ? reasoning + (row.text ?? "") : "";
    }
    if (row.kind === "event") {
      const existing = timeline.get(row.seq);
      if (existing) {
        if (existing.observedAt == null && row.observedAt != null) {
          timeline.set(row.seq, { ...existing, observedAt: row.observedAt });
        }
        continue;
      }
      timeline.set(row.seq, row);
      if (row.type === "turn/start" || row.type === "turn/end") {
        activeTools.clear();
        turnStatus = row.type === "turn/start" ? "running" : "idle";
        outcome = textOf(row.data.reason) || textOf(objectOf(row.data.reason).kind) || textOf(objectOf(row.data.reason).type);
      } else if (row.type === "tool/call" && typeof row.data.callId === "string") {
        activeTools.set(row.data.callId, textOf(row.data.name) || "工具");
      } else if (row.type === "tool/result") {
        activeTools.delete(textOf(objectOf(row.data.message).toolCallId) || textOf(row.data.callId));
      }
      if (row.type === "subagent/catalog" && typeof row.data.childId === "string") {
        const id = row.data.childId;
        children.set(id, { ...children.get(id), id, name: textOf(row.data.label) || textOf(row.data.name) });
      }
      const id = textOf(row.data.jobId);
      if (id && (row.type === "job/registered" || row.type === "job/settled")) {
        const existing = jobs.get(id);
        jobs.set(id, {
          id, title: textOf(row.data.label) || existing?.title || id,
          status: textOf(row.data.status) || existing?.status || "running",
          detail: textOf(row.data.detail), output: existing?.output ?? "",
        });
      }
    }
    if (row.kind === "jobState" || row.kind === "jobOutput") {
      const job = jobs.get(row.id);
      if (!job) continue;
      if (row.kind === "jobState") {
        job.status = row.status;
        job.progress = row.progress;
        job.detail = row.detail;
      } else {
        if (row.lossy) job.output += "\n（部分任务输出已滚出缓冲区）\n";
        job.output += row.chunks.map((chunk) => textOf(chunk.text)).join("");
      }
    }
    if (row.kind === "jobControl") {
      const job = jobs.get(row.id);
      if (job) job.error = row.error;
    }
  }
  return { children: [...children.values()], jobs: [...jobs.values()], timeline: [...timeline.values()], reasoning,
    activeTools: [...activeTools.values()], turnStatus, outcome };
}

export function dshChildMessages({ timeline, reasoning, turnStatus }: Feed["activity"]): ChatMessage[] {
  const messages: ChatMessage[] = [];
  const tools = new Map<string, ToolCall>();
  for (const { seq, type, data, observedAt } of timeline) {
    if (type === "assistant/attempt") {
      const reasoning = Array.isArray(data.stream) ? data.stream.map((raw) => {
        const row = objectOf(raw);
        if (row.type === "reasoning-chunks" && Array.isArray(row.texts)) {
          return row.texts.map(textOf).join("");
        }
        const chunk = objectOf(row.chunk);
        return chunk.type === "reasoning-delta" ? textOf(chunk.text) : "";
      }).join("") : "";
      if (reasoning) messages.push({ id: `${seq}:attempt`, kind: "thought", text: reasoning });
    }
    if (type === "assistant/message" || type === "user/message") {
      const fromUser = type === "user/message";
      const message = type === "user/message" ? data : objectOf(data.message);
      const source = textOf(objectOf(message.source).kind);
      if (fromUser && source && source !== "user") continue;
      const content = Array.isArray(message.content) ? message.content.map(objectOf) : [];
      for (const [index, block] of content.entries()) {
        const kind = block.type === "reasoning" ? "thought" : block.type === "text" ? fromUser ? "user" : "assistant" : "";
        const text = textOf(block.text);
        if (kind && text) messages.push({ id: `${seq}:${index}`, kind, text, completedAt: observedAt });
      }
    }
    if (type === "tool/call") {
      const callId = textOf(data.callId);
      if (!callId || tools.has(callId)) continue;
      const name = textOf(data.name) || "工具";
      let input = data.arguments;
      if (typeof input === "string") {
        try { input = JSON.parse(input); } catch { /* Keep unstructured arguments. */ }
      }
      const tool: ToolCall = {
        name, callId, state: "running", verb: null, label: name, target: "", title: name,
        command: false, icon: "", input, output: null, durationMs: null, exitCode: null,
        description: null, startedAt: null, completedAt: null,
      };
      tools.set(callId, tool);
      messages.push({ id: `${seq}:tool`, kind: "tool", text: "", tool });
    }
    if (type === "tool/result") {
      const result = objectOf(data.message);
      const tool = tools.get(textOf(result.toolCallId));
      if (!tool) continue;
      tool.state = result.isError ? "failed" : "completed";
      const content = Array.isArray(result.content) ? result.content.map(objectOf) : [];
      tool.output = content.map((block) => textOf(block.text)).filter(Boolean).join("\n") || null;
    }
    if (type === "turn/end") {
      for (const tool of tools.values()) {
        if (tool.state === "running") tool.state = "interrupted";
      }
      tools.clear();
    }
  }
  if (reasoning && turnStatus === "running") {
    messages.push({ id: "live-reasoning", kind: "thought", text: reasoning });
  }
  return messages;
}

export function dshChildName(child: DshChild) {
  return child.name || `子智能体 ${child.id.slice(0, 8)}`;
}

export function dshChildStatus(child: DshChild, connected: boolean) {
  if (child.status === "running") return connected ? "运行中" : "连接已断开";
  if (child.outcome === "aborted") return "已停止";
  return child.status === "idle" ? "空闲" : "状态未上报";
}

export function useDshActivity(conversationId: string | undefined, connected: boolean, childId?: string, engineSessionId?: string | null) {
  const key = JSON.stringify([conversationId, childId, engineSessionId]);
  const [state, setState] = useState<{ key: string; records: Entry[]; error: string }>();
  useEffect(() => {
    let disposed = false;
    let offset = 0;
    let timer: number | undefined;
    if (!conversationId) return;
    setState({ key, records: [], error: "" });

    async function poll() {
      let more = false;
      try {
        const page = await invoke<Page>("dsh_events", { conversationId, childId, offset });
        if (disposed) return;
        offset = page.next;
        more = page.more;
        if (page.records.length) {
          setState((current) => current?.key === key ? { key, records: [...current.records, ...page.records], error: "" } : current);
        } else {
          setState((current) => current?.key === key && current.error ? { ...current, error: "" } : current);
        }
      } catch (reason) {
        if (!disposed) setState((current) => current?.key === key ? { ...current, error: String(reason) } : current);
      } finally {
        if (!disposed && (connected || more)) timer = window.setTimeout(poll, more ? 0 : 750);
      }
    }
    void poll();
    return () => {
      disposed = true;
      window.clearTimeout(timer);
    };
  }, [conversationId, childId, connected, key]);
  const current = conversationId && state?.key === key ? state : undefined;
  const activity = useMemo(() => project(current?.records ?? []), [current?.records]);
  return { activity, error: current?.error ?? "", hasRecords: Boolean(current?.records.length) };
}

export function DshActivity({ conversationId, connected, childId, feed }: Props & { feed: Feed }) {
  const { activity, error, hasRecords } = feed;
  const [requested, setRequested] = useState<Set<string>>(new Set());
  async function stop(id: string) {
    setRequested((current) => new Set(current).add(id));
    try {
      await invoke("stop_dsh_job", { conversationId, childId, jobId: id });
    } catch (reason) {
      toast.error("无法停止后台任务", { description: String(reason) });
      setRequested((current) => {
        const next = new Set(current);
        next.delete(id);
        return next;
      });
    }
  }

  if (!hasRecords && !error) {
    return childId ? <p className="text-muted-foreground">等待子会话记录</p> : null;
  }
  const reasoning = childId ? "" : activity.reasoning?.trimEnd();
  if (!reasoning && !activity.jobs.length && !error) return null;
  return (
    <UICard className="dsh-activity-card my-2 space-y-2 p-3 text-sm">
      {error && <p role="alert">Harness 活动读取失败 · {error}</p>}
      {reasoning && <details open>
        <summary>思考中</summary>
        <div className="fl-thought-text">{reasoning}</div>
      </details>}
      {activity.jobs.map((job) => <details key={job.id} className="overflow-hidden">
        <summary>{job.title} · {connected && job.status === "running" ? "后台运行" : ({ completed: "已完成", killed: "已停止", failed: "失败", stopping: "停止中", disconnected: "连接已断开", running: "连接已断开" }[job.status] ?? job.status)}</summary>
        {job.progress && <p>{job.progress}</p>}
        {job.detail && <p>{job.detail}</p>}
        {job.error && <p role="alert">{job.error}</p>}
        {job.output && <pre className="max-h-64 overflow-auto whitespace-pre-wrap break-words">{job.output}</pre>}
        {connected && job.status === "running" && <Button variant="secondary" size="sm"
          disabled={requested.has(job.id)} onClick={() => void stop(job.id)}>
          {requested.has(job.id) ? "已请求停止" : "停止任务"}
        </Button>}
      </details>)}
    </UICard>
  );
}
