import assert from "node:assert/strict";
import test from "node:test";
import { fileChangesFromTools } from "../src/pages/conversation/turnEdits.ts";
import type { ToolCall } from "../src/pages/conversation/types.ts";

function edit(partial: Partial<ToolCall> & Pick<ToolCall, "name" | "input">): ToolCall {
  return {
    callId: partial.callId ?? partial.name,
    state: "completed",
    verb: "edited",
    label: partial.name,
    target: "",
    title: "",
    command: false,
    icon: "file-pen",
    output: null,
    durationMs: null,
    exitCode: null,
    description: null,
    startedAt: null,
    completedAt: null,
    ...partial,
  };
}

test("a one-line replacement counts as added one and removed one", () => {
  const files = fileChangesFromTools([
    edit({
      name: "Edit",
      input: { file_path: "src/pages/conversation/NewSessionDialog.tsx", old_string: "const a = 1;\n", new_string: "const a = 2;\n" },
    }),
    edit({
      name: "Edit",
      callId: "b",
      input: { file_path: "src/pages/settings/AgentSettings.tsx", old_string: "x", new_string: "y" },
    }),
  ]);
  assert.deepEqual(files.map((file) => [file.name, file.added, file.removed]), [
    ["NewSessionDialog.tsx", 1, 1],
    ["AgentSettings.tsx", 1, 1],
  ]);
});

test("repeated edits of one file add up, and a patch can name several files", () => {
  const files = fileChangesFromTools([
    edit({
      name: "apply_patch",
      input: {
        patch: [
          "*** Begin Patch",
          "*** Update File: lib.rs",
          "@@",
          "-old",
          "+new",
          "+extra",
          "*** Update File: pickers.tsx",
          "@@",
          "-a",
          "+b",
          "*** End Patch",
        ].join("\n"),
      },
    }),
    edit({
      name: "Edit",
      callId: "again",
      input: { file_path: "lib.rs", old_string: "keep", new_string: "keep\nmore" },
    }),
  ]);
  const lib = files.find((file) => file.name === "lib.rs");
  const pickers = files.find((file) => file.name === "pickers.tsx");
  assert.equal(lib?.added, 3);
  assert.equal(lib?.removed, 1);
  assert.equal(pickers?.added, 1);
  assert.equal(pickers?.removed, 1);
  assert.match(lib?.hunk ?? "", /\+extra/);
});

test("reads and unfinished edits stay out of the summary", () => {
  const files = fileChangesFromTools([
    edit({ name: "Read", icon: "file-text", verb: "read", input: { file_path: "a.ts" } }),
    edit({ name: "Edit", state: "running", verb: "editing", input: { file_path: "b.ts", old_string: "a", new_string: "b" } }),
    edit({ name: "Edit", state: "failed", verb: "triedEdit", input: { file_path: "c.ts", old_string: "a", new_string: "b" } }),
  ]);
  assert.deepEqual(files, []);
});
