import assert from "node:assert/strict";
import test from "node:test";

// enginePrefs 只在函数体里摸 window.localStorage，先装个假的再导入即可。
const store = new Map<string, string>();
Object.defineProperty(globalThis, "window", {
  configurable: true,
  value: {
    localStorage: {
      getItem: (key: string) => store.get(key) ?? null,
      setItem: (key: string, value: string) => void store.set(key, value),
      removeItem: (key: string) => void store.delete(key),
    },
  },
});

const { clearChoices, forgetChoice, rememberedChoices, rememberChoice } = await import(
  "../src/pages/conversation/enginePrefs.ts"
);

test("a remembered model comes back for the same engine only", () => {
  store.clear();
  rememberChoice("claude-acp", "model", "opus");
  rememberChoice("claude-acp", "mode", "plan");
  assert.deepEqual(rememberedChoices("claude-acp"), { model: "opus", mode: "plan" });
  // 别的引擎不该被上一台的选择带跑。
  assert.deepEqual(rememberedChoices("dsh"), {});
  assert.deepEqual(rememberedChoices(""), {});
});

test("a later choice overwrites the earlier one without dropping siblings", () => {
  store.clear();
  rememberChoice("dsh", "model", "deepseek-v4-flash");
  rememberChoice("dsh", "reasoning_effort", "high");
  rememberChoice("dsh", "reasoning_effort", "max");
  assert.deepEqual(rememberedChoices("dsh"), {
    model: "deepseek-v4-flash",
    reasoning_effort: "max",
  });
});

test("restoring an engine default removes only that preference", () => {
  store.clear();
  rememberChoice("dsh", "model", "deepseek-v4-flash");
  rememberChoice("dsh", "reasoning_effort", "high");
  forgetChoice("dsh", "model");
  assert.deepEqual(rememberedChoices("dsh"), { reasoning_effort: "high" });
  forgetChoice("dsh", "reasoning_effort");
  assert.deepEqual(rememberedChoices("dsh"), {});
});

test("empty ids are ignored instead of writing a junk entry", () => {
  store.clear();
  rememberChoice("", "model", "opus");
  rememberChoice("claude-acp", "", "opus");
  rememberChoice("claude-acp", "model", "");
  assert.deepEqual(rememberedChoices("claude-acp"), {});
});

test("corrupt or wrongly shaped storage falls back to nothing remembered", () => {
  store.clear();
  store.set("firstlight.engine-prefs", "{oops");
  assert.deepEqual(rememberedChoices("claude-acp"), {});

  store.set("firstlight.engine-prefs", JSON.stringify(["claude-acp"]));
  assert.deepEqual(rememberedChoices("claude-acp"), {});

  store.set(
    "firstlight.engine-prefs",
    JSON.stringify({ "claude-acp": ["opus"], dsh: { model: 7, mode: "plan" } }),
  );
  assert.deepEqual(rememberedChoices("claude-acp"), {});
  assert.deepEqual(rememberedChoices("dsh"), { mode: "plan" });
});

test("clearing forgets every engine and lets a new choice start fresh", () => {
  store.clear();
  rememberChoice("claude-acp", "model", "opus");
  rememberChoice("dsh", "reasoning_effort", "high");
  clearChoices();
  assert.deepEqual(rememberedChoices("claude-acp"), {});
  assert.deepEqual(rememberedChoices("dsh"), {});
  // 清完之后再选一次照样能存，不是把写入也一起废掉。
  rememberChoice("dsh", "model", "deepseek-v4-flash");
  assert.deepEqual(rememberedChoices("dsh"), { model: "deepseek-v4-flash" });
});
