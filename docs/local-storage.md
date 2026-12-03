# FirstLight 本地存储与运行目录

Windows 下，`npm run dev:desktop` 使用 `%USERPROFILE%\.fl\dev`，通过 Tauri 打包安装的程序使用 `%USERPROFILE%\.fl\release`。宿主在启动时根据 Tauri 的构建模式选定目录，先初始化存储并配置 WebView，再创建主窗口。两个通道使用相同的目录结构，数据和缓存独立。项目源码有 [开发版与安装版隔离测试](../src-tauri/src/storage.rs)。

| 相对路径 | 用途与当前状态 |
|---|---|
| `config/engines.json` | Rust ACP 引擎档案的读写位置，按需生成 |
| `webview/` | WebView2 用户数据目录，包括浏览器缓存和 `localStorage`。模型偏好与「对话／CLI」选择随各自通道保留 |
| `workspaces/default/` | 对话未选择目录时的默认执行位置。显式选择项目后，Agent 在该项目目录中执行 |
| `run/probes/` | 握手自检、查询引擎档位和 npm 安装命令的执行目录 |
| `cache/npm/`、`tmp/` | 应用发起 npm 安装时的下载缓存和临时目录 |
| `sessions/conversations.sqlite3` | 保存对话、草稿、项目路径、模型选项和 ACP 会话 ID。启动时恢复界面记录，继续发送时按引擎能力恢复 ACP 会话 |
| `plugins/` | 预留 [插件宿主](plugin-system-requirements-20261203.md) 的已安装版本、安装状态和按插件隔离的数据 |
| `artifacts/` | 预留 FirstLight 管理的产物，用户显式导出时使用选定的目的地 |
| `logs/` | 预留应用及插件日志，后续接入日志写入与保留规则 |

## 使用边界

- 旧版 `%APPDATA%\com.firstlight.desktop` 和 `%LOCALAPPDATA%\com.firstlight.desktop` 可能曾由两种构建共用。新版保留原文件，首次启动使用对应的新目录。旧设置需要在新通道重新选择，后续做迁移时需明确目标通道和来源。
- 本机已安装的第三方 CLI、现有登录和引擎自有的历史仍由这些 CLI 管理。应用当前的一键安装沿用 npm 全局安装，可供两个通道探测。FirstLight 管理的配置、工作区和缓存按通道隔离。未来若提供应用托管的引擎或插件，应使用当前通道下自己的目录。
- 新增落盘功能从 Rust 的 `StoragePaths` 派生路径。`webview/` 同时含用户偏好，清理下载缓存时仅处理 `cache/` 和符合生命周期的 `tmp/`，同时保留 `webview/`。

本地 Orca 快照 `tmp/orca-main` 供对照。参考了 `src/main/agent-hooks/server/server-runtime-env.ts` 中从 `userDataPath` 派生运行目录的方式，以及 `src/main/agent-hooks/installation/scripts/managed-hook-script-path.ts` 中用户主目录下的 `.orca` 工具路径。FirstLight 统一从 `~/.fl/<通道>` 派生自己的路径。
