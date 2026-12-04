import { appendFileSync, existsSync, mkdirSync, statSync, unlinkSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const idPattern = /^[a-z0-9][a-z0-9_-]{0,127}$/i;
const observedEvents = new Set([
  "assistant/message", "assistant/attempt", "user/message", "tool/call",
  "tool/result", "turn/start", "turn/end",
  "job/registered", "job/settled", "subagent/catalog",
]);

export function apply(ctx) {
  const directory = process.env.FIRSTLIGHT_DSH_EVENT_DIR;
  if (!directory) return;
  const sessions = new Map();
  const jobs = new Map();
  const runningChildren = new Set();

  function write(id, record) {
    try {
      appendFileSync(join(directory, id + ".jsonl"), JSON.stringify(record) + "\n", { mode: 0o600 });
    } catch {
      // Observation failures must not interrupt an ACP conversation.
    }
  }

  function writeEvent(id, event, observedAt) {
    if (observedEvents.has(event.type)) {
      write(id, { kind: "event", type: event.type, seq: event.seq, data: event.data, observedAt });
    }
  }

  function takeStopRequest(path) {
    try {
      const updated = statSync(path).mtimeMs;
      unlinkSync(path);
      return Date.now() - updated < 5000;
    } catch (error) {
      if (error?.code === "ENOENT") return false;
      throw error;
    }
  }

  function admit(session) {
    const { id, origin, parentSession } = session.header;
    if (typeof id !== "string" || !idPattern.test(id) || id.toLowerCase() === "observer") return null;
    if (!sessions.has(id)) {
      const parent = origin === "subagent" && typeof parentSession === "string"
        && idPattern.test(parentSession) && parentSession.toLowerCase() !== "observer" ? parentSession : null;
      sessions.set(id, parent);
      if (parent) {
        try {
          writeFileSync(join(directory, id + ".parent"), parent, { mode: 0o600 });
          write(parent, { kind: "child", id });
        } catch {
          // An unreadable relationship is never exposed to the client.
        }
      }
      if (!existsSync(join(directory, id + ".jsonl")) && typeof session.snapshotEvents === "function") {
        try {
          for (const event of session.snapshotEvents()) {
            if (!parent || event.seq >= (session.firstLiveSeq ?? 0)) writeEvent(id, event);
          }
        } catch {
          // A runtime without snapshot support continues to deliver new events.
        }
      }
      write(id, { kind: "attachment" });
    }
    return id;
  }

  try {
    mkdirSync(directory, { recursive: true });
  } catch {
    return;
  }
  write("observer", { kind: "ready", version: 1, time: Date.now() });

  ctx.on("session/event", (session, event) => {
    const id = admit(session);
    if (!id) return;
    if (!observedEvents.has(event.type)) return;
    writeEvent(id, event, Date.now());
    const parent = sessions.get(id);
    if (parent && (event.type === "turn/start" || event.type === "turn/end")) {
      if (event.type === "turn/start") runningChildren.add(id);
      else runningChildren.delete(id);
      const reason = event.data?.reason;
      const outcome = typeof reason === "string" ? reason : (reason?.kind ?? reason?.type);
      write(parent, { kind: "childState", id, status: event.type === "turn/start" ? "running" : "idle", outcome });
    }
    const jobId = event.data?.jobId;
    if (event.type === "job/registered" && typeof jobId === "string"
        && idPattern.test(jobId) && event.data.owner === id) {
      jobs.set(jobId, { owner: id, offset: 0, previous: null, settled: false });
    }
    if (event.type === "job/settled") {
      const job = jobs.get(jobId);
      if (job?.owner === id) job.settled = true;
    }
  });

  ctx.on("agent/assistant-stream", ({ agent, frame }) => {
    const id = admit(agent.session);
    if (!id) return;
    const stream = frame.type;
    if (stream === "start" || stream === "end") {
      write(id, { kind: "stream", phase: stream });
    } else if (frame.chunk?.type === "reasoning-delta" && typeof frame.chunk.text === "string") {
      write(id, { kind: "stream", phase: "reasoning", text: frame.chunk.text });
    }
  });

  const timer = setInterval(() => {
    const registry = ctx.get("jobs");
    const heartbeat = join(directory, "observer.jobs-active");
    try {
      if (runningChildren.size || [...jobs.values()].some((job) => !job.settled)) {
        writeFileSync(heartbeat, String(Date.now()), { mode: 0o600 });
      } else if (existsSync(heartbeat)) {
        unlinkSync(heartbeat);
      }
    } catch {
      // A heartbeat is advisory; authoritative job state comes from the registry.
    }
    for (const id of runningChildren) {
      try {
        if (!takeStopRequest(join(directory, id + ".child-stop"))) continue;
        const agent = ctx.get("agents")?.get(id);
        if (agent) void Promise.resolve(agent.cancel({ kind: "user" })).catch((error) => {
          write(sessions.get(id), { kind: "childControl", id, error: String(error?.message ?? error) });
        });
      } catch (error) {
        if (error?.code !== "ENOENT") {
          write(sessions.get(id), { kind: "childControl", id, error: String(error?.message ?? error) });
        }
      }
    }
    for (const [id, job] of jobs) {
      try {
        const request = join(directory, job.owner + "." + id + ".stop");
        try {
          if (takeStopRequest(request) && !job.settled) registry?.kill(id, job.owner, "cancelled by the user");
        } catch (error) {
          if (error?.code !== "ENOENT") {
            write(job.owner, { kind: "jobControl", id, error: String(error?.message ?? error) });
          }
        }
        const state = registry?.get(id, job.owner);
        if (state) {
          const current = JSON.stringify([state.status, state.progress, state.detail]);
          if (current !== job.previous) {
            job.previous = current;
            write(job.owner, { kind: "jobState", id, status: state.status, progress: state.progress, detail: state.detail });
          }
          const output = registry.readAt(id, job.offset, job.owner);
          if (output.chunks?.length) {
            job.offset = output.next;
            write(job.owner, { kind: "jobOutput", id, chunks: output.chunks, lossy: output.lossy });
          }
        }
      } catch {
        // A disposed or unavailable job may no longer be readable.
      } finally {
        if (job.settled) jobs.delete(id);
      }
    }
  }, 350);
  timer.unref();
  ctx.on("dispose", () => clearInterval(timer));
}
