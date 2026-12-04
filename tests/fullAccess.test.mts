import assert from "node:assert/strict";
import test from "node:test";
import { isFullAccessMode } from "../src/pages/conversation/fullAccess.ts";

test("full access is the only mode that asks twice", () => {
  assert.equal(isFullAccessMode("danger-full-access"), true);
  assert.equal(isFullAccessMode("agent_full_access"), true);
  assert.equal(isFullAccessMode("full-access", "完全访问"), true);
  assert.equal(isFullAccessMode("custom", "智能体完全访问"), true);
  assert.equal(isFullAccessMode("workspace-write", "工作区可写"), false);
  assert.equal(isFullAccessMode("read-only", "只读"), false);
  assert.equal(isFullAccessMode("plan", "计划模式"), false);
  assert.equal(isFullAccessMode("bypass-permissions", "跳过权限确认"), false);
});
