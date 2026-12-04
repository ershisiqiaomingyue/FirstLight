import type { ToolCall } from "./types";

export type FileChange = {
  path: string;
  name: string;
  added: number | null;
  removed: number | null;
  hunk: string | null;
};

const EDIT_NAME = /^(edit|multiedit|multi_edit|write|str_replace|strreplace|apply_patch|search_replace|edit_file|write_file|create_file|delete_file)$/i;
const HUNK_LIMIT = 24;

export function isCompletedFileEdit(tool: ToolCall): boolean {
  if (tool.state !== "completed" || tool.verb === "triedEdit") return false;
  if (tool.icon === "file-pen" || tool.verb === "edited") return true;
  return EDIT_NAME.test(tool.name.trim());
}

export function fileChangesFromTools(tools: readonly ToolCall[]): FileChange[] {
  const order: string[] = [];
  const merged = new Map<string, FileChange>();
  for (const tool of tools) {
    for (const change of changesFromTool(tool)) {
      const key = change.path.replace(/\\/g, "/");
      const existing = merged.get(key);
      if (!existing) {
        merged.set(key, { ...change });
        order.push(key);
        continue;
      }
      existing.added = addCount(existing.added, change.added);
      existing.removed = addCount(existing.removed, change.removed);
      existing.hunk = joinHunk(existing.hunk, change.hunk);
    }
  }
  return order.map((key) => merged.get(key)!);
}

function changesFromTool(tool: ToolCall): FileChange[] {
  if (!isCompletedFileEdit(tool)) return [];
  const input = asRecord(parseInput(tool.input));
  const listed = input ? fromChanges(input) : [];
  if (listed.length) return listed;

  const path = pathFrom(tool, input);
  const oldText = input ? textOf(input, ["old_string", "oldString", "old_str", "oldText"]) : null;
  const newText = input ? textOf(input, ["new_string", "newString", "new_str", "newText", "contents", "content", "file_text", "fileText"]) : null;
  if (oldText !== null || newText !== null) {
    const diff = lineDiff(oldText ?? "", newText ?? "");
    const filePath = path || tool.target || "文件";
    return [{ path: filePath, name: fileBaseName(filePath), ...diff }];
  }

  const patch = patchText(input, tool.output);
  const split = patch ? splitPatch(patch) : null;
  if (split?.length) {
    return split.map((file) => {
      const filePath = file.path || path || tool.target || "文件";
      return { path: filePath, name: fileBaseName(filePath), ...countPatch(file.body, file.kind) };
    });
  }

  if (patch) {
    const filePath = path || tool.target || "文件";
    return [{ path: filePath, name: fileBaseName(filePath), ...countPatch(patch, "Update") }];
  }

  if (!path && !tool.target) return [];
  const filePath = path || tool.target;
  return [{ path: filePath, name: fileBaseName(filePath), added: null, removed: null, hunk: null }];
}

function fromChanges(input: Record<string, unknown>): FileChange[] {
  const changes = input.changes;
  if (!Array.isArray(changes)) return [];
  const files: FileChange[] = [];
  for (const item of changes) {
    const change = asRecord(item);
    if (!change) continue;
    const path = textOf(change, ["path", "file_path", "filePath"]);
    if (!path) continue;
    const diff = lineDiff(
      textOf(change, ["old_string", "oldString", "oldText"]) ?? "",
      textOf(change, ["new_string", "newString", "newText", "contents", "content"]) ?? "",
    );
    files.push({ path, name: fileBaseName(path), ...diff });
  }
  return files;
}

function pathFrom(tool: ToolCall, input: Record<string, unknown> | null): string {
  const fromInput = input ? textOf(input, ["file_path", "filePath", "path", "notebook_path", "file", "target_file"]) : null;
  if (fromInput) return fromInput;
  const title = tool.title.trim();
  if (title && (title.includes("/") || title.includes("\\") || title.includes("."))) return title;
  return tool.target.trim();
}

function patchText(input: Record<string, unknown> | null, output: string | null): string | null {
  const candidates = [
    input ? textOf(input, ["patch", "diff"]) : null,
    typeof input?.input === "string" ? input.input : null,
    typeof input?.command === "string" ? input.command : null,
    output,
  ];
  return candidates.find((text) => text && looksLikePatch(text)) ?? null;
}

function looksLikePatch(text: string): boolean {
  return /^\*\*\*\s+(Update|Add|Delete) File:/m.test(text)
    || /^diff --git /m.test(text)
    || /^@@ /m.test(text);
}

