import assert from "node:assert/strict";
import test from "node:test";
import { codeRows, diffView, locationMenuRoot, pathCrumbs } from "../src/pages/conversation/filePreviewRows.ts";

test("路径按工作区折成面包屑", () => {
  const crumbs = pathCrumbs("D:/workspace/FirstLight", "D:\\workspace\\FirstLight\\src-tauri\\src\\dsh_models.rs");
  assert.deepEqual(crumbs.map((crumb) => crumb.name), ["FirstLight", "src-tauri", "src", "dsh_models.rs"]);
  assert.deepEqual(locationMenuRoot(crumbs, 2), { directory: "src-tauri", expanded: "src-tauri/src" });
  assert.deepEqual(
    pathCrumbs(
      "C:\\Users\\95233\\.fl\\dev\\workspaces\\default",
      "\\\\?\\C:\\Users\\95233\\.fl\\dev\\workspaces\\default\\random_note.md",
    ).map((crumb) => crumb.name),
    ["default", "random_note.md"],
  );
});

test("能对上原文时，删除行插在新增块前面", () => {
  const rows = codeRows("keep\nnew line\n", "-old line\n+new line", true);
  assert.deepEqual(rows.map((row) => [row.kind, row.text]), [
    ["same", "keep"],
    ["del", "old line"],
    ["add", "new line"],
  ]);
  assert.equal(rows[2]?.gutter, "2");
});

test("对不上原文时直接列出差异", () => {
  const rows = codeRows("other", "-gone\n+fresh", true);
  assert.deepEqual(rows.map((row) => row.kind), ["del", "add"]);
});

test("变更预览用两侧行号，并折起长段未改动行", () => {
  const source = [...Array.from({ length: 12 }, (_, index) => `keep ${index}`), "changed", "tail"].join("\n");
  const rows = diffView(source, "-old\n+changed");
  const fold = rows.find((row) => row.kind === "fold");
  assert.ok(fold && fold.kind === "fold");
  assert.equal(fold.count, 8);
  const changed = rows.find((row) => row.kind === "add");
  assert.ok(changed && changed.kind === "add");
  assert.equal(changed.oldNo, "");
  assert.equal(changed.newNo, "13");
  const removed = rows.find((row) => row.kind === "del");
  assert.ok(removed && removed.kind === "del");
  assert.equal(removed.oldNo, "13");
  assert.equal(removed.newNo, "");
  const opened = diffView(source, "-old\n+changed", new Set([fold.key]));
  assert.equal(opened.some((row) => row.kind === "fold"), false);
});
