/**
 * 更新任务的阶段，右下角更新列表和设置里的智能体行共用。
 *
 * 真实安装是后端一次调用，拿不到下载百分比，所以这里只把阶段换成环上的弧长，
 * 表示「走到第几步」。界面用这些值时关掉数字显示，避免把估读当成实际进度。
 *
 * 同一条安装通道（npm / winget）一次只跑一个，同时点了好几个更新时，
 * 排在后面的任务是 `waiting`，环上留空，等前一个跑完才继续。
 */
export type UpdatePhase = "waiting" | "preparing" | "paused" | "installing" | "verifying";

export function phasePercent(phase: UpdatePhase | null | undefined): number {
  switch (phase) {
    case "preparing":
    case "paused":
      return 15;
    case "installing":
      return 65;
    case "verifying":
      return 92;
    default:
      return 0;
  }
}
