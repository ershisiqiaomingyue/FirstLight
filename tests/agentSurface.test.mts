import assert from "node:assert/strict";
import test from "node:test";

// 这个模块只读写 localStorage 里的一个键，用内存版替身跑。
const store = new Map<string, string>();
globalThis.localStorage = {
  getItem: (key: string) => store.get(key) ?? null,
  setItem: (key: string, value: string) => void store.set(key, value),
  removeItem: (key: string) => void store.delete(key),
  clear: () => store.clear(),
  key: (index: number) => [...store.keys()][index] ?? null,
  get length() {
    return store.size;
  },
} as Storage;

const { agentSurface, cliMissing, offersCli, setAgentSurface, surfaceChoices, surfaceFor } = await import(
  "../src/pages/settings/agentSurface.ts"
);

/** 只喂这几个函数真正读的字段。 */
function engine(input: {
  id?: string;
  supportsChat?: boolean;
  cliInstallable?: boolean;
  cliPath?: string | null;
  bundledCli?: boolean;
}) {
  return {
    id: input.id ?? "probe",
    supportsChat: input.supportsChat ?? true,
    cliInstallable: input.cliInstallable ?? true,
    cliPath: input.cliPath ?? null,
    bundledCli: input.bundledCli ?? false,
  } as never;
}

test("两套都装着时对话和命令行都能选", () => {
  assert.deepEqual(
    surfaceChoices(engine({ cliPath: "C:\\npm\\claude.cmd" })),
    ["chat", "cli"],
  );
});

test("没有 codex 命令也照样给命令行，只是要先安装", () => {
  const codex = engine({});
  assert.deepEqual(surfaceChoices(codex), ["chat", "cli"]);
  assert.equal(offersCli(codex), true);
  assert.equal(cliMissing(codex), true);
  assert.equal(cliMissing(engine({ cliPath: "C:\\npm\\codex.cmd" })), false);
});

test("应用自带的运行时不再单列命令行", () => {
  assert.deepEqual(
    surfaceChoices(engine({
      cliPath: "C:\\App\\DeepSeek Harness\\resources\\runtime\\cli\\bin\\dsh.cmd",
      bundledCli: true,
    })),
    ["chat"],
  );
});

test("目录里没有单独命令行的只有对话一种", () => {
  assert.deepEqual(surfaceChoices(engine({ cliInstallable: false })), ["chat"]);
});

test("接不了对话的只有命令行", () => {
  assert.deepEqual(
    surfaceChoices(engine({ supportsChat: false, cliPath: "C:\\Users\\me\\.grok\\bin\\grok.exe" })),
    ["cli"],
  );
});

test("没选过走内置对话，选过按选的来", () => {
  assert.equal(agentSurface(engine({ id: "claude" })), "chat");
  assert.equal(surfaceFor("claude"), "chat");
  setAgentSurface("claude", "cli");
  assert.equal(agentSurface(engine({ id: "claude" })), "cli");
  assert.equal(surfaceFor("claude"), "cli");
  // 换到没命令行这一项的行上，选过的命令行不生效。
  assert.equal(agentSurface(engine({ id: "claude", cliInstallable: false })), "chat");
});

test("旧的 app 键按内置对话读", () => {
  store.set("firstlight.agent-surface", JSON.stringify({ legacy: "app" }));
  assert.equal(surfaceFor("legacy"), "chat");
});