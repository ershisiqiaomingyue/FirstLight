import assert from "node:assert/strict";
import test from "node:test";

const { canUpdateInApp } = await import("../src/shell/updateEligibility.ts");

test("npm 装的命令行可以在应用内更新", () => {
  assert.equal(canUpdateInApp({ installKind: "npm", cliPath: "C:\\npm\\codex.cmd", appPath: null }), true);
});

test("只有桌面应用时不提供应用内更新", () => {
  assert.equal(canUpdateInApp({ installKind: "winget", cliPath: null, appPath: "C:\\Programs\\ZCode" }), false);
});

test("winget 通道里命令行与桌面应用并存时也交回应用", () => {
  assert.equal(
    canUpdateInApp({ installKind: "winget", cliPath: "C:\\npm\\qoder.cmd", appPath: "C:\\Programs\\Qoder" }),
    false,
  );
  assert.equal(canUpdateInApp({ installKind: "winget", cliPath: "C:\\npm\\qoder.cmd", appPath: null }), true);
});
