import assert from "node:assert/strict";
import test from "node:test";
import { promptBeams, sessionMarker, visibleOrb } from "../src/pages/conversation/effects.ts";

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
