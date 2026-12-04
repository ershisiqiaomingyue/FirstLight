/**
 * 应用内只更新 npm 通道里的包（命令行与对话用的适配器）。
 *
 * winget 通道里带桌面应用的条目（Grok、WorkBuddy、Qoder、ZCode）升级的是应用本身：
 * 它有自己的安装包、签名校验和重启流程，后台静默跑一遍 winget 会把用户正在用的应用换掉。
 * 这类条目只在界面上提示「在应用内更新」，交给应用自己处理。
 * npm 通道装的都是包，不受这条限制；首次安装也不受影响。
 *
 * 这一行选了命令行、命令行却还没装时，先安装，不谈更新。
 */
export function canUpdateInApp(engine: {
  installKind: string;
  cliPath?: string | null;
  acpPath?: string | null;
  appPath?: string | null;
  surface?: "chat" | "cli";
}): boolean {
  if (engine.surface === "cli" && !engine.cliPath) return false;
  if (engine.installKind === "npm") {
    // 只装了适配器、没有厂商命令行时，更新的就是适配器本身。
    return Boolean(engine.cliPath || engine.acpPath);
  }
  return Boolean(engine.cliPath) && !engine.appPath;
}