function splitPatch(text: string): Array<{ path: string; kind: string; body: string }> | null {
  const lines = text.split(/\r?\n/);
  const files: Array<{ path: string; kind: string; body: string }> = [];
  let current: { path: string; kind: string; body: string } | null = null;
  let sawFile = false;
  for (const line of lines) {
    const apply = /^\*\*\*\s+(Update|Add|Delete)\s+File:\s+(.+)$/.exec(line);
    const git = /^diff --git a\/(.+?) b\/(.+)$/.exec(line);
    if (apply || git) {
      sawFile = true;
      if (current) files.push(current);
      current = {
        path: (apply?.[2] ?? git?.[2] ?? "").trim(),
        kind: apply?.[1] ?? "Update",
        body: "",
      };
      continue;
    }
    if (!current) continue;
    if (line.startsWith("*** ")) continue;
    current.body += current.body ? `\n${line}` : line;
  }
  if (current) files.push(current);
  return sawFile ? files : null;
}

function countPatch(body: string, kind: string): Pick<FileChange, "added" | "removed" | "hunk"> {
  let added = 0;
  let removed = 0;
  const hunk: string[] = [];
  for (const line of body.split(/\r?\n/)) {
    if (line.startsWith("+++") || line.startsWith("---") || line.startsWith("@@") || line.startsWith("***")) continue;
    if (line.startsWith("+")) {
      added += 1;
      hunk.push(line);
    } else if (line.startsWith("-")) {
      removed += 1;
      hunk.push(line);
    }
  }
  if (added === 0 && removed === 0 && kind === "Add") {
    const fresh = body.split(/\r?\n/).filter((line) => line && !line.startsWith("@@"));
    return { added: fresh.length, removed: 0, hunk: capHunk(fresh.map((line) => `+${line}`)) };
  }
  if (added === 0 && removed === 0 && kind === "Delete") {
    const gone = body.split(/\r?\n/).filter((line) => line && !line.startsWith("@@"));
    return { added: 0, removed: gone.length, hunk: capHunk(gone.map((line) => `-${line}`)) };
  }
  return { added, removed, hunk: capHunk(hunk) };
}

function lineDiff(before: string, after: string): Pick<FileChange, "added" | "removed" | "hunk"> {
  const oldLines = contentLines(before);
  const newLines = contentLines(after);
  let start = 0;
  while (start < oldLines.length && start < newLines.length && oldLines[start] === newLines[start]) start += 1;
  let oldEnd = oldLines.length;
  let newEnd = newLines.length;
  while (oldEnd > start && newEnd > start && oldLines[oldEnd - 1] === newLines[newEnd - 1]) {
    oldEnd -= 1;
    newEnd -= 1;
  }
  const removed = oldLines.slice(start, oldEnd);
  const added = newLines.slice(start, newEnd);
  return {
    added: added.length,
    removed: removed.length,
    hunk: capHunk([...removed.map((line) => `-${line}`), ...added.map((line) => `+${line}`)]),
  };
}

function contentLines(text: string): string[] {
  if (!text) return [];
  const lines = text.split(/\r?\n/);
  if (text.endsWith("\n") || text.endsWith("\r")) lines.pop();
  return lines;
}

function capHunk(lines: string[]): string | null {
  if (!lines.length) return null;
  const visible = lines.slice(0, HUNK_LIMIT);
  if (lines.length > HUNK_LIMIT) visible.push("…");
  return visible.join("\n");
}

function fileBaseName(path: string): string {
  const trimmed = path.trim().replace(/[\\/]+$/, "");
  const parts = trimmed.split(/[/\\]/);
  return parts[parts.length - 1] || trimmed || "文件";
}

function addCount(left: number | null, right: number | null): number | null {
  if (left === null && right === null) return null;
  return (left ?? 0) + (right ?? 0);
}

function joinHunk(left: string | null, right: string | null): string | null {
  if (!left) return right;
  if (!right) return left;
  return capHunk(`${left}\n${right}`.split("\n").filter((line) => line !== "…"));
}

function textOf(record: Record<string, unknown>, keys: string[]): string | null {
  for (const key of keys) {
    const value = record[key];
    if (typeof value === "string") return value;
  }
  return null;
}

function asRecord(value: unknown): Record<string, unknown> | null {
  return value !== null && typeof value === "object" && !Array.isArray(value)
    ? value as Record<string, unknown>
    : null;
}

function parseInput(input: unknown): unknown {
  if (typeof input !== "string") return input;
  const trimmed = input.trim();
  if (!trimmed.startsWith("{") && !trimmed.startsWith("[")) return input;
  try {
    return JSON.parse(trimmed) as unknown;
  } catch {
    return input;
  }
}
