import type { UpdatePhase } from "./updatePhases";

/** 排队判定只需要这两样：任务属于哪条安装通道，走到哪个阶段。 */
export type QueueEntry = { agent: { id: string; channel: string }; phase: UpdatePhase };

function occupying(phase: UpdatePhase): boolean {
  return phase === "installing" || phase === "verifying";
}

/**
 * 挑出这一轮该开跑的任务。
 *
 * 同一条安装通道（npm / winget）一次只跑一个：npm 写同一个全局 prefix，
 * winget 的安装程序本身互斥。两条通道之间互不影响，所以两边各能占一个。
 *
 * 纯函数，不碰后端也不改入参 —— 队列顺序改动要能被测试钉住。
 */
export function nextToStart<T extends QueueEntry>(jobs: readonly T[]): T[] {
  const busy = jobs.filter((job) => occupying(job.phase)).map((job) => job.agent.channel);
  const started: T[] = [];
  for (const job of jobs) {
    if (job.phase !== "waiting") continue;
    if (busy.includes(job.agent.channel)) continue;
    busy.push(job.agent.channel);
    started.push(job);
  }
  return started;
}
