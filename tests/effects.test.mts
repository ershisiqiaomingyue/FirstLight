import assert from "node:assert/strict";
import test from "node:test";
import { formatTurnElapsed, promptBeams, sessionMarker, visibleOrb } from "../src/pages/conversation/effects.ts";

test("round duration changes units at a minute and an hour", () => {
  assert.equal(formatTurnElapsed(-5), "0秒");
  assert.equal(formatTurnElapsed(59_999), "59秒");
  assert.equal(formatTurnElapsed(60_000), "1分 0秒");
  assert.equal(formatTurnElapsed(3_599_999), "59分 59秒");
  assert.equal(formatTurnElapsed(3_600_000), "1小时 0分 0秒");
  assert.equal(formatTurnElapsed(7_505_000), "2小时 5分 5秒");
});

test("prompt beams follow send readiness, play, pause and reduced motion", () => {
  assert.deepEqual(promptBeams("completed", false, false), { composer: false, action: false });
  assert.deepEqual(promptBeams(undefined, true, false), { composer: true, action: true });
  assert.deepEqual(promptBeams("completed", true, false), { composer: true, action: true });
  for (const phase of ["starting", "composing", "tool"]) {
    assert.deepEqual(promptBeams(phase, false, false), { composer: true, action: true });
  }
  for (const phase of ["waiting_permission", "cancelling", "cancelled"]) {
    assert.deepEqual(promptBeams(phase, false, false), { composer: false, action: false });
  }
  assert.deepEqual(promptBeams("composing", false, true), { composer: false, action: false });
  assert.deepEqual(promptBeams(undefined, true, true), { composer: false, action: false });
});

test("orb follows the active step and hides on a permission card", () => {
  assert.equal(visibleOrb("tool", "searching"), "searching");
  assert.equal(visibleOrb("waiting_permission", "breathing"), "listening");
  assert.equal(visibleOrb("completed", "composing"), null);
  assert.equal(visibleOrb("composing", "nope"), "working");
});

test("session list uses a text marker", () => {
  assert.equal(sessionMarker("waiting_permission"), "待审批");
  assert.equal(sessionMarker("composing"), "运行中");
  assert.equal(sessionMarker("completed"), null);
});
