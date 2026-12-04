export type PreviewRow = { gutter: string; text: string; kind: "same" | "add" | "del" };

function plainPath(value: string): string {
  const slashed = value.replace(/\\/g, "/").replace(/\/+$/, "");
  if (slashed.toLowerCase().startsWith("//?/unc/")) return `//${slashed.slice("//?/UNC/".length)}`;
  if (slashed.startsWith("//?/")) return slashed.slice("//?/".length);
  return slashed;
}

export type PathCrumb = { name: string; path: string; directory: boolean };

export function pathCrumbs(workspace: string, path: string): PathCrumb[] {
  const full = plainPath(path);
  const root = plainPath(workspace);
  const rootName = root.split("/").filter(Boolean).pop() || workspace || "工作区";
  const inside = Boolean(root) && (full.toLowerCase() === root.toLowerCase() || full.toLowerCase().startsWith(`${root.toLowerCase()}/`));
  const relative = inside && full.toLowerCase().startsWith(`${root.toLowerCase()}/`)
    ? full.slice(root.length + 1)
    : inside ? "" : full;
  const parts = relative.split("/").filter(Boolean);
  const crumbs: PathCrumb[] = [{ name: rootName, path: "", directory: true }];
  let walked = "";
  parts.forEach((part, index) => {
    walked = walked ? `${walked}/${part}` : part;
    crumbs.push({ name: part, path: walked, directory: index < parts.length - 1 });
  });
  return crumbs;
}

/** 点某一段时，菜单列出它的同级，并把当前文件夹展开。 */
export function locationMenuRoot(crumbs: PathCrumb[], index: number): { directory: string; expanded: string | null } {
  const crumb = crumbs[index];
  if (!crumb || !crumb.path) {
    const next = crumbs[1];
    return { directory: "", expanded: next?.directory ? next.path : null };
  }
  const slash = crumb.path.lastIndexOf("/");
  const parent = slash >= 0 ? crumb.path.slice(0, slash) : "";
  return { directory: parent, expanded: crumb.directory ? crumb.path : null };
}

export function codeRows(text: string, hunk: string | null, showDiff: boolean): PreviewRow[] {
  const source = text.replace(/\r\n/g, "\n").replace(/\n$/, "").split("\n");
  const hasSource = text.length > 0;
  if (!showDiff || !hunk) {
    if (!hasSource) return [];
    return source.map((line, index) => ({ gutter: String(index + 1), text: line, kind: "same" }));
  }
  const added = hunkLines(hunk, "+");
  const removed = hunkLines(hunk, "-");
  const at = hasSource ? findBlock(source, added) : -1;
  if (at >= 0) {
    const rows: PreviewRow[] = [];
    source.forEach((line, index) => {
      if (index === at) {
        removed.forEach((gone) => rows.push({ gutter: "", text: gone, kind: "del" }));
      }
      const kind = index >= at && index < at + added.length ? "add" : "same";
      rows.push({ gutter: String(index + 1), text: line, kind });
    });
    return rows;
  }
  return hunk.split("\n").filter((line) => line !== "…").map((line) => {
    if (line.startsWith("+")) return { gutter: "+", text: line.slice(1), kind: "add" as const };
    if (line.startsWith("-")) return { gutter: "−", text: line.slice(1), kind: "del" as const };
    return { gutter: "", text: line, kind: "same" as const };
  });
}

function hunkLines(hunk: string, mark: "+" | "-"): string[] {
  return hunk.split("\n").flatMap((line) => line.startsWith(mark) ? [line.slice(1)] : []);
}

export type DiffViewRow =
  | { kind: "same" | "add" | "del"; oldNo: string; newNo: string; text: string }
  | { kind: "fold"; count: number; key: string };

type TaggedLine = { kind: "same" | "add" | "del"; text: string };

export function diffView(text: string, hunk: string | null, openFolds: ReadonlySet<string> = new Set()): DiffViewRow[] {
  const tagged = taggedLines(text, hunk);
  let oldNo = 1;
  let newNo = 1;
  const numbered = tagged.map((line) => {
    const old = line.kind === "add" ? "" : String(oldNo);
    const next = line.kind === "del" ? "" : String(newNo);
    if (line.kind !== "add") oldNo += 1;
    if (line.kind !== "del") newNo += 1;
    return { kind: line.kind, oldNo: old, newNo: next, text: line.text };
  });
  const rows: DiffViewRow[] = [];
  let index = 0;
  while (index < numbered.length) {
    if (numbered[index]?.kind !== "same") {
      rows.push(numbered[index]!);
      index += 1;
      continue;
    }
    let end = index;
    while (end < numbered.length && numbered[end]?.kind === "same") end += 1;
    const run = numbered.slice(index, end);
    const key = `fold:${index}`;
    if (run.length > 8 && !openFolds.has(key)) {
      rows.push(...run.slice(0, 2));
      rows.push({ kind: "fold", count: run.length - 4, key });
      rows.push(...run.slice(-2));
    } else {
      rows.push(...run);
    }
    index = end;
  }
  return rows;
}

function taggedLines(text: string, hunk: string | null): TaggedLine[] {
  const source = text.length ? text.replace(/\r\n/g, "\n").replace(/\n$/, "").split("\n") : [];
  if (!hunk) return source.map((line) => ({ kind: "same", text: line }));
  const added = hunkLines(hunk, "+");
  const removed = hunkLines(hunk, "-");
  const at = source.length ? findBlock(source, added) : -1;
  if (at < 0) {
    return hunk.split("\n").filter((line) => line !== "…").map((line) => {
      if (line.startsWith("+")) return { kind: "add" as const, text: line.slice(1) };
      if (line.startsWith("-")) return { kind: "del" as const, text: line.slice(1) };
      return { kind: "same" as const, text: line.replace(/^ /, "") };
    });
  }
  const rows: TaggedLine[] = [];
  source.forEach((line, index) => {
    if (index === at) removed.forEach((gone) => rows.push({ kind: "del", text: gone }));
    const kind = added.length && index >= at && index < at + added.length ? "add" : "same";
    rows.push({ kind, text: line });
  });
  return rows;
}

function findBlock(source: string[], block: string[]): number {
  if (!block.length || block.length > source.length) return -1;
  for (let index = 0; index <= source.length - block.length; index += 1) {
    if (block.every((line, offset) => source[index + offset] === line)) return index;
  }
  return -1;
}
