import assert from "node:assert/strict";
import test from "node:test";

const { nextToStart } = await import("../src/shell/updateQueue.ts");

/** 造一条任务；phase 只用到通道是否被占用的判定。 */
function job(id: string, channel: string, phase: string) {
  return { agent: { id, channel }, phase };
}

function ids(jobs: ReturnType<typeof job>[]) {
  return nextToStart(jobs).map((entry) => entry.agent.id);
}

test("两条通道各放一个，同通道的第二个继续排队", () => {
  const jobs = [job("a", "npm", "waiting"), job("b", "npm", "waiting"), job("c", "winget", "waiting")];
  assert.deepEqual(ids(jobs), ["a", "c"]);
});

test("同通道正在安装时不再放行第二个", () => {
  const jobs = [job("a", "npm", "installing"), job("b", "npm", "waiting"), job("c", "winget", "waiting")];
  assert.deepEqual(ids(jobs), ["c"]);
});

test("验证阶段仍然占着通道", () => {
  assert.deepEqual(ids([job("a", "npm", "verifying"), job("b", "npm", "waiting")]), []);
});

test("暂停和准备中的任务不会被自动放行", () => {
  assert.deepEqual(ids([job("a", "npm", "paused"), job("b", "winget", "preparing")]), []);
});

test("一轮里每条空闲通道只起一个任务", () => {
  const jobs = [
    job("a", "npm", "waiting"),
    job("b", "winget", "waiting"),
    job("c", "npm", "waiting"),
    job("d", "winget", "waiting"),
  ];
  assert.deepEqual(ids(jobs), ["a", "b"]);
});
