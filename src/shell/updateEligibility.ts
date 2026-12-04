/**
 * 应用内只更新命令行。
 *
 * winget 通道里带桌面应用的条目（Grok、WorkBuddy、Qoder、ZCode）升级的是应用本身：
 * 它有自己的安装包、签名校验和重启流程，后台静默跑一遍 winget 会把用户正在用的应用换掉。
 * 这类条目只在界面上提示「在应用内更新」，交给应用自己处理。
 * npm 通道装的就是命令行，不受这条限制；首次安装也不受影响。
 */
export function canUpdateInApp(engine: {
  installKind: string;
  cliPath?: string | null;
  appPath?: string | null;
}): boolean {
  if (!engine.cliPath) return false;
  return engine.installKind === "npm" || !engine.appPath;
}
