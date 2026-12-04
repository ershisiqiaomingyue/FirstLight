import assert from "node:assert/strict";
import test from "node:test";

const { surfaceFor } = await import("../src/pages/settings/agentSurface.ts");

test("new and legacy conversation preferences always resolve through ACP chat", () => {
  assert.equal(surfaceFor("claude"), "chat");
  assert.equal(surfaceFor("legacy"), "chat");
  assert.equal(surfaceFor(null), "chat");
});
