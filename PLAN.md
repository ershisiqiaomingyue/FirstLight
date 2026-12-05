# FirstLight 工作计划

下一步：验收新版智能体 `/` 指令。桌面验证有缓存的旧对话重启后收到更新、同目录会话隔离、不支持恢复时保留原 ID、空闲推送和中文输入法组合态。DeepSeek Harness 账户恢复后补验实际清单。通过后按[开发总需求](docs/bot-conversation-worktree-requirements.md)推进第 2 项本机 worktree。

独立待验收：使用已登录的 Codex / Claude 订阅账号和实际第三方余额接口验证额度，按需扩充未识别的厂商认证方式。

## 进度
- 新建 PLAN.md，运行 `rg -n 下一步 PLAN.md`，已定位当前任务。
- 新增对话页需求设计，运行 `rg -n`，已定位 7 节、CHAT-01 至 CHAT-08 和 M0 至 M3。
- 新增 GLOSSARY.md，运行 rg 检查术语条目，9 项通过。
- 补齐首发回执查询、发送并发约束和页面状态示例。运行 rg，定位接口、用例 11 和验收映射。
- 已跑 PowerShell 文档校验，需求 8/8、验收映射 11/11、本地链接 2/2。已核对 ACP 分支的三份 crate 清单及模拟引擎测试入口。本轮验收对象是设计文档。
- 更新 effects 测试覆盖输入框与圆形按钮的 Beam 状态。npm test 首次运行失败，promptBeams 尚未导出。
- 在 effects.ts 接入 Beam 状态，npm test 通过 3 项。
- ConversationPage.tsx 接入输入框与圆形发送或停止按钮，npm run build 通过。
- rain.css 完成深色圆形按钮和键盘焦点样式，npm run build 通过。
- Chrome 无头浏览器通过 7 项页面检查，覆盖尺寸、发送、停止和减少动态效果。
- 将发送和停止按钮尺寸对齐 Rain UI 左侧加号，rg 确认 size-8、16px 光效半径和 size-4 图标。
- 清除 rain.css 的旧 52px 尺寸，npm run build 通过，npm test 通过 3 项。
- Chrome 实测左侧加号与右侧操作按钮均为 32×32 CSS px。
- ConversationPage.tsx 允许有正文时启动发送。首次缺工作区打开目录选择器，取消保留草稿，点击与 Enter 共用提交路径。npm test 通过 3 项。
- 更新验收断言，有正文时输入框和发送按钮同时点亮。实现前 npm test 在 composer=false 处失败。
- effects.ts 在正文可提交时同时开启输入框和发送按钮的官方光效。npm test 通过 3 项。
- rain.css 增加有正文时的静态对比样式，关闭动效时仍可辨认。npm run build 通过。
- Chrome 使用模拟 Tauri 接口通过 5 项页面检查，覆盖空白、有正文、取消目录选择及 Enter 选目录后提交。
- rain.css 用 Rain UI 语义颜色派生输入区及按钮状态 token，npm run build 通过。
- ConversationPage.tsx 改用 Rain UI Button，并将输入区背景接到主题 token，npm run build 通过。
- 新增 AGENTS.md，rg 定位到组件来源、shadcn 技能和主题规则。
- 新增 design.md，记录组件来源、状态对照和主题 token。PowerShell 校验两份规范文档的本地链接通过。
- Chrome 已验证 32px Rain UI Button、空白禁用、可发送与 hover 底色不同、键盘焦点描边可见。
- AGENTS.md 登记 17 项 UI/UX 项目和调用流程，PowerShell 校验名称、顺序和上游链接格式 17/17，本地文件 3/3。
- 按本机可读技能和 Rain UI 实际导出精简 AGENTS.md。已校验 Rain UI 导出 6/6、本机技能 2/2，Taste 与 Impeccable 仅按需候选。
- 安装 Taste Skill 到用户级技能目录，已核实 design-taste-frontend 的 SKILL.md 和 scripts/gate.mjs。
- 安装 Impeccable 到用户级技能目录，已核实 SKILL.md、Windows 启动器及审阅指南。
- AGENTS.md 更新为两项已安装的实际技能名，rg 确认入口匹配。
- design.md 记录桌面导航、自绘菜单栏和悬浮磨砂输入框。rg 验证对应章节。
- 新建 DesktopChrome.tsx，自绘顶部菜单及窗口操作，抽出主页、产物和学习导航。tsc 通过。
- ConversationPage.tsx 接入桌面框架，按目录归组历史，连接导航占位页与悬浮输入区。tsc 通过。
- rain.css 实现三列无分割线布局、玻璃表面 token 和浮动输入区，npm run build 通过。
- tauri.conf.json 设置主窗口使用自绘框架。PowerShell JSON 校验 decorations=false。
- capabilities/default.json 增加自绘主窗操作权限，4 项经桌面 schema 核实。
- DesktopChrome.tsx 改成纯图标导航，保留名称和悬停提示，tsc 通过。
- rain.css 将导航栏收窄到 48px、图标按钮统一为 36px，输入框玻璃面增加柔和反光。npm run build 通过。
- DesktopChrome.tsx 将 Rain UI 头像固定在导航最底部，并接入本机用户弹层。tsc 通过。
- design.md 补充 48px 图标栏和左下角头像定位，rg 验证通过。
- Chrome 模拟 Tauri 桥接通过 14 项检查，含 48px 图标栏、头像弹层、860×560 布局、菜单与发送停止。cargo check --locked 已通过。
- DPI 感知的 Win32 几何检查确认主窗口顶部与客户区对齐。最终 npm 构建和 3 项单测通过。
- rain.css 仅降低输入框及其垂直留白，rg 核实最大宽度仍为 640px。
- DesktopChrome.tsx 将默认头像背景设为透明，保留 Rain UI 按钮的 hover 反馈。npm run build 通过。
- 浏览器定位 Rain UI Textarea 的 72px 默认最小高度，输入框覆盖为可容纳两行的 48px 文本区。npm run build 通过。
- Chrome 实测输入框宽度保持 640px、高度低于 125px，头像常态透明且 hover 底色可见。
- design.md 记录共享右侧卡片、Bot Avatar 和头像设置，rg 定位通过。
- DesktopChrome.tsx 恢复头像菜单的设置入口，选择后关闭弹层并切换页面，tsc 通过。
- ConversationPage.tsx 改成单一右侧主区，恢复 Bot Avatar 并连接可持久化的光效设置。tsc 通过。
- rain.css 设置共享卡片左上、左下两角，右侧保持直边。npm run build 通过。
- ConversationPage.tsx 删除空状态目录和引擎控件，保留输入框目录入口和首次发送选目录。npm run build 通过。
- Chrome 通过共享卡片、头像设置、光效开关及首次发送验证。3 项单测通过。
- 浏览器原布局包含关系断言失败。ConversationPage.tsx 增加共享卡片，包住 Bot／项目侧栏与主区。tsc 通过。
- rain.css 将圆角、裁切和背景移到共享内容卡片，两个内部分区共用一个表面。npm run build 通过。
- design.md 修正内容卡片边界。Chrome 复测包含关系、外圆角、透明分区、四个页面复用和窄窗布局通过，3 项单测通过。
- ConversationPage.tsx 移除侧栏的新建对话按钮，并标记当前页面供分割线使用。tsc 通过。
- rain.css 给对话主区增加上下留白的 1px 分割线，清理侧栏旧按钮样式。npm run build 通过。
- design.md 补充对话分割线和新建入口。Chrome 已确认分割线尺寸、侧栏删除及文件菜单可新建对话。
- 新增 WorkspaceSidebar.tsx，复用 Rain UI 搜索和图标，提供可筛选 Bot 与项目预览，tsc 通过。
- DesktopChrome.tsx 在窗口操作按钮左侧加入 Rain UI Debug 勾选框，rg 核对受控回调与可访问名称。
- ConversationPage.tsx 接入新侧栏和 Debug 状态，启用时回到主页，保留真实会话。tsc 通过。
- rain.css 完成 Debug 横排、搜索、Bot 行和项目树样式，并将 Bot／项目限定在主页，其他页面占满卡片。npm run build 通过。
- design.md 明确主页独有侧栏、其他页面全宽，以及 Debug 模拟规则。rg 定位通过。
- Chrome 验证 Debug 勾选和筛选、模拟 Bot 选中、保留真实历史，产物／学习／设置均使用卡片全宽。
- 对照 Android-Toolkit ChatDebugPicker，DesktopChrome.tsx 将预览勾选移动到 Debug 按钮打开的组件调试浮窗。tsc 通过。
- 从 Orca 857de27 引用 5 张侧栏头像素材并附原始 MIT 许可，6 个文件哈希校验通过。
- Orca 参考检出移到项目 tmp/orca，git 核实 857de27 与忽略规则。
- WorkspaceSidebar.tsx 对照 Orca 使用相同 Bot 头像样例，加入叠放群头像、时间、箭头和层级。tsc 通过。
- rain.css 按 Orca 调整预览侧栏配色、48px 行、叠放头像、时间和项目树。npm run build 通过。
- AGENTS.md 记录 Orca 稳定相对路径，git 核实参考检出可用。
- design.md 记录 Debug 浮窗行为和 Orca 参考提交及素材许可，rg 与许可文件路径校验通过。
- Chrome 验证 Debug 浮窗两步开启、7 行头像渲染、关闭浮窗保留预览、搜索聚焦及取消勾选恢复真实历史。3 项单测通过。
- 截图发现长 Bot 名称撑宽预览列，已限制网格内在尺寸，npm run build 通过。
- Chrome 复测 1120px 和 860px 侧栏各行都在边界内，时间与箭头未被截断。
- 浏览器旧菜单右向展开断言失败。新增 BotSidebarMenus.tsx，复用 Rain UI 向右弹层、二级菜单、单选和勾选项，tsc 通过。
- WorkspaceSidebar.tsx 接通模拟排序、过滤、新建 Bot／群组，tsc 通过。
- rain.css 让对话侧栏与主区共享卡片底色，菜单、开关和选中态继承 Rain UI 语义色。npm run build 通过。
- design.md 补充右向菜单和共用底色。Chrome 验证主菜单与二级菜单右向展开、暂停和休眠筛选、改序、从空白添加模拟 Bot；3 项单测通过。
- WorkspaceSidebar.tsx 改为项目直接包含对话，Agent 使用 Rain UI ProviderLogo，删除分支和插头。rg 定位新入口。
- ConversationPage.tsx 将项目加号接入现有目录选择器，目录立即进入项目列表并成为新对话工作区。tsc 通过。
- rain.css 处理项目二级对话的标题与 Agent 两行样式，移除分支专属样式。npm run build 通过。
- design.md 记录项目加号和 Agent 图标约定。Chrome 复测通过：项目直属对话、Codex 品牌标、打开空目录后用该目录发送；旧布局断言曾失败。
- DesktopChrome.tsx 在头像 Popover 内打开设置，加入返回按钮和 Rain UI Switch。rg 已定位接线。
- ConversationPage.tsx 将光效设置接到头像浮窗，保留本机持久化。npm run build 通过。
- 新建 SettingsDialog.tsx，用 Rain UI Dialog 搭建居中大设置卡和双栏布局。tsc 通过。
- DesktopChrome.tsx 头像菜单打开居中设置 Dialog，关闭后焦点回到头像。npm run build 通过。
- design.md 记录居中设置浮窗。Chrome 通过标准和最小窗口居中、即时设置保存、Esc 关闭及原页和焦点恢复检查。
- 移动 src/conversation/api.ts 到 src/pages/conversation/api.ts，Test-Path 验证通过。
- 移动 src/conversation/BotSidebarMenus.tsx 到 src/pages/conversation/sidebar/BotSidebarMenus.tsx，Test-Path 验证通过。
- 移动 src/conversation/ConversationPage.tsx 到 src/pages/conversation/ConversationPage.tsx，Test-Path 验证通过。
- 移动 src/conversation/effects.ts 到 src/pages/conversation/effects.ts，Test-Path 验证通过。
- 移动 src/conversation/types.ts 到 src/pages/conversation/types.ts，Test-Path 验证通过。
- 移动 src/conversation/WorkspaceSidebar.tsx 到 src/pages/conversation/sidebar/WorkspaceSidebar.tsx，Test-Path 验证通过。
- 移动 src/DesktopChrome.tsx 到 src/shell/DesktopChrome.tsx，Test-Path 验证通过。
- 移动 src/SettingsDialog.tsx 到 src/pages/settings/SettingsDialog.tsx，Test-Path 验证通过。

- src/pages/conversation/Composer.tsx 提取输入、键盘与光效组件，已核对写入内容。
- src/pages/conversation/ConversationThread.tsx 提取消息、空状态及授权卡片，已核对写入内容。
- src/pages/conversation/effects.ts 集中回合运行状态逻辑，已核对写入内容。
- src/pages/conversation/sidebar/WorkspaceSidebar.tsx 更新侧栏与资产相对路径，已核对写入内容。
- src/shell/DesktopChrome.tsx 连接独立设置目录，已核对写入内容。
- ConversationPage.tsx 保留对话与项目状态，应用壳与其他页面从入口分离，已核对写入内容。
- tests/effects.test.mts 完成页面目录接线，rg 核对通过。
- src/pages/artifacts/ArtifactsPage.tsx 完成页面目录接线，rg 核对通过。
- src/main.tsx 完成页面目录接线，rg 核对通过。
- src/App.tsx 完成页面目录接线，rg 核对通过。
- src/pages/learn/LearnPage.tsx 完成页面目录接线，rg 核对通过。

- src/shell/desktop.css 归档桌面壳与共用空状态样式，文件写入校验通过。
- src/pages/conversation/sidebar/sidebar.css 归档项目和 Bot 侧栏样式，文件写入校验通过。
- src/pages/conversation/conversation.css 归档对话布局及输入框样式，文件写入校验通过。
- src/styles/rain.css 只保留全局样式入口和共享主题 token，文件写入校验通过。
- AGENTS.md 补充页面目录、页面专属模块与应用壳放置规则，rg 核对新目录。
- npm run build 和 3 项单测通过。Chrome 验证独立页面切换、草稿、发送停止、设置、Debug 素材和最小窗口布局。
- 使用非递归空目录清理，确认 src/conversation 已移除且无旧路径引用。
- 宽屏浏览器检查复现主页侧栏宽度 0。sidebar.css 移除拆分时残留的全局 display:none 与桌面导航规则，rg 确认侧栏只剩一处基础定义。
- desktop.css 收回全局导航样式并解除主区布局对页面类型的限制，rg 校验通过。
- conversation.css 显式指定侧栏和对话区各自的网格区域，npm run build 通过。
- Chrome 针对复现问题实测 1560px／DPR2 和 860px，侧栏可见、聊天列占剩余宽度、输入框和头像与聊天列对齐；切页后布局正常。
- 查清 tmp/orca-main 触发整页刷新：Vite 递归监听整个项目根目录且不读 .gitignore，变动文件不在模块图时回落 full-reload，任意 tsconfig.json 变动还会清缓存后强制重载；已用 1471 端口复现。
- vite.config.ts 增加 server.watch.ignored 排除 tmp。1471 端口 A/B 复测：tmp 内 html 与 tsconfig.json 变动均无输出，根目录 html 仍打印 page reload；npm run build 在 WorkspaceSidebar.tsx 的 import.meta.glob 上报缺 vite/client 类型，为既有问题，与本改动无关。

- 建 crates/ 私有 workspace（resolver=2，成员 acp-core、agent-catalog，publish=false，可相对路径被 src-tauri 依赖）。acp-core 从 core-libs 的 acp 分支 git archive 到位（11 个文件），agent-client-protocol 用镜像里的 =5.0.0。cargo test -p agent-catalog 7 passed。
- 新增 crates/agent-catalog：按档位（一级 claude/codex/dsh、二级 workbuddy/grok、三级 kimi/qoder/zcode、其他 gemini/opencode）登记集成方式枚举 Integration（Acp/CliOnly/AppOnly）、安装方式 InstallMethod（Npx/Global/Manual），并探测本机 CLI 与 App 目录。
- 新增 src-tauri/src/agent.rs：只包 acp-core 的 EngineManager（open/prompt/cancel/answer/set_option/shutdown），不碰界面状态、不用 tauri。
- 重写 src-tauri/src/lib.rs：删掉内存假后端，snapshot/refresh_agents/install_agent/debug_handshake/submit_turn/cancel_turn/answer_permission/set_session_option/save_draft 全部走真实 ACP；事件泵把 session/update 翻成 phase、消息、工具卡、用量与通知，并通过 conversation://snapshot 广播。
- cargo check --manifest-path src-tauri\Cargo.toml 通过：先报 E0599/E0308（PermissionAsked.input 是 Option<Value>），改成 as_ref 后 Finished，无警告。
- run() 改为 build + run 回调：RunEvent::Exit 时 block_on(shutdown()) 收子进程，避免 npm/dsh/gemini 在后台留孤儿。

- src/pages/conversation/pickers.tsx：AgentPicker 用 Rain UI Select 按档位分组列目录、未装项写明原因且禁选；SessionControls 从 configOptions 认 model/thought_level/mode 三类，模型与思考强度复用 Rain UI ModelProviderPicker，回写只用引擎给的 option id 与 value id（dsh 的复合模型值原样回传）。
- ConversationPage.tsx 接上引擎选择、切换模型与思考强度：未选引擎时自动取第一个 ready，会话内锁引擎（换引擎等于换会话），回合运行中禁用控件；setSessionOption 回包直接替换该会话 options。npx tsc --noEmit 与 npm run build 均通过。
- Debug 按钮改为纯图标（aria-label/title 为 Debug）。新增 src/shell/DebugPanel.tsx：「引擎自检」跑 refresh_agents 与逐引擎 debug_handshake，把通道、steps、错误写进等宽日志区；desktop.css 补 .desktop-debug-log 的滚动、等宽与换行。
- 新增设置分类「智能体」：AgentSettings 打开即 loadSnapshot 自动检测，分档列出每个引擎的 CLI 路径与应用路径，缺失项给一键安装（npm 全局 / npx 临时 / 手动只给说明），每行「对话 / CLI」选择框存在本机并即时反馈到对话页（选 CLI 的引擎不再出现在智能体选择器）。design.md 第 28、38 行同步更新。
- 本轮验证：npx tsc --noEmit 无输出，npm run build ✓ built in 1.80s（仅 500 kB 分包提示），npm test 3 passed；1471 端口起 Vite 拉到 /、main.tsx、AgentSettings、agentMode、SettingsDialog、DebugPanel、ConversationPage 全部 200 并完成转换。
- Debug 浮窗补第三项「会话控件」：只读快照，打印对话页可选引擎、被设为 CLI 而排除的引擎，以及每个会话的选项 kind/id/当前值/档位数，用来核对模型与思考强度确实由引擎回带。
- core-libs 的 acp 分支逐个看过（10 个目录）：acp-core 已拉（11 文件）；agent-client-protocol 与 -derive 不抄，改用镜像上的 =5.0.0；agent-core 343 文件且强依赖 android-core/document-core/os-core/remote-core，与本机桌面端无关，不拉；tool-core 是宿主执行工具时的契约与路径策略，对话收发用不到，不拉；terminal-core 只有 8 个源文件、纯逻辑（PTY 由宿主建），是「CLI 通道」真正落地时要的那块，受 remote-core（62 文件）依赖拖累，等实现 CLI 时再剥依赖拉入；其余 android/os/remote/document-core 无关。
- 新增 crates/acp-core/examples/handshake.rs：一条命令跑通 connect → initialize → session/new 并打印每个 configOption 的 id/当前值/档位数，用来在终端证明 ACP 通道（cargo run --manifest-path crates\Cargo.toml -p acp-core --example handshake -- <engine_id> <绝对路径> [prompt]）。
- 握手自检实跑（本机）：dsh ✓ 已连接 deepseek-harness-acp（协议版本 1）· load=false resume=true，会话 0408618d… · 选项 2 个（model = ["deepseek-official","deepseek-v4-flash"] 4 档、reasoning_effort = high 4 档）；claude-acp ✓（全局装 @zed-industries/claude-code-acp 后）已连接 @zed-industries/claude-code-acp · load=true resume=true，选项 2 个（model = "balanced[1m]" 5 档、mode = "default" 5 档 —— claude 侧没有 thought_level，思考强度只有 dsh 这类引擎才有）；gemini 已连接 gemini-cli（load=true resume=false），session/new 报 Gemini API key is missing，属凭据未配，非通道问题。
- 修一个真 bug：ACP 要求 cwd 是绝对路径，新会话默认 workspace 为空，dsh 直接回 Invalid params: cwd must be an absolute path。lib.rs 新增 resolve_workspace：空值落到用户主目录、相对路径补成绝对路径、目录不存在给中文错误，submit_turn 改走它。cargo check 通过。
- 记一个待修：npx/`*.cmd` 那一层是 cmd.exe → node，启动超时后我们只 cancel 掉连接任务，Windows 上孙进程会留成孤儿（node 占着管道，终端看着像卡住）。要彻底收干净得拿子进程 pid 做 taskkill /T 或 JobObject，SDK 侧的 AcpAgent 没把 pid 露出来。



- 查清 claude 通道发消息必报「selected model 不存在」的原因：本机 `C:\Users\95233\.claude\settings.json` 把 `ANTHROPIC_MODEL` 指到 `balanced[1m]`、sonnet 指到 `codeArts-ds[1m]`、haiku 指到 `smart[1m]`，而它指向的代理 `http://127.0.0.1:3065/v1/models` 只提供 `deepseek-v4.1-flash` 一个模型（DeepSeek-V4.1-Flash，reasoning_efforts low/high/max）。别名指的三个名字上游根本不存在 —— 是配置/上游问题，不是 ACP 通道问题。
- 换 `model=opus`（映射到 `deepseek-v4.1-flash[1m]`）后一条完整回合真跑通：`已切 model → opus，引擎回报当前值 "opus"` → `agent · text_delta "收到"` → `事件 · usage` → `回合结束 · Ok(EndTurn)`。这就是「选智能体 → 发消息 → 收消息 → 切模型」在协议层的实证。
- handshake 示例两处修正：事件打印原来读 `sessionUpdate`（我们的 AgentEvent 形状是 `type`/`text`），只打得出 `agent · ?`，改成读 `type` 并带上增量文本；事件窗口 40 → 200，否则看不出正文真的流出来。
- gemini `Gemini API key is missing`、dsh `Insufficient Balance` 都是账号/凭据侧的事，通道本身已握手成功，不作为待修项。
- 新增档位记忆：`src/pages/conversation/enginePrefs.ts` 按引擎记住上次的模型/思考强度/模式（localStorage `firstlight.engine-prefs`，读档坏了一律当没存过）；`submit_turn` 新增 `optionPrefs`，在会话连上之后、发第一条消息之前按引擎自己 `configOptions` 的顺序依次 `set_config_option` 套用 —— 顺序很关键，有的引擎换模式会把模型重置回默认档。切失败只打一行日志、不拦住这轮消息。
- 新增 `src-tauri/src/agent.rs::ordered_prefs` 与 3 个单测（跟随引擎顺序、丢掉引擎没有的档位、空集合不下发），`cargo test --lib` 3 passed；`tests/enginePrefs.test.mts` 4 个单测（按引擎隔离、后者覆盖前者、空 id 丢弃、存储损坏回落），`node --test` 7 passed；`npx tsc --noEmit`、`cargo check` 均通过。

- 修掉「换模型顺手把思考强度打回默认档」的静默丢档：dsh 换模型后 `reasoning_effort` 从 `max` 掉回 `high`，用户刚选的档位没了。`acp-core` 的 `set_config_option` 改成：切换前留一份选项快照 → 发切换 → 比对引擎回的选项集 → 被顺手改掉的其它项按原值再设回去（只认 `model` / `thought_level` / `mode` 三类，且原值必须还在新清单里，否则硬设回去只会再报一次错）。三条通道（`set_config_option` / `set_model` / `set_mode`）抽成 `apply_config_option`；`merge_option_change` 与 `options_to_restore` 是纯函数。
- `cargo test -p acp-core --lib` 33 passed（原 26，新增 7 条：未动的不碰、被重置的还原、引擎不再提供的值不强设、被切的那项永不还原、未知 category 交给引擎、老式回包只改当前值、新式回包整集替换）。
- 真机验证（重启 dev 桌面后跑）：选 DeepSeek Harness → 发一条（回 `Insufficient Balance`，会话仍在）→ 思考强度 Max → 模型从 `DeepSeek-V4.1-Flash` 切到 `DeepSeek-V4-Pro` → 后端 `model = ["deepseek-account","deepseek-v4-pro"]`、`effort = max` 保持不变，界面标签同步为 `选择模型，当前 DeepSeek-V4-Pro` / `选择思考强度，当前 Max`。这是「切模型、切思考强度无感」的实证。
- Debug 浮窗六项自检在真窗口里逐项点过：`探测智能体` 回「目录 10 项 · 可对话 4 项」并逐条打印 CLI 与应用路径；`档位记忆` 回 `Claude Code：model = opus` / `DeepSeek Harness：reasoning_effort = max · model = ["deepseek-account","deepseek-flash"]`；日志区 `aria-live` 正常回显。Debug 按钮仍是纯图标（量到 32px、innerText 为空）。截图 tmp/probe/shots/debug-panel.png。
- 重启 dev 桌面后 `localStorage["firstlight.engine-prefs"]` 仍在（claude=opus、dsh reasoning_effort=max、dsh model 那组），新会话开出来直接是上次那套档位 —— 档位记忆跨进程有效。
- claude 一条完整回合真跑通（`只回一句话：claude 通了。` → `claude 通了。`，95233 · Claude Code），模型是 `Opus`（别名，落到 `deepseek-v4.1-flash[1m]`）；引擎仍会回带 `balanced[1m]` 这个上游并不存在的名字，界面不再自动选它。

- 待办（明早继续）：`usage.rs` 只认 Claude 的 transcript，dsh 与 codex 的用量还没接；`map.rs` 仍留着 `tool-core::AgentEvent` 的旧注释；`submit_turn` 里 `resolve_workspace` 有一次多余调用；npx 与 `*.cmd` 启动超时后孙进程会留孤儿（要 `taskkill /T` 或 JobObject）；dsh 余额不足属账号侧，通道本身已握手成功。


## 光效与思考指示按 libraries-dev 规则收口（2026-12-03 凌晨）
- 四个包（border-beam 1.4.1、thinking-orbs 0.3.2、bot-avatars 0.2.2、distortion-waves 0.1.0）都已在用：Composer 的输入区光效、发送按钮光效，对话空态的 BotAvatar，运行中的 ThinkingOrb，权限卡的 DistortionWave。本轮对着技能里的放置规则逐条核了一遍。
- 发送/停止按钮的光效从 size="sm"（旋转型）改成 size="pulse-inner"：规则是「按钮用 pulse-inner、输入框用 pulse-outside」；输入区用的 composer 场景 size="md" + active 不变。
- 运行中指示的 ThinkingOrb 从 aria-label={phaseLabel} 改成 aria-hidden="true"：它右边紧挨着同一句阶段文案，canvas 再自报一次「Thinking…」等于读屏念两遍；包内自带 role="img" 与默认 label，所以只有在旁边没有文字时才该给 label。
- 三个包的 reduced-motion 都是包内自己处理（border-beam 的 pulse 块、thinking-orbs 的 useReducedMotion、bot-avatars 的 matchMedia 分支），我们没有覆盖它；FirstLight 自己的光束开关是用户偏好，不是无障碍替代，两者并存。
- 真窗口验证（CDP）：新建对话后连发两轮 claude。运行中量到 canvas 64x64、aria-hidden="true"，label 从 Thinking… 走到 Composing…，右侧阶段文案「已连上，等首字」同时可见；发送按钮在运行中切成「停止」，光效包装元素空闲与运行两态都在渲染。截图 tmp/probe/shots/orb-running.png。
- 顺手记一条探针经验：菜单「新建对话」只能靠 pointerdown 打开，合成 click 不行；触发器是 header 里的 button 而不是 header 本身（tmp/probe/fresh-claude.js）。
- npx tsc --noEmit 无输出，npm test 8 passed。
## 智能体安装：从三条路收成一条（2026-12-03 凌晨）

- `InstallMethod` 由 `Npx / Global / Manual` 三档收成 `Npm { packages } | Manual { url }` 两档（`crates/agent-catalog/src/catalog.rs`）。理由是拆成两条命令只会把「一键安装」做成两次等待、两个失败点：适配器装上了本体没装，界面还是「未安装」，用户不知道哪步没成。claude / codex 各把厂商 CLI 与适配器列进同一条 `npm i -g`（`@anthropic-ai/claude-code` + `@zed-industries/claude-code-acp`、`@openai/codex` + `@zed-industries/codex-acp`），dsh / gemini / opencode 各自本体一条。
- `install_agent` 改 async + `tauri::async_runtime::spawn_blocking`：原来在 async fn 里直接 `Command::output()`，一次 npm 安装能把 runtime 线程堵 30–60 秒。装完重新探测并回新的 Snapshot；**npm 说装完了但 PATH 上仍找不到 CLI 时不许报成功**，给「重开一次应用再检测」（PATH 是进程启动时抓的）。
- 前后端文案对齐：`install_kind` 出 `npm`，`install_label` 出 `npm i -g <packages>`；`AgentSettings` 按钮写「一键安装 / 如何安装」，`DebugPanel` 的安装清单写「npm 一键安装」。按钮写字是动作不是名词——「安装方式」看着像标签，点下去才知道只给一句提示。
- 未接入的引擎（二级三级那五家）原来连按钮都不渲染，用户看到「未接入」只能自己上网搜；现在只要没就绪就给按钮，手动档点出来是「Kimi CLI：去 https://kimi.moonshot.cn 安装」。
- 行右侧那半句话改成本机事实三分：有 CLI 写「仅 CLI」、只有桌面应用写「只有应用」、都没有写「未接入」。原来一律写「仅 CLI」，装了 WorkBuddy 的人会以为命令行也能用了。
- 二级三级继续走 `Manual`，不是懒得接：2026-12-03 逐个 `npm view` 过像那么回事的名字——`kimi-cli` 是 0.0.2 的空壳、`zcode` 是 0.0.1、`grok-cli` 挂在无关的 whitesmith 名下、`@workbuddy/cli` 也不是官方。把它们写进一键安装，用户装到的是别人的包。这条写进了 `Manual` 的注释，并加两条测试兜住（`chat_capable_engines_are_one_click_installable`、`install_packages_are_well_formed`）。
- 真机验证（CDP，1470 端口 dev 桌面）：设置 → 智能体列出 10 个引擎，一级三个「对话」可用；点 opencode 那一行的「一键安装」→ 按钮变「安装中」→ 18 秒后该行翻成 `opencode / SST / CLI · C:\nvm4w\nodejs\opencode.cmd`，运行中六次采样都还停在「未安装 · 安装中」，说明是安装真的跑完才刷新，不是点了就假刷新。截图 tmp/probe/shots/agents-settings-before.png、agents-settings-after.png、agents-settings-manual.png。**本机因此多装了全局包 opencode-ai，不想要就 `npm uninstall -g opencode-ai`。**
- dsh 的 `DSH_HOME=""` 语义核对过：预设里的空 env 表示「沿用引擎自身配置」而不是清空，本机父进程带 `DSH_HOME=C:\Users\95233\.dsh` 时 `handshake dsh` 仍然连上（deepseek-harness-acp，协议版本 1，model 与 reasoning_effort 各 4 档），所以保持原样。
- 扫尾：`map.rs` 头注释里指向 `tool-core::AgentEvent` 的说法改成本机 JSON（这个 crate 不依赖宿主事件类型，握手示例与桌面端共用）；`submit_turn` 里第二次 `resolve_workspace` 不删——会话里存的是上一轮的字符串，目录可能这期间被删，早一步拦住能给出「工作区不存在」而不是让引擎抛 RPC 错误，理由写进注释。
- 第 3 项到此收口：core-libs 的 `acp` 分支已逐个看过，acp-core 已拉且文件集与本机一致（多了我们自己写的 examples/handshake.rs）；`agent-core` 是进程内 agent runtime + 安卓工具，`terminal-core` 受 remote-core 拖累且只有「CLI 通道」落地时才用得上，`tool-core`/`android-core`/`os-core`/`remote-core`/`document-core` 与本机桌面端无关，均不拉。
- 检查：`cargo test --manifest-path crates\Cargo.toml --lib` 33 + 9 passed，`cargo check --manifest-path src-tauri\Cargo.toml` Finished，`npx tsc --noEmit` 无输出，`npm test` 8 passed。- Debug「安装清单」原来只筛 `status === "missing"`，而没对话通道的引擎一律是 `unsupported`，于是它在本机打印「本机目录里的智能体都装好了」——恰恰是 Kimi CLI、ZCode 根本没装的这台机器。改成筛 `status !== "ready"`，并按本机实况分两种说法：已经有路径的（Grok CLI、WorkBuddy、Qoder）写「已在本机（路径），本应用只接了 CLI/应用」，不然会催人再装一遍已装好的东西；真没有的才给安装方式。顺带去掉重复的 URL（`installHint` 本来就是「去 {url} 安装」，后面再跟一遍 url 是同一句话说两遍）。
- 真窗口验证：点「安装清单」，日志区给出五行——Grok CLI / WorkBuddy / Qoder 已在本机 + 路径，Kimi CLI「手动安装 · 去 https://kimi.moonshot.cn 安装」，ZCode「手动安装 · 去 https://z.ai 安装」。截图 tmp/probe/shots/debug-install-plan.png（六个自检入口 2×3 排布、菜单栏 Debug 仍是纯图标）。npm 那一条分支此刻无从复现——本机五条 npm 引擎都装好了，它由设置页 opencode 那次实测覆盖。
- 这一条本身 `npx tsc --noEmit` 无输出；上一批改动提交为 00a7408、nightly-2026-12-03 指向它，`cargo test` 33 + 9 与 `cargo check` 均通过。
## OpenCode 通了，思考过程也真的出现（2026-12-03 清晨）

- 先前只把 claude 当成唯一能真跑一轮的引擎，是因为 dsh 账户余额不足、其余没验。这轮补上第六个：`opencode acp` 的握手直接过（`已连接 OpenCode（协议版本 1）· load=true resume=true`），`session/new` 给了 11 档模型（`opencode/big-pickle` 等 OpenCode 自家模型，加 `antigravity-gemini/` 两家），自带 `mode`（build / plan），没有 `thought_level`。
- 在真窗口里选 opencode 发「只回五个字：opencode 通了。」，回「opencode 通了。」。中途踩了一次自己的坑：探针按 `OpenCode` 匹配选项，而目录里的名字是小写 `opencode`，于是选项没点中，消息照样发给了 Claude——`pickOption` 现在改成忽略大小写。
- 「思考过程」折叠块第一次拿到真数据：Claude 收到「先在心里把 37 乘 89 算一遍，再只回一个数字」，正文里先出现可展开的「思考过程」，内容是它自己的推理（`37 × 89 = 3293. Let me verify: 37 × 90 = 3330, minus 37 = 3293. Yes.`），下面才是 `3293`。截图 tmp/probe/shots/thought-block.png。这条以前只验证过「思考消息不会被画成正文」，现在连折叠块本身也看到了。
- 顺带确认控件是按引擎自己报的选项长出来的，不是写死的：同一条会话里 claude 显示「Default（模式）+ Opus（模型）」、opencode 显示「Session Mode + OpenCode/Big Pickle」，而 dsh 才有思考强度。claude-code-acp 的 `session/new` 只回 `model`（5 档：default / opus / opus[1m] / haiku / balanced[1m]）和 `mode`（5 档），本来就没有思考强度——所以「claude 上没有强度选择器」是对的，不是缺陷；强度切换的实测证据在 dsh（`reasoning_effort` off/low/high/max）。这条要写进交付说明，免得早上被当成漏做。
- 顺带值得记一笔：claude 的模型列表里仍有 `balanced[1m]`，也就是上一轮实测 `[claude-code:unrecognized_model]` 的那个别名。现在 `apply_declared_model` 会跳过它挑一个网关真认的别名，会话起来就是 `opus`，所以列表里留着它不再致命；但这是 Rust 侧兜住的，不是模型列表干净了。
## 收孤儿：启动超时之后引擎进程必须真的死掉（2026-12-03 清晨）

- 先证伪再修：新增 `startup_timeout_reaps_the_engine_process`（mock 引擎在 `initialize` 前挂住，`MOCK_ACP_HANG=1` 把自己的 pid 写进 `MOCK_ACP_PID_FILE`，`startup_timeout_secs = 2`）。第一版只 `shared.shutdown.cancel()`，断言直接炸：`超时之后引擎进程 42844 还活着:重试几次就会攒下一串孤儿`。
- 根因在 SDK 里查清：`ClientBuilder::connect_with` 返回的是**一个** task-local future（`jsonrpc.rs` 全程没有 `tokio::spawn` / `JoinHandle` / `abort`），handler、runner、传输驱动和 `AcpAgent::spawn_connection()` 建好的 `ChildGuard` 全被它一家轮询；`ChildGuard` 只在 `Drop` 时杀进程。所以超时的时候任务还停在 `connect_with` 里，`shutdown.cancelled()` 那一行根本轮不到执行 —— 取消信号发给了个还在原地等的人。
- 修法：超时分支补上 `task.abort()` 再 `let _ = task.await;`。只 abort 不 await 不够——`#[tokio::test]` 默认单线程运行时，abort 只是登记，任务要等下一次调度才被 drop，断言先跑就是「进程还活着」的假阳性，于是测试辅助函数也从阻塞 `thread::sleep` 换成 `tokio::time::sleep`（注释写明为什么）。
- `EngineProfile` 新增 `startup_timeout_secs: Option<u64>`：留空按启动方式给默认（本地 CLI 30s、`npx` 180s），慢网络可放宽；`serde(default)` 保证老 `engines.json` 照读。
- 结果：`cargo test --manifest-path crates\Cargo.toml` → acp-core 33 + 集成 6 + agent-catalog 9 全绿，无警告；`cargo check --manifest-path src-tauri\Cargo.toml` 通过。
- 顺手把没用上的 `resume_only_profile()` 变成一条真测试 `resume_only_engine_restores_through_session_resume`：`MOCK_ACP_LOAD=0` 复现 DSH「只报 `session/resume`、不报 `loadSession`」的形状，验证 a) 活着的会话恢复只读缓存、不再打扰引擎（DSH 会回 `session is already active`）；b) 换会话键恢复时真的发 `session/resume` 且回带的 `configOptions` 一个不丢。
- 未解决的 Windows 缺口（记着，不是忘了）：`ChildGuard` 在 Windows 上只 `kill()` 直接子进程，而 npm 装的 CLI 是 `*.cmd → cmd.exe → node` 三层，杀掉 `cmd.exe` 会留下 `node.exe`。彻底收干净要么拿子进程 pid 做 `taskkill /T /F`，要么给应用进程挂 JobObject（`KILL_ON_JOB_CLOSE`，顺带解决「应用崩了引擎还挂着」）。两条都要动 SDK 拿不到的 pid 或引入 Win32 调用，不在今晚硬塞。
- CDP 调试端口（`--remote-debugging-port=9222`）继续只放在 `tmp/probe/tauri.cdp.json`，不写进 `src-tauri/tauri.conf.json`：打包产物不该开着一个本地调试口。

## 动作，不是文案：模型弹层的「思考强度」入口跟着引擎走（2026-12-03 清晨）

- `pickers.tsx::modelProviders` 原来给每个模型写死 `supportsReasoning: true`。Rain UI 的守卫是三条件（`supportsReasoning && onReasoningLevelChange && reasoningOptions.length > 1`），所以 claude / opencode 眼下并没有真多出一个按不动的按钮——但这属于「靠别人兜住」的写法，哪天 picker 少一个条件就会露出「固定思考模式」这种假状态。
- 改成 `supportsReasoning = effortOptions.length > 0`，与同一段里的 `onReasoningLevelChange={effort ? … : undefined}` 同源。对 dsh 是无差别的（有 effort 就为 true），对 claude / opencode 则如实为 false。
- 真窗口验证（`tmp/probe/check-reasoning-trigger.js`）：Claude 会话里打开模型弹层，`[aria-label^="选择思考强度"]` 命中 0 个，弹层里的模型是 Default (recommended) / Opus / Opus (1M context) / Haiku / balanced[1m]，Esc 可关。
- 改完再跑一遍端到端回归（`tmp/probe/verify-claude-regression.js`）：发出「第一行写 ok，第二行写 4 加 5 的结果。不要别的话。」→ 回 `ok` / `9`，控件只剩「模式」和「选择模型，当前 Opus」，`发送` 恢复可用（引擎回到 idle）。截图 tmp/probe/shots/claude-regression.png。
- `npx tsc --noEmit` 通过、`npm test` 8 passed。

## 早上待办（按值排序）

1. 修 Windows 收孤儿：`taskkill /T /F /PID` 或 JobObject（上节两条路）。
2. `usage.rs` 目前只认 Claude 的 transcript，其他引擎的用量要补（否则成本面板只对一家诚实）。
3. 应用探测根目录只有 `%LOCALAPPDATA%\Programs` + `Program Files`，macOS / Linux 的根还是空的——不在本机验证过的路径不硬写。
4. `src-tauri/tauri.conf.json` 是否要留 CDP 端口（现在的决定是不留）。

## 补记：收孤儿卡在哪（SDK 不把 pid 露出来）

查过 vendored 的 `agent-client-protocol` 5.6.1：`struct ChildGuard(Child)` 是私有的，`AcpAgent` 上没有 `pid()` / `kill()`，`spawn_connection()` 之外根本拿不到那个 `Child`。所以 `taskkill /T /F` 这条路的第一步不是写命令，而是先拿到 pid。三条可行路径按代价排：

1. **自己实现 stdio transport 传给 `ClientBuilder::connect_with`**（crate 的 transport 是泛型的）。进程由我们自己 `Command::spawn`，pid 当场就有：Windows 走 `taskkill /T /F /PID`，Unix 继续 `setpgid` + 杀进程组。代价是得自己接一遍 stderr 捕获和 debug 回调，等于绕开 `AcpAgent` 的便利层。
2. **给应用进程挂 JobObject**（`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`）。它不解决「应用还活着、单次握手超时」的孤儿，但能保证应用退出或崩溃时不留引擎，和第 1 条互补。
3. **fork 一份 SDK 打个最小补丁**把 `ChildGuard.0.id()` 露出来（或提 PR）。改动最小，维护成本最高。

今晚不动它的理由：正在跑通的五家引擎全走这条 spawn 路径，凌晨动它风险大于收益；测试已经能覆盖行为，缺口是已知且可复现的，早上第一件就做它。

## 交班对照：九条要求逐条对账（2026-12-03 清晨）

按昨晚的九条要求从头核一遍。每条只写能复现的证据，做不到的说清卡在哪。

1. **TS 迁 Rust、新建 `crates/`、加载方式对齐 core-libs** — 完成。`crates/` 是私有 workspace（`resolver = "2"`，成员 `acp-core` / `agent-catalog`，`publish = false`），`src-tauri/Cargo.toml` 用相对路径依赖消费；crate 内不 `use tauri`、不持有宿主状态、错误一律 `Result<_, String>` 加中文文案。证据：`crates/Cargo.toml`、`crates/acp-core`（9 个源文件 + 集成测试 + `mock-acp-agent` + `examples/handshake.rs`）、`crates/agent-catalog`（catalog / options / presence）；`cargo test --manifest-path crates\Cargo.toml` → **33 + 6 + 9 passed**。
2. **dsh 集成的错误做法** — 已改。走 `dsh --profile acp` 的 stdio；空环境变量意味着「继承引擎自己的配置」而不是「清空」，只有 `DSH_HOME=""` 这一条是安全的；`initialize` 之后按 `category` 分类选项（`model` 是 JSON 数组字符串、`reasoning_effort` 是 off/low/high/max），不拿 id 猜。真机证据（Debug「握手自检」）：`DeepSeek Harness：通过 … initialize 通过：协议 v1 / session/new 建好：9d057dca-… / 可恢复：load=false resume=true / configOptions：2 项`。dsh 唯一没发出去的一轮是账户侧 `Insufficient Balance`，会话本身活着、恢复没问题。
3. **core-libs `acp` 分支读懂并取舍** — 已收口（见前两节）：`acp-core` 整体拉入并落地；`agent-client-protocol` 与 `-derive` 不抄，改用镜像上的 5.6.1；`agent-core`（343 文件，强依赖 android/document/os/remote-core）、`tool-core`、`terminal-core`（受 remote-core 拖累，等 CLI 通道真做时再剥）、`android-core` / `os-core` / `remote-core` / `document-core` 明确不拉，理由逐条记在上面。
4. **Debug 改纯图标，本轮功能都留调试入口** — 完成。`button[aria-label="Debug"]` 的 `textContent` 为空串、32×32 的图标按钮；浮窗里 2×3 六个入口今天逐个真跑：探测智能体（`目录 10 项 · 可对话 5 项`，逐条给 CLI / 应用路径，另 5 条给「未就绪」原因）、握手自检（claude / codex / dsh 逐家 `initialize 通过：协议 v1`，各自 `session/new` 建好，报出 `load` / `resume` 与 `configOptions`）、会话控件、档位记忆（`Claude Code：model = opus`、`DeepSeek Harness：reasoning_effort = max · model = ["deepseek-account","deepseek-v4-pro"]`）、安装清单（五行，已在本地的不催重装）、清除档位（这一项没有重复点：它会真的清掉 localStorage 里的档位）。
   - 「启动超时」没做界面入口，是因为界面上做不出证据：SDK 不把子进程 pid 露给外面，界面只能复述错误文案。真正该守的「超时之后进程死了没」由集成测试 `startup_timeout_reaps_the_engine_process` 守——读 mock 自己写下的 pid，异步轮询到进程消失。
5. **视觉一律用或仿 libraries.dev** — 四个包都真在用：`BorderBeam`（输入框位置用 `pulse-outside`，流式中 `md` + `active`）、`ThinkingOrb`（贴 `session.phaseLabel`，自身 label 装饰用故 `aria-hidden`）、`BotAvatar`、`DistortionWave`；版本 `border-beam` 1.4.1 / `thinking-orbs` 0.3.2 / `bot-avatars` 0.2.2 / `distortion-waves` 0.1.0。减少动态效果由包内自己处理（`useReducedMotion()`、`matchMedia`、`@media`），应用侧不叠第二层；旋转类 `md` / `sm` / `line` 不处理 reduced motion，所以没放在常驻位置。
6. **AGENTS.md 的技能与 UI 规则** — 每步先读 PLAN.md 再动代码，改完把实际结果写回这里；界面改动全部用 CDP 在真窗口核对，截图 `claude-regression.png`、`thought-block.png`、`agents-settings-*.png`、`debug-install-plan.png`；颜色与间距走语义 token 和 Rain UI 控件，没有新增硬编码色值。
7. **今晚最低可交付：选 agent / 发消息 / 收消息 / 切模型 / 切思考强度** — 达成，两条引擎端到端：claude（含「思考过程」折叠块，回归后重验一次回了 `ok` / `9`）、opencode（回「opencode 通了。」，免费模型绕开 dsh 余额）。模型切换与档位记忆：`localStorage["firstlight.engine-prefs"]` 跨重启保留 `{"claude":{"model":"opus"},"dsh":{"reasoning_effort":"max","model":…}}`，切模型不再把已选强度打回默认。思考强度只有 dsh 有（`reasoning_effort`）；claude 与 opencode 的 `session/new` 本来就不报 `thought_level`，那两家没有强度选择器是对的——不是漏做，`supportsReasoning` 已改成按引擎上报值派生（`effortOptions.length > 0`）。
8. **设置 → 智能体：自动探测、对话/CLI 选择、一键安装** — 完成。打开即扫本机：10 个引擎、5 个可对话，逐行给 CLI 路径与应用路径；每行「对话 / CLI」选择框存在本机并即时反馈到对话页（选 CLI 的引擎不再出现在智能体选择器）。一键安装实测过：点 opencode 行「一键安装」→「安装中」→ 18 秒后该行翻成 `opencode / SST / CLI · C:\nvm4w\nodejs\opencode.cmd`（本机因此多了全局包 `opencode-ai`，不想要就 `npm uninstall -g opencode-ai`）。二级三级仍是「如何安装」给官网：像那么回事的 npm 名逐个 `npm view` 过，都是空壳或他人包（`kimi-cli` 0.0.2、`zcode` 0.0.1、`grok-cli` 挂在无关作者名下、`@workbuddy/cli` 非官方），写进一键安装等于让用户装错东西。
9. **不改已有内容 + 打好 tag + 如实记录** — `git status` 干净；tag 有 `baseline-2026-12-03`（动手前的基线）、`nightly-2026-12-03`、`nightly-2026-12-03b`、`handoff-2026-12-03-morning`。九条里只有「Windows 收孤儿」是已知未完成：npm 装的 CLI 是 `*.cmd → cmd.exe → node.exe` 两层，`ChildGuard` 在 Windows 只 kill 直接子进程，要走 `taskkill /T /F` 得先拿到 pid，而 SDK 不露——三条路（自建 stdio transport / JobObject / fork SDK）已写进上面「补记」，早上第一件做它。另外两条待办（`usage.rs` 只认 Claude transcript、应用探测根目录只覆盖 Windows）记在「早上待办」。

**这一轮（对账前后）实际跑过的检查**：`cargo test --manifest-path crates\Cargo.toml` → 33 + 6 + 9 passed；`cargo check --manifest-path src-tauri\Cargo.toml` → Finished；`npx tsc --noEmit` → 退出码 0；`npm test` → 8 pass。真窗口（`npm run dev:desktop -- --config tmp/probe/tauri.cdp.json`，CDP 9222）：Debug 按钮空文本 32×32、六个入口里五个真跑并留下回显、设置 → 智能体 10 行全给路径与动作。
- 新增 docs/plugin-system-requirements-20261203.md，rg 核实固定挂载位、分工、接口、首批插件与验收章节。
- Agent / Bot 总需求链接完整插件设计，保留原有 MCP 接入范围，rg 核实通过。
- 对话页需求链接右侧插件挂载规则。PowerShell 校验双向文档链接 4/4、复用源码位置 8/8。当前交付为需求文档。
- 新增 `storage.rs`，集中定义 `.fl/dev` 和 `.fl/release`；`rustfmt` 与 `rg` 通过。
- 更新 Tauri 启动、WebView、ACP 工作区和 npm 缓存路径；`rg` 核对调用点通过。
- `tauri.conf.json` 关闭主窗口自动创建；PowerShell 解析配置并确认 `create=false`。
- 新增 `docs/local-storage.md`，核对本地文件与 Orca 参考入口，4/4 存在。
- `Cargo.toml` 增加 `custom-protocol` 转发；Tauri 单元测试 6/6 通过，`cargo check --features custom-protocol --locked` 通过。
- 插件需求引用各通道的 `plugins/` 与 `artifacts/`，PowerShell 核对文档链接通过。
- 存储隔离回归：Tauri 6/6、Rust workspace 48/48、前端 8/8；工作区运行中的 WebView2 已使用 `%USERPROFILE%\.fl\dev\webview`。打包协议模式编译检查通过；命令执行策略拦截了独立启动测试，双开未做真机验收。
- `AGENTS.md` 记录 CUA 后台定位窗口、截图、批量操作和验收。Cua Driver 0.73.0 已列出本机 FirstLight 窗口并读取最小化窗口的无障碍状态，PowerShell 示例语法和 `git diff --check` 通过。此轮执行了只读验收。
- 对话区与设置页调整。固定默认工作区、项目移出与对话删除分开，现有对话用中文模式与模型二级菜单，新建对话显示品牌图标，设置恢复外观与智能体导航。npm run build、cargo check --locked、git diff --check 通过。WebView2 检查默认工作区、弹窗、设置导航及已有会话控件共 14 项，已有会话通过临时快照验证，未发送模型请求。
- 修正运行状态和档位接入。侧栏左侧使用 Thinking Orb，正文用 20px Orb，取消后清空停止文案。提交区分连接、准备、发送和响应，首段进度 90 秒未到时退出等待。对照 Orca，Claude 用 SDK applyFlagSettings，Codex 用 App Server 的 turn/start effort。内置档案迁到基于这两条原生能力的后继 ACP 包，隔离探针验证两家会话内切到 low 并回读成功。FirstLight 真机读到两家真实档位，Claude 用 low 发一条短消息，经过等待、思考并成功回复 OK。WebView2 验证侧栏 Orb、正文 20px、取消文案三个状态。npm test 8/8，Rust workspace 48/48，前端构建、Tauri cargo check 和 git diff --check 通过。未实跑 90 秒故障路径。
- 模型按钮、模型子菜单与新建对话的模型列表复用智能体品牌图标。npm run build、git diff --check 通过，WebView2 确认 Claude 模型按钮与侧栏使用同一图标。
- 上移模型和思考强度菜单，给项目的「移出侧栏」补文件夹移出图标。npm run build 和 git diff --check 通过。真实 WebView2 用临时会话确认两个二级菜单完整位于输入框上方，项目右键菜单两项图标齐全、文字左边缘对齐。
- 对话行固定预留 20px 运行状态位。npm run build 和 git diff --check 通过，WebView2 验证空闲、运行和停止时标题与智能体信息坐标一致。
- 上下文用量由 ACP 结构化字段传入输入框左侧圆环，保留错误提示通道。模型菜单贴近按钮，两个子菜单共享展开状态并去掉切换动画。npm run build、cargo check --locked、git diff --check 通过。WebView2 在临时会话验收约 5px 菜单间距、连续 8 次悬停切换仅有一个展开菜单、圆环正确读取 25167/1000000。
- 对话行距和内容宽度：用户消息与回复、连续两条用户消息都按 22px 分行；同一轮里的执行过程和正文保持 8px。内容列和输入框收进同一条居中的宽度框，左右边缘可以拖动，输入框跟着变宽。`npx tsc --noEmit` 退出码 0。

## Android Toolkit 对话区迁移（2026-12-03）

- 顶栏按参考图放置左侧导航折叠、当前对话标题以及 8 个后续工具占位；沿用原有复制标题、复制全文和删除菜单。
- 在本机既有代码上合并富文本、GFM 表格、语法高亮、复制、已有消息时间和回到最新。保留本地未提交的执行日志、工具耗时、运行状态、内容列与输入框联动拖拽；未改 Composer。
- 附件和差异预览、编辑后从历史位置继续、原生分叉依赖不同会话接口，未迁移。
- Windows：npm test 8/8、npm run build、Tauri Rust 单测 14/14、git diff --check 通过。云端 Chromium 样例验过折叠、标题、草稿、流式滚动、富文本、复制和危险链接过滤。本机开发窗口的 WebView2 无障碍树看到了折叠按钮；窗口最小化，未切前台，未执行本机点击或截图。
- `ConversationPage.tsx` 参照 AndroidToolkit 实现正文列拖拽，指针移动每帧只更新一次且松手提交宽度。npm run build 通过，Edge 验证快速反向拖动 8 次，拖动线均在正文之外。
- `conversation.css` 调整悬停边线、最右侧滚动条和响应式宽度。Edge 验证宽屏贴到左右各 100px，最小 640px，窗口缩窄自动收缩，再拉宽恢复已选宽度。CUA 识别到本机窗口处于最小化，视觉核对使用 Edge 临时会话。
`ConversationThread.tsx` 对照 AndroidToolkit 统一历史和实时工具行、思考图标、内容展开以及空详情状态。`npx tsc --noEmit` 通过。
`execution-layout.css` 对齐 AndroidToolkit 的图标槽、次要文字、细线、等宽输出及响应式省略。`npm run build` 通过。
`rain.css` 集中定义工具参数和输出的低对比表面 token。`git diff --check` 通过。
`execution-layout.css` 使用工具表面 token 贴近参考图的低对比背景。`npm run build` 通过。
- 执行过程验收：CUA 在 FirstLight 开发窗口后台展开真实历史记录，看到 1 步、思考 89 字 / 25ms、Bash 1.8s / 3 行、参数和终端输出。Edge 在 860px 用模拟数据验证历史默认收起、实时 Spinner、失败状态、工具图标、长命令不溢出、参数和键盘焦点，10 项通过。npm test 8/8，生产构建和 git diff --check 通过。验收未发起新的模型请求。
- 参数和输出共用的工具表面 token 加深一档。rain.css 的 git diff --check 通过。
- 执行工具标题继承次要文字色和常规字重，保留 hover 与失败颜色。execution-layout.css 修改后 npm run build 通过。
- CUA 在 FirstLight 开发窗口截图核对 Bash 标题字重、文字色和加深后的实际输出块。参数与输出共用表面 token。
- 将工具参数和输出块调亮，rain.css 的工具表面直接复用输入框的基础底色。npm run build 通过。
- CUA 在 FirstLight 开发窗口截图核对参数和输出均已提亮，两个块可与对话背景区分。git diff --check 通过。
- ResponseStream.tsx 按 Layro 附件的 typewriter 思路接收累积文本，支持完整字素、突发追赶和系统减少动态效果。npx tsc --noEmit 通过。
- ConversationThread.tsx 使用 Rain UI UICard 包裹思考详情，实时思考和助手回复接入 ResponseStream，历史继续用 Markdown。npx tsc --noEmit 通过。
- execution-layout.css 中思考卡片复用参数和输出的表面、圆角和滚动样式，并补键盘焦点。npm run build 通过。
- 思考卡片和逐字显示验收：Layro 页面与注册表经浏览工具不可访问，参考用户粘贴的组件和 ibelick 上游。Edge 模拟 ACP 分批文本，验证中文、组合 emoji、追加不断流、结束后完整 Markdown、减少动态效果、历史不重播，并截图核对思考卡片。CUA 发现开发窗口最小化，桌面未做视觉验收。Impeccable 检测为 []，npm test 8/8，npm run build 和 git diff --check 通过。
- PermissionPrompt.tsx 用 Rain UI 组合确认、范围和可重试状态，点击即提交。TS 检查通过。
- Composer.tsx 加入授权内容区域，授权期间从消息输入切换到确认内容。TS 检查通过。
- ConversationThread.tsx 删除消息流中的授权卡。TS 提示 ConversationPage.tsx 仍传入 onAnswer，下一步接入输入区。
- ConversationPage.tsx 将待授权问题接入输入区，保留草稿，授权失败由当前授权面板显示。TS 检查通过。
- 从 Layro 注册表取回 KokonutUI Ai Tool Approval 1.0.0，PermissionPrompt.tsx 移植 ApprovalCard 和 ToolInput 并保留 MIT 版权，使用 Rain UI 控件。conversation.css 调整长命令换行、滚动和焦点。ConversationThread.tsx 区分中断工具，ConversationPage.tsx 隐藏旧授权日志。生产构建通过。
- Composer.tsx 待授权时整个输入框只显示权限面板，授权结束恢复底部控件和草稿。生产构建通过。
- transport.rs 按权限选项类型判定授权结果，拒绝不会标成允许。lib.rs 取消待答请求、保持停止状态，并在 5 秒内未收到引擎确认时报告超时；授权只选一次性选项，停止时给未完成工具标记中断。cargo check --manifest-path src-tauri/Cargo.toml --locked 通过。
- ACP integration.rs 验证待授权时发停止并取消请求，不会授权工具；ACP 集成测试 6/6。Edge 模拟验证整个输入框仅两枚授权按钮、长命令完整展示、旧授权日志隐藏、出错可重试、拒绝后输入与工具栏恢复。已验收截图。npm test 8/8，生产构建、TS、Impeccable 检测与 git diff --check 通过。桌面没有待授权请求，未发送真实 Claude 命令。
- DebugPanel.tsx 增加工具授权勾选，DesktopChrome.tsx 转交调试配置，App.tsx 管理模拟开关，ConversationPage.tsx 用真实输入框预览模拟授权并缩小、右移上下文圆环。npm run build 通过。
- CUA 在开发窗口后台点击 Debug、勾选工具授权并截图，确认显示需要授权；点击拒绝后恢复消息输入。Edge 模拟会话验证圆环按钮 24px、图标 20px、位于模型按钮左边 6px，25% 用量仍正确。git diff --check 通过。
- execution-layout.css 使用 Rain UI 的深浅主题危险文字色。PermissionPrompt.tsx 拒绝使用 danger 变体，报错使用同一红色文字 token。TS 检查通过。
- 上下文用量核对：标准 ACP usage_update 提供 used/size。Orca Claude 走原生 SDK getContextUsage({ detail: summary }) 并读取 categories，Codex 走 App Server thread/tokenUsage/updated，categories 为空。Rain UI 的 context-usage-ring.tsx 改为只列有数据的分类，缺分类时用总量绘制进度条。Rain UI 与 FirstLight 构建通过。
- rain.css、execution-layout.css、PermissionPrompt.tsx、conversation.css 共用调亮的危险文字色，拒绝走 Rain UI danger。Edge 生产预览确认 32.8K / 1M、3% 进度及无空行，失败行和拒绝按钮的深色文字对比约 6.8:1 与 5.8:1。CUA 检测桌面窗口最小化，未切前台。
- pickers.tsx 将模型选项按引擎提供的 provider 分组标题和分隔线渲染；同名异 provider 选项保留。下一步构建并验收 DeepSeek 模型菜单。
- DeepSeek provider 分组改动：npm run build 通过（TypeScript + Vite）；下一步做桌面菜单验收并检查差异。
- DeepSeek 分组改动验收：agent-catalog 的 dsh_session_options_split_into_model_and_effort 1/1 通过，npm test 8/8，git diff --check 通过。桌面窗口在第二次 CUA 快照时已最小化；未恢复前台，未完成真实菜单截图检查。
- pickers.tsx 还将模型行图标改为按 provider 分组名称匹配 Rain UI ProviderLogo（GLM、Qwen、Kimi、DeepSeek 等），未知分组显示其 provider 标记；无分组时仍显示智能体图标。待重跑构建与检查。
- provider 分组与图标的最终构建：npm run build（TypeScript + Vite）通过，npm test 8/8，git diff --check 通过。CUA 桌面窗口已最小化，未切前台；真实窗口菜单视觉验收待应用恢复后补做。
- enginePrefs.ts 新增按智能体清除单项模型/思考/模式偏好，用于恢复引擎默认值，不向 ACP 写入界面占位值。
- pickers.tsx provider 识别改为联合检查分组、模型名和模型值，分类与图标使用 Rain UI 规范品牌（解决泛化分组只显示 A 字母的问题）。
- conversation.css 将模型菜单当前项的 radio 点改为 Rain UI success 绿，只改变选中指示，不染品牌图标或模型文字。
- SettingsDialog.tsx 按用户提供的宽面板参考，将设置弹窗扩大到最高 1040×780、改宽侧栏与自适应窄窗导航，并说明智能体默认配置作用于新会话。
- AgentSettings.tsx 接入只读 ACP 选项探测状态，并为每个智能体准备展开配置、模型刷新和默认值持久化处理。待完善展开行 UI。
- AgentSettings.tsx 将已安装智能体改为逐项展开配置，加入默认模型/思考强度/交互模式、per-agent 刷新、空/加载/错误状态和运行入口信息。
- AgentSettings.tsx 配置展开面板已接通每行展开箭头、默认选项和路径信息；刚修正 EngineRow 内模式选项与 ACP 选项的命名冲突。
- AgentSettings.tsx 移除未使用 import，并用 Select 的 aria-label 提供完整字段名称，避免绑定不存在的原生 id。
- pickers.tsx 清理 provider 推断过程，使用模型名称/ID作为通用分组的回退来源，并让模型下拉和设置默认模型选择器共用同一套分组及品牌标。
- design.md 明确设置卡最大尺寸、逐智能体展开、provider 模型分类/品牌标、默认值来源和仅展示可生效配置的边界。
- SettingsDialog.tsx 按新截图把弹窗宽度上限由 1040px 提至 1760px（视口两侧至少留 40px），高度上限 900px；原 1040px 对当前桌面窗口占比过小。
- SettingsDialog.tsx 修正宽度 calc 的 CSS 空格，并覆盖 Rain UI Dialog 的 sm:max-w-lg 默认限制；宽度实际按视口 - 80px 和 1760px 上限计算。
- tests/enginePrefs.test.mts 增加恢复智能体默认值测试，确保只清除指定项并在无其它偏好时移除该智能体记录。
- 智能体设置与 provider 选择器最终验收：npm run build 成功，npm test 9/9，agent-catalog DeepSeek 分组解析测试 1/1，git diff --check 通过，Impeccable detect 为 []。CUA 在实际 FirstLight WebView2 窗口验证 Dialog 从默认最大宽度回退问题修复后覆盖约 93% 窗口，并展开 DeepSeek Harness 成功读取默认模型与思考强度；未启动消息请求或修改偏好。
- options.rs 保留 ACP 模型分组的 provider id，补充两个 DeepSeek provider 的解析断言；cargo test --manifest-path crates/agent-catalog/Cargo.toml --locked dsh_session_options_split_into_model_and_effort 通过 1/1（中途修正测试夹具括号后通过）。
- AgentSettings.tsx 将可配置智能体的整行标题、路径与空白区做成键盘可操作的展开目标，右侧通道/安装控件保持独立交互；待运行构建和桌面验收。
- SettingsDialog.tsx 将最大尺寸调为 1440×840 CSS px，仍按视口缩放并保留 40px 两侧边距；待最大化桌面窗口检查实际占比。
- options.rs 将 ACP provider id 与 provider 展示名分别保留，双 DeepSeek 分组解析断言校验两者不混淆；Rust 定向测试待复跑。
- src-tauri/src/lib.rs 的选项 DTO 将 ACP provider id 原样送到前端，供菜单使用稳定分组键；待 cargo check。
- conversation/types.ts 为 ACP 模型项增加可选 provider 分组 ID，接收后端稳定键；待前端构建。
- pickers.tsx 使用 ACP groupId 区分 provider，按首次出现顺序将同组模型连续排列，设置页默认模型与对话模型菜单共用分组且不合并同品牌的不同 provider；待构建验证。
- design.md 更新设置窗尺寸、整行展开可访问行为与 ACP providerId 分组约定；与页面实现保持一致。
- SettingsDialog.tsx 在真实最大化窗口占比过高后，将上限微调为 1280×800 CSS px；响应式边距仍保留，随后用同一最大化窗口重新截图。
- SettingsDialog.tsx 经最大化窗口实测后继续收至 1120×720 CSS px 上限，留出明确边缘空间，同时保留视口自适应；待最终截图验收。
- AgentSettings.tsx 的刷新会明确显示重新读取到的模型数；ACP 暂时未返回模型时保留已有模型，避免刷新把选择器清空。接下来验证真实“刷新模型”按钮与默认选项。
- SettingsDialog.tsx 最大化实测仍接近全宽后，下调设置窗上限到 960×640 CSS px；design.md 同步尺寸与模型刷新行为。刚在桌面点“刷新模型”验证到状态“已重新读取 10 个模型”，默认值仍是引擎默认（不会擅自改成某个具体模型）。
- 本轮设置与模型分组验收：最大化桌面窗口截图确认设置窗收至约八成宽高、DSH 默认模型分组选项按 DeepSeek / DeepSeek Account / Agent2Api / Deepseek-Compony 展示；实际点击“刷新模型”后显示“已重新读取 10 个模型”，默认值仍为引擎默认。npm run build、agent-catalog 定向测试 1/1、src-tauri cargo check、git diff --check 通过；Impeccable detect 待最终复跑。CUA 后台会话结束。
- 最终专项样式检测：Impeccable detect 返回 []；git diff --check 无空白错误。
- agent.rs 增加隔离 ACP 探测进程读取模型选项，保护当前会话；源码已改，相关 Rust 检查将在命令接线后统一运行。
- lib.rs 的 engine_options 命令增加 forceRefresh 分支，模型刷新走独立 ACP 探测；Rust 命令接线完成，待统一 cargo check。
- conversation/api.ts 为 engineOptions 增加 forceRefresh 参数，供设置页请求全新进程刷新；与 Tauri 参数同名映射，待 npm 构建验证。
- settings/ProgressBar.tsx 按 Layro @ddoemonn/progress-bar（MIT）公开源码接入适配 Rain token 的不定进度状态，响应减少动态效果；源码已记来源，待构建验证。
- package.json 添加 Layro Progress Bar 所需 motion 14.14.0；npm install motion@14.14.0 成功（新增 5 个包）。
- package-lock.json 锁定 motion 14.14.0 与依赖树；npm install motion@14.14.0 成功。
- SettingsDialog.tsx 将设置导航从 172px 加宽到 220px；响应式窄屏规则保留，待桌面截图验收。
- AgentSettings.tsx 刷新使用 forceRefresh、新目录完整替换（空结果不保留旧模型），并接入 Layro indeterminate 进度和至少 450ms 可感知反馈；设置选择器移除 w-full、刷新时禁用；待构建验证。
- design.md 将刷新规则更新为隔离新进程、完整替换、零模型不保留旧项，记录 Layro Progress Bar 与 Select 内容宽度原则、220px 设置导航；待一致性检查。
- 按用户反馈取消 Layro Progress Bar 和 motion 依赖；npm uninstall motion 成功移除 5 个包，改用按钮内的 Layro Spokes 转圈组件。
- settings/ProgressBar.tsx 因用户确认不需要进度条而移除；Layro 进度条不再进入产品界面。
- settings/Spokes.tsx 接入 Layro @turbostarter/spokes MIT 原组件，跟随 currentColor 且支持减少动态效果；已记录源码与许可，待构建检查。
- AgentSettings.tsx 移除外置进度条和难看的空闲刷新箭头，刷新中仅在按钮内显示 Layro Spokes 分段旋转器；成功或失败状态保留为文字反馈。待构建。
- design.md 将刷新反馈规范修正为按钮内 Layro Spokes、空闲无旋转箭头，并保留 reduced-motion 和结果文字；已关联上游组件及 MIT 源码。

- AgentSettings.tsx 移除智能体重新检测按钮的空闲刷新箭头，按 design.md 使用纯文字空闲态；模型刷新仍只在加载时显示 Layro Spokes。`npm run build` 通过（Vite 有既存大 chunk 提示）。CUA 启动了新桌面窗口，但未打开设置页，故刷新按钮的屏幕状态仍待在设置页实测。

- CUA 背景核对旧设置窗口仍显示常驻箭头；启动当前工作区新桌面实例，确认新会话正常打开。设置页尚未打开，未把源码检查冒充为最终界面验收。

- AgentSettings.tsx 将「重新检测」和「刷新模型」从无底色的 ghost 改为 Rain UI subtle；保留空闲无箭头及刷新时按钮内 Spokes。待验证。
- Cargo.toml 添加 noyalib 的兼容 YAML 解析能力，用于读取 DSH desktop profile 的 provider 配置并生成 FirstLight ACP patch；待 Cargo 锁定及构建验证。
- 新增 dsh_models.rs：从用户 DSH desktop profile 定位 provider 模块、生成 `.fl/<channel>/run/probes` 下的 JSON ACP overlay，只同步 provider 配置，不触碰 DSH 原文件；待接入启动流程并验证。
- agent.rs 在启动时读取 DSH desktop provider 配置并把 overlay 参数写入 FirstLight 自己的引擎档案；强制刷新前重写同一 overlay，隔离 ACP probe 使用同一来源。待接入模块并编译。
- lib.rs 注册 DSH provider 同步模块，并在启动时通过 AgentBackend 初始化失败信息中止错误 profile 配置；待验证。
- Cargo.toml 切换为本机缓存的 serde_yaml 解析器，避免 noyalib 下载网关 504 阻塞；待重新锁定和检查。
- dsh_models.rs 将 provider block 解析改为已缓存的 serde_yaml，继续只解析独立 DSH 插件块；待验证 fixtures。
- Cargo.lock 离线锁定 serde_yaml 与 unsafe-libyaml 成功；首次 cargo check 报借用类型错误，dsh_models.rs 已按编译器提示改为传入字符串引用，待复跑。
- agent.rs 清理构造器拆分后的未使用 EngineProfile 导入，待 cargo check 确认无新增 warning。
- dsh_models.rs 修正新增 overlay 单测的期望值类型；首次定向 cargo test 在测试断言处失败，待重跑。

pm run build 通过；TS 类型检查与 Vite 构建完成，保留既有大 chunk 提示。
- dsh_models.rs 按 desktop profile 的 provider/model ID 过滤 ACP 模型，overlay 同步 agent-default-model；新增过滤旧 provider 与过期模型的测试。待 cargo fmt、定向测试和桌面刷新验收。
- agent.rs 对 DSH 新会话与隔离刷新回包统一应用桌面 provider 过滤。待 Rust 检查。
- lib.rs 对 DSH 运行期 options 更新也应用 provider 过滤，避免旧项通过事件重新出现。待 Rust 检查。
- AgentSettings.tsx 将重新检测和刷新模型改回 Rain UI secondary 默认填充底色，保留加载中的 Spokes。待构建及桌面验收。
- dsh_models.rs 加入过滤测试 fixtures，并规避分组 JSON 可变借用冲突；cargo fmt 完成，定向测试首跑发现测试模块漏导入 json/Value，已修。准备复跑。
- dsh_models.rs 首次过滤测试发现 default 插件缺失时 stale currentValue 未回落；已补过滤后首个有效模型兜底。待复跑。
- dsh_models.rs 扩展模型白名单：桌面 profile 自定义 provider 严格按当前模型 ID 过滤；登录态中 ACP 动态返回的 DeepSeek / DeepSeek Account 官方分组按本次回包保留。加入测试覆盖官方模型保留和 1017 旧自定义模型剔除。待测试与重启验收。
- unslop 轻量审阅方向：产品是本地智能体工作台；气质为安静、准确、偏技术；材料为石墨色桌面与柔和磨砂；丰富色彩只留给输入区边缘的微弱光效，设置按钮使用同一中性表面；签名细节是与输入区一致的细边缘和 hover 提亮。
- AgentSettings.tsx 用输入区 action token 给重新检测/刷新模型设统一深灰填充、细边框和单档 hover 提亮；不把输入框彩色边缘光扩散到工具按钮。待构建及桌面验收。
- design.md 记录设置动作按钮与输入区共享中性色 token、DeepSeek 官方账号分组动态保留规则。待规范链接与构建检查。
- dsh_models.rs 模型过滤支持 ACP 原始分组和会话缓存的扁平 ChoiceDto；官方分组按当前登录态回包保留，默认 currentValue 必须落在实际返回的候选内。待覆盖测试。
- agent.rs 恢复历史 ACP 会话时也过滤 DSH 模型目录，避免 resume 返回旧选项。待 Rust 检查。
- lib.rs 对历史会话落盘选项、模型切换回包都应用同一过滤，并在启动时清理持久化旧候选。待单测和桌面验证。
- dsh_models.rs 扩展回归测试到落盘后的扁平模型选择项，验证官方 DeepSeek Account 保留、旧 1017 移除、当前值回落到有效模型。待 fmt/test。
- lib.rs 新增 refresh_session_options 命令：通过隔离 ACP 读取已有对话最新选项，仅在返回有效模型候选时写回，并保留仍有效的当前选择；命令接线待编译。
- conversation/api.ts 暴露 refreshSessionOptions 前端调用；待接入选中会话生命周期并构建。
- ConversationPage.tsx 在每次运行中首次打开 DSH 对话时隔离刷新会话选项，更新前端快照，失败时允许切换后重试；待 Rust 与前端构建。
- `cargo fmt --manifest-path src-tauri/Cargo.toml` 与 `cargo check --manifest-path src-tauri/Cargo.toml --locked --offline` 均通过；前端构建待跑。
- `npm run build` 通过（Vite 仍提示主 JS chunk 超过 500 KB）。
- CUA 在 FirstLight PID 43880 / window 335340 打开旧 DSH 对话后，模型菜单现显示 DeepSeek、DeepSeek Account、Agent2Api、Deepseek-Compony 四组；展示实时官方模型及当前 desktop profile 中的自定义模型，`deepseek-v4.1-flash-1017` 未出现。当前对话选项自动持久化为有效模型，未发送新消息。
- `git diff --check` 通过；CUA 会话已结束。窗口之后进入最小化状态，未继续做设置弹窗视觉复核。
- 对话模型目录修复已完成。后续：观察 DSH profile 更新后，旧对话在重新打开时能否持续同步最新模型目录。
- dsh_models.rs 修复扁平官方目录仅保留每组首项的问题。rg 已确认原始分组和扁平候选均以桌面自定义 provider 集合为边界。
- lib.rs 修复失效模型导致的会话恢复失败，未连接会话可保存模型，实际发送前应用模型。cargo check 通过。
- ConversationPage.tsx 已有 DeepSeek 会话发送时使用本会话模型，不从智能体全局偏好覆盖。npm run build 通过。
- dsh_models.rs 回归用例覆盖官方 Flash 在前、Pro 在后，及旧 1017 被移除。DSH 定向测试 3 项通过。
- CUA 在开发窗口 15596 打开旧对话，确认 DeepSeek 和 DeepSeek Account 都有 Pro，模型菜单没有 1017。独立 ACP 会话选中 DeepSeek Account 的 Pro 后实际发送得到 Insufficient Balance。旧对话未用作发送测试。
- SettingsPage.tsx 替代设置弹窗，进入独立工作区，保留外观主题订阅与窄窗分类布局。rg 确认设置页入口。
- DesktopChrome.tsx 将头像菜单和视图菜单连到设置页面，rg 确认路由入口。
- App.tsx 在共享内容卡中渲染设置页，切换页面时保留对话和设置状态。rg 确认入口。
- lib.rs 设置刷新写入后端共享目录并广播快照，对话与新会话读取该目录，旧探测不覆盖显式刷新。cargo check 通过。
- ConversationPage.tsx 通过后端快照统一更新模型，移除会覆盖公共目录的本地回包合并。npm run build 通过。
- design.md 更新独立设置页及模型目录同步规范。rg 已定位约定。
- dsh_models.rs 精确移除官方路由的旧 deepseek-v4-flash，保留标准 Flash、Pro 及第三方候选。Rust 定向测试 4 项通过。
- CUA 验收 FirstLight 开发窗口 46692。通过「视图 → 设置」进入独立页面，刷新 DeepSeek 后显示 12 个模型，返回原对话的选择器也显示 12 个。两个官方分组各保留 Flash 与 Pro，旧官方别名不再出现，原会话 codeArts-ds 仍选中。未发送消息。
- SettingsPage.tsx 参考 AndroidToolkit，新增可以搜索的分组导航、独立滚动内容和真实设置入口概览。TypeScript 检查通过。
- DesktopChrome.tsx 新增左侧图标栏设置入口并标记选中态，rg 确认可访问入口。
- desktop.css 使设置齿轮和头像同在主导航底部，rg 核对布局选择器。
- AgentSettings.tsx 对齐分类标题和检测入口。npm run build 通过。
- design.md 更新设置双栏结构和侧栏直达入口，rg 核对规范。
- 设置布局验收：桌面 FirstLight 已最小化，CUA 只做了窗口枚举。无头 Chrome 对构建产物实测齿轮进入非弹窗设置，模型关键词搜索、无匹配、Escape 清空、切换分类、返回后保留分类；1440、860、640 CSS px 均无横向溢出。已检查概览截图。
- SettingsPage.tsx 移除概览并默认进入外观。rg 核对默认入口。
- sidebar.css 在相邻对话行间居中绘制 56px 短线，保留行距。rg 核对相邻选择器。
- design.md 同步设置默认页和对话分隔线，rg 核对两条约定。
- 删除概览和对话短分隔线的 npm run build、git diff --check 均通过。
- CUA 在 FirstLight 50168 截图确认默认工作区三条对话之间有两条居中短线。点击设置确认默认进入外观，查询未发现概览。
- conversation/api.ts 缓存最近的档位与在途查询，设置强制刷新替换缓存，失败允许重试。rg 核对入口。
- NewSessionDialog.tsx 打开即读共享目录，切换智能体时按 ID 接收结果，加载期间允许用默认档位开始。tsc 通过。
- ConversationPage.tsx 后台预热当前智能体档位，配置按钮匹配发送按钮的 32px 尺寸。npm run build 通过。
- ConversationPage.tsx 直接使用弹窗确认过的档位，按默认开始时不套用旧偏好。rg 已核对发送入口。
- design.md 记录配置按钮尺寸及档位预热、共享、默认档位行为。rg 已核对。
- 档位预热验收：CUA 在开发版 50168 打开弹窗，首次快照已有本机 Claude 模型和思考强度。无头 Chrome 模拟慢速 Codex，确认按钮同为 32px，请求在打开前发起并复用一次，加载期间可按默认档位开始，重开即时复用。最终构建、git diff --check 通过。
- lib.rs 修正 DeepSeek 恢复提示，说明配置缺失与上下文重建。cargo check 通过。
- ConversationThread.tsx 将会话恢复提示渲染为独立系统提示，兼容已存下的旧文案。npm run build 与 git diff --check 通过。
- CUA 打开既有 DeepSeek 测试会话，确认旧记录显示新文案并被标记为系统提示。未发新消息。
- 新增 RemoveWorkspaceItemDialog.tsx，复用 Rain UI AlertDialog，分别说明删除对话与移出项目的后果。rg 核对组件。
- ConversationPage.tsx 将侧栏和标题菜单的会话删除以及项目移出接入 Rain UI 确认框。npm run build 通过。
- CUA 在开发版打开现有 Codex 对话的 Rain UI 删除确认并取消。无头 Chrome 模拟数据核对两种弹窗、初始焦点在取消、取消不执行和确认后只执行对应动作。git diff --check 通过。
- rain.css 统一鲜红危险文字 token，定义确认按钮饱和红底，并移除失败状态文字混色。rg 已核对。
- RemoveWorkspaceItemDialog.tsx 确认删除使用 Rain UI 实心 destructive 变体。rg 已核对。
- design.md 记录危险菜单、失败状态和实心删除按钮的配色规则。rg 已核对。
- 两种主题共用实心删除按钮的红底白字。无头 Chrome 验证菜单默认与 hover、工具失败的鲜红字，实心删除红底白字及浅色失败色。最终构建和 git diff --check 均通过。
- CUA 在开发版走过删除确认并取消，未删除真实对话。颜色数值以浏览器计算样式验收。
- rain.css 调低危险文字和删除确认背景的红色饱和度，rg 核对主题色值。
- design.md 同步较柔和的危险色规则，rg 已核对。
- 危险色微调后 npm run build 和 git diff --check 通过。
- rain.css 压深深色主题的内容卡、输入区和表面反光，保留浅色配比和工具面板底色。rg 核对变量。
- Composer.tsx 把目录加号接到输入区共用按钮样式。rg 核对入口。
- pickers.tsx 智能体、模式和模型选择器使用同一输入区控件样式。rg 核对三个入口。
- conversation.css 统一目录加号和选择器的细边框、背景、hover 和键盘焦点。rg 核对状态。
- design.md 记录内容卡、输入区和加号／选择器的配色层级。rg 核对表格。
- npm run build 与 git diff --check 通过。Chrome 核对内容卡和导航背景的层级、加号与选择器同底色、hover 提亮、键盘焦点和浅色配比。CUA 截图核对桌面内容卡、输入区和选择器，已结束会话。
- rain.css 深色内容卡改为比导航更深的独立底色，外框反光从 12% 降到 5%，新增轻微控件内高光。rg 已核对。
- conversation.css 选择器和加号改用柔和内高光，键盘焦点保留独立描边。rg 核对样式。
- design.md 更新独立内容卡底色与输入区柔边规则。rg 核对约定。
- CUA 前后同窗口截图取样：深色主内容卡由 RGB(18,18,18) 降到 RGB(8,8,8)，顶部菜单 RGB(12,12,12)。截图确认输入框外框与选择器边缘弱化。npm run build、git diff --check 通过。
- rain.css 将深色主内容卡从近黑调回较浅的中性深灰。rg 确认仅修改深色卡片底色。
- design.md 更正内容卡和导航的明度关系。rg 核对。
- 构建与 git diff --check 通过。CUA 重新截图取样，核实主内容卡为 #1B1B1B，顶部菜单 #0C0C0C。
- SettingsPage.tsx 外观卡片使用 Rain UI outline，与智能体分组共用内容区底色。rg 已核对。
- DesktopChrome.tsx 移除左下角本机用户按钮及弹层，保留设置齿轮。rg 已核对。
- design.md 同步设置入口和卡片底色。rg 已核对。
- 外观卡片及导航调整构建通过，清理 DesktopChrome.tsx 空行后 git diff --check 通过。
- CUA 确认左下仅有设置齿轮，仍可进入两个设置分类。真实桌面截图取样确认外观卡片和智能体分组底色一致。
- AgentSettings.tsx 用 Rain UI Switch 切换对话启用状态，收起行仅保留名称和图标，运行路径留在展开详情。rg 已核对。
- settings.css 定义设置页选择器共用底色、悬停和键盘焦点。rg 核对样式。
- SettingsPage.tsx 颜色主题接入与智能体默认档位同尺寸同底色的 Select。rg 核对。
- Rain UI 新增官方 Qoder、ZCode、OpenCode 的 PNG 和内联标记。PIL 成功验证三个 PNG 的格式、尺寸与可读性。
- Rain UI ProviderLogo.tsx 增加三个品牌名称，rg 核对导出名称。
- Rain UI assets/providers/README.md 记录新图标官方来源。rg 核对三项。
- pickers.tsx 将智能体目录全部十项接入 Rain UI ProviderLogo。rg 核对映射。
- agentMode.ts 保留已有偏好值，移除旧下拉选项，并过滤未接入对话的智能体。rg 已核对。
- ConversationPage.tsx 选中智能体停用后自动换到可用项，清除失效的新会话配置。rg 已核对。
- DebugPanel.tsx 将旧的设为 CLI 文案同步为未启用。rg 已核对。
- design.md 同步智能体启用开关和设置 Select 的统一样式。rg 已核对。
- AgentSettings.tsx 将开关统一放在每行最右侧。rg 核对。
- Rain UI 初次打包受到 Windows 临时文件访问限制，改用项目隔离临时目录后 npm run build 成功，CSS 与 d.ts 已生成。
- Rain UI 将 ZCode 网页 favicon 换成官方桌面构建的 64px 黑底白 Z 图标，校验 PNG 与内联数据。
- Rain UI assets/providers/README.md 将 ZCode 来源更换为固定提交里的官方桌面图标。两仓本轮文件 git diff --check 通过。
- Rain UI 和 FirstLight 最终构建通过。Chrome 用构建产物核验十个品牌标均实际加载、ZCode 渲染资源与官方 PNG 字节一致、两个设置 Select 底色圆角高度一致、停用智能体从新对话选项移除。
- agent-catalog 识别 ZCode 桌面目录，一键安装使用 WinGet 核实包 ID 与 Kimi 官方 npm 包。rg 核对目录。
- Cargo 清单接入 core-libs/os-core；ACP transport 在新引擎进程启动时应用共享代理配置，待 Cargo 检查。
- agent_packages.rs 实现异步本机／远程版本、WinGet 和 npm 安装更新、超时与单安装任务。rg 核对入口。
- lib.rs 接入版本、安装更新与网络代理命令，安装后重探测并广播。rg 核对注册。
- storage.rs 与 network_settings.rs 将共享代理配置保存到独立发行通道的 config/network.json，读异常不阻断主窗口。rg 核对接线。
- conversation/api.ts 与 types.ts 接入版本查询与安装更新参数，移除旧手动链接字段。rg 核对。
- AgentSettings.tsx 每次打开时限并发读十个版本，显示远程差异，安装与更新按钮用 Spokes 转圈，展开箭头右对齐。rg 已核对。
- NetworkSettings.tsx 与 SettingsPage.tsx 加入独立网络代理页。DebugPanel.tsx 同步 WinGet 安装文案，rg 核对入口。
- 本机 FirstLight 开发版通过 CUA 验证 ZCode 已安装 4.0.0、远程 4.1.2、更新按钮、可安装分组及网络代理控件。AgentSettings.tsx 将本地版本加标签，放在智能体名称后并留间距。
- network_settings.rs 与 lib.rs 接入 os-core 自带代理检测，在阻塞线程执行。NetworkSettings.tsx 在保存左侧加入自动检测并列出可选代理，选择后填写地址，保存时生效。npm run build 成功，npm test 9/9。design.md 已记录。
- NetworkSettings.tsx 候选名称与地址提供可读间隔。network_settings.rs 从 Windows 监听端口归属识别 Clash，CUA 在开发版 PID 25372 验证候选「Clash Verge · Windows 系统代理 http://127.0.0.1:7890」。模拟桌面 API 的 Chromium 验证了自动检测位置、选择后填充地址及单独保存。Rust 单测 20/20。
- AgentSettings.tsx 将远程版本移到本地版本右侧，两者同列并间隔 12px。npm run build 通过，900px Chromium 模拟桌面验证名称、本地、远程、更新的顺序。design.md 已同步。
- package.json / package-lock.json 添加 Sonner 直接依赖，npm install --offline 成功。
- App.tsx / rain.css 配置应用级 Sonner 与主题颜色。NetworkSettings.tsx / AgentSettings.tsx 统一按钮和操作反馈，禁用开关接 Rain UI Tooltip。首次 npm run build 通过。design.md 记录按钮变体、状态与反馈场景。
- settings.css 统一次级按钮悬停状态。Chromium 验证禁用开关 Tooltip 悬停、键盘聚焦及 Escape，验证保存和检测的颜色、描边、圆角、高度一致，保存忙碌态和 Sonner 成功／失败反馈。npm test 9/9。
- FirstLight 开发版 CUA 确认 ZCode 启用说明、开关禁用状态及网络保存按钮；最终 npm run build 和 git diff --check 通过。保存结果由模拟桌面接口验证，未写入实际代理配置。
- 未连接时模型和交互模式先记在会话上，下一条消息再下发，避免 codex-acp「尚未连接」拒绝切换。DeepSeek 官方 ACP 没有权限档，对话和设置补上 `read-only` / `workspace-write` / `danger-full-access`，写入 `DSH_PERMISSION_MODE`，已有进程且没有会话在跑时重连后生效。`cargo test --manifest-path src-tauri/Cargo.toml --lib dsh_permission --offline` 1 通过，`npx tsc --noEmit` 通过，`npm test` 9/9，`git diff --check` 通过。未在本轮重新点桌面窗口。
- 切到完全访问或智能体完全访问时，对话、新建对话和设置默认档位先确认，取消保持原值。一轮里已完成的文件修改在执行过程中显示「已编辑 N 个文件」，回复末尾显示「N 个文件已更改」，查看只展开工具带回的逐行差异。`npx tsc --noEmit` 通过，`npm test` 13/13。开发版窗口 787870（pid 40284）上，DeepSeek 会话从「工作区可写」点「完全访问」出现「允许完全访问？」，取消后仍是「工作区可写」。同一会话 `random_note.md` 显示「已编辑 1 个文件」和「1 个文件已更改」，查看展开 +9 行。已收起查看和执行过程。设置与新建对话未再点。
- 改动卡片和执行过程里的文件可以点开，预览出现在对话右侧，复制在预览底部。文件种类沿用 Orca 的 `file-preview-kind`。读取限制在当前工作区。`npx tsc --noEmit` 通过，`npm test` 14/14，`cargo test --manifest-path src-tauri/Cargo.toml --lib file_preview --offline` 1 通过。当前开发版窗口 7997024（pid 5652）处于最小化，点击被拒绝，没有恢复前台，所以右侧预览没有在窗口里点过。新的读取命令要重启开发版才进正在跑的进程。
- 右侧路径从工作区名开始，点某一段列出同级文件和文件夹，选文件就换预览。预览打开时藏起正文两侧拖宽条，正文栏改用剩下的宽度。`npx tsc --noEmit` 通过，`npm test` 17/17，`cargo test --manifest-path src-tauri/Cargo.toml --lib file_preview --offline` 1 通过。开发版窗口 1648448（pid 49104）上，`default / random_note.md` 点开后列出 `demo.html`、`demo.md`、`random_note.md`、`render_md.py`，当前文件处于选中。树上没有「调整正文」拖宽条。菜单已收起。导航没有改。
- 右侧预览第一行是文件标签、关闭、折叠和全屏，第二行是路径、「查看更改」和带标记的「打开」。原文是单列行号；查看更改是两侧行号，新增绿色、删除红色，长段未改动收成「N 行未改动」。左缘可拖，宽度夹在 280px 与对话宽度的 72% 之间，并给正文留出 280px。文件卡圆角改为 28px，与输入框一致。顶栏收起按钮只在悬停、聚焦或侧栏已收起时出现。顶栏工具只留终端占位和对话操作。已连接的对话下一条走原来的 ACP 会话，状态是「正在发送」，不再 `session/new`；关闭、失败或 DeepSeek 换权限重连后才重新接上。elicitation 表单的单选、多选和是否弹出在输入栏上方，链接式提问和带必填但不支持字段的表单直接拒绝。`npx tsc --noEmit` 通过，`npm test` 18/18，`cargo test --manifest-path src-tauri/Cargo.toml --lib file_preview --offline` 1 通过，`cargo test --manifest-path crates/acp-core/Cargo.toml --offline --lib --tests --no-run` 编译通过。本机没有正在运行的 FirstLight 进程，窗口没有点过。`answer_inquiry` 要等下次启动桌面版才进进程。
- FilePreviewPane.tsx 将收缩和全屏控件归到预览栏最右，并补关闭提示和打开方式应用图标；npm run build 通过，Vite 仅提示 bundle 超过 500 kB。
- TurnDiffRollup.tsx 在已编辑文件卡片底部增加复制文件清单操作，带成功和失败提示；npm run build 通过，保留现有 bundle 体积警告。
- conversation.css 为预览栏增加独立的右侧布局控件组、折叠状态图标方向及关闭按钮柔和危险悬停色；预览标签圆角降为 8px。npm run build 通过，Vite 保留 bundle 体积警告。
- execution-layout.css 将对话里的 Git 变更卡片改为 12px 紧凑圆角、分层分割线和底部操作栏，文件列表及头部统计分组更接近 Codex；npm run build 通过，仍有既有 bundle 体积警告。
- design.md 细化 Codex 风格文件预览、Git 差异视图、应用图标、Tooltip、低圆角卡片和卡片底部复制操作；rg 校验新增设计约定命中。
- FilePreviewPane.tsx 移除文件标签的浏览器原生 title 气泡，并在全屏状态显示还原窗口图标；npm run build 通过，仍有既有 bundle 体积警告。
- TurnDiffRollup.tsx 将文件路径的 title 气泡换为 Rain UI Tooltip；npm run build 通过，仍有既有 bundle 体积警告。
- Rain UI AppIcon.tsx 增加与 Codex 截图一致的全屏扩展角标 expand；FirstLight npm run build 通过，保留既有 bundle 体积警告。
- FilePreviewPane.tsx 切换至新增的 Rain UI expand 图标；FirstLight 构建暂未通过，报 Rain UI dist 类型声明尚未包含 expand，待重建 rain-ui 后复验。
- TurnDiffRollup.tsx 将复制文件清单按钮移到卡片外的底部操作行；execution-layout.css 收紧回复与变更卡片的纵向间距，并移除卡片顶边距。npm run build 通过。
- Rain UI AppIcon.tsx 的 expand 声明由 node scripts/build-types.mjs 生成到 dist；Rain UI 完整 build 两次因 esbuild 删除临时文件时 Access is denied 失败，FirstLight 本身 npm run build 仍通过。
- ConversationThread.tsx 对同一条包含已编辑文件的助手回合隐藏重复的正文复制，只保留文件清单下方的复制；普通消息复制不变。npm run build 通过。
- file_preview.rs 为每个已安装的打开程序提取系统关联的真实 exe 图标并返回 PNG data URL，提取失败时允许前端回退图标。cargo check --manifest-path src-tauri/Cargo.toml 通过。
- api.ts 的 FileOpener 增加真实应用图标 data URL 字段；npm run build 通过。
- FilePreviewPane.tsx 使用每个打开程序从系统提取的实际图标展示在「打开」按钮和打开方式菜单；npm run build 通过。
- conversation.css 为提取的应用 PNG 图标设置固定尺寸并移除旧字母占位样式；npm run build 通过。
- design.md 增加对话页窄窗口规则：优先收起次要控件、对话列限制 640px、改动卡片标题不换行挤压；rg 校验规则已写入。
- pickers.tsx 给智能体、交互模式、模型选择器增加窄屏样式标记；npm run build 通过（仅有既有大包体积提示）。
- ConversationPage.tsx 为上下文圆环加窄屏隐藏标记；npm run build 通过（仅有既有大包体积提示）。
- TurnDiffRollup.tsx 为文件改动卡片标题增加单行响应式挂钩；npm run build 通过（仅有既有大包体积提示）。
- conversation.css 按对话容器宽度在 620px 隐藏上下文圆环与模式选择、420px 收紧输入栏并限制正文列到 640px；npm run build 通过（仅有既有大包体积提示）。
- execution-layout.css 在窄窗将文件改动卡片标题保持单行，查看变更按钮换到独立行，隐藏装饰图标释放宽度；npm run build 通过（仅有既有大包体积提示）。
- conversation.css 将输入栏次要控件收起阈值从 620px 调至 760px，以覆盖右侧预览开启时的窄中栏；npm run build 通过。
- execution-layout.css 将改动卡片响应式切换点设为 760px，覆盖窄中栏中的标题换行；npm run build 通过。
- conversation.css 将输入栏断点改为按 workspace-composer-stack 的实际宽度判断，并为正文列建立 reading 容器；npm run build 通过。
- execution-layout.css 改动卡片断点改为按正文列宽度触发，避免用整个窗口宽度漏判窄列；npm run build 通过。
- conversation.css 为小窗对话区域加 640px 上限并保留 24px 两侧空间，超出容器的记忆拖宽值会动态收敛；npm run build 通过。
- 窄屏 CUA：开发版窗口 pid 15648 在正文约 600px 列宽时，权限模式与上下文圆环自动收起、模型选择和发送保持分离；已编辑卡标题单行、查看变更独占一行，无重叠。窗口已还原并关闭预览，cua-driver end_session 成功；git diff --check 通过，只有既有 LF/CRLF 提示。
- FilePreviewPane.tsx 改用本地四角全屏／还原图标（避免 Rain UI dist 缺失 expand 导致空白），并将「打开」设为直接用当前首选应用打开、独立下箭头才展开菜单；npm run build 通过。
- conversation.css 将拖拽 hover 改为中点短细手柄，不再整条亮紫；差异代码改为 13px/22px、文字降低绿红饱和度；「打开」和箭头分成相邻独立按钮。npm run build 与目标文件 git diff --check 通过。
- conversation.css 将打开按钮组合收紧为 28px 高，箭头区 28px 宽，分隔线缩为居中 14px 细线；npm run build 通过。
- design.md 固化四角全屏图标、短细拖拽手柄、Git 差异正文配色与打开／下箭头独立操作规范；rg 检查命中新增规则。
- CUA 开发窗口验收：全屏／退出四角图标可见；窄短拖拽手柄及差异文字已渲染；点击独立下箭头仅展开方式菜单并显示 Cursor、Zed 等项，点空白可收起。npm run build、git diff --check 通过，只有既有 LF/CRLF 提示。
- FilePreviewPane.tsx 在打开主按钮与菜单箭头之间加入独立分隔元素，并为窄屏图标态的差异切换补充 aria-label；npm run build 通过。
- conversation.css 将输入栏上下文圈隐藏点由 540px 降至 460px、模式选择由 460px 降至 400px，最紧凑布局延后至 360px；打开组分隔线固定为居中 12px。npm run build 通过（仅既有 chunk 体积提示），git diff --check 通过（仅 LF/CRLF 提示）。
- design.md 明确输入栏按 460/400/360px 逐级收敛，并记录预览栏 520/360px 窄屏规则与打开组分隔线尺寸；rg 校验规则命中，git diff --check 通过（仅 LF/CRLF 提示）。
- CUA 在开发版 PID 15648 / 窗口 1313672 实测更新后界面：打开按钮与箭头间 12px 分隔线可见；当前输入栏宽度下工作区权限、上下文圈、模型和发送按钮均保留；预览窄栏工具项未拥挤。截图 firstlight-after.png，CUA 会话正常结束。
- ConversationHeader.tsx 移除会话标题本身的 hover Tooltip，标题不再重复弹出提示；npm run build 通过（仅既有 chunk 体积提示），git diff --check 通过。
- conversation.css 让对话侧栏折叠按钮常显，并将预览「打开」主按钮和箭头按钮分别绑定 hover／focus／展开态底色；npm run build 通过（仅既有 chunk 体积提示），git diff --check 通过（仅 LF/CRLF 提示）。
- file_preview.rs 将 Windows「打开所在文件夹」从 Explorer 选中文件改为直接打开文件的父目录；cargo check --manifest-path src-tauri/Cargo.toml 通过。
- design.md 更新对话标题无 Tooltip、侧栏收起按钮常显、打开组悬停态和打开父目录语义；rg 命中新增规范，git diff --check 通过（仅 LF/CRLF 提示）。
- FilePreviewPane.tsx 移除包住整条路径与工具栏的原生 title，避免悬停「打开」和箭头时显示\\?\C:路径并遮住 Rain UI Tooltip；npm run build 通过（仅既有 chunk 体积提示）。
- conversation.css 为打开主按钮和下箭头加上比默认底色明显的柔和 hover/focus 填充，并显式覆盖按钮底色；npm run build 通过（仅既有 chunk 体积提示），git diff --check 通过。
- ConversationHeader.tsx 恢复左侧导航折叠按钮，并在终端右侧新增仅控制右侧预览的面板按钮；移除三个点菜单。npm run build 通过。
- ConversationPage.tsx 右侧预览按钮改为关闭整个动态预览，不再保留 40px 折叠残栏；重新点文件改动可再打开。npm run build 通过。
- FilePreviewPane.tsx 移除残栏折叠态，折叠全屏前行为结束；打开方式箭头改用独立 Tooltip 锚点，文件夹入口直接打开父目录。npm run build 通过。
- conversation.css 分别区分左右面板图标与 hover 底色，移除残留折叠窄栏样式；inline code 改为单行省略。npm run build 与 git diff --check 通过（仅 LF/CRLF 提示）。
- execution-layout.css 将已编辑卡片换行断点降至 420px，保留前置图标并让查看变更按钮留在标题行；npm run build 通过。
- MessageMarkdown.tsx 长路径代码片段单行显示，Tooltip 展示完整路径；npm run build 通过。
- design.md 明确左右折叠分别控制导航和右侧动态卡，右侧关闭后不留窄栏；记录差异卡片同行阈值、完整路径 Tooltip 与打开按钮各自 hover/Tooltip 规范。rg 和 git diff --check 通过（仅 LF/CRLF 提示）。
- ConversationHeader.tsx 右侧预览开关改为始终常显，并按展开状态切换标签；npm run build 通过。
- ConversationPage.tsx 右侧开关仅隐藏预览栏，保留 FilePreviewPane 实例与缓存；无已选文件时展开显示「无内容」。CUA 实测空状态、切换标签与已加载 random_note.md 的收起后恢复。
- FilePreviewPane.tsx 隐藏时保留挂载状态，确保重新展开复用已加载内容；npm run build 通过。
- conversation.css 增加隐藏面板与空内容占位样式，隐藏时不留窄栏；npm run build 与 git diff --check 通过（仅 LF/CRLF 提示）。
- design.md 明确右侧预览开关常显、收起保留已加载缓存、无缓存显示「无内容」；rg 校验命中，git diff --check 通过（仅 LF/CRLF 提示）。
- FirstLight 桌面验收：PID 4664 / 窗口 328570；验证常显开关、无内容占位、选择 random_note.md 后收起并重新展开可恢复预览。截图 firstlight-empty-preview.png、firstlight-cached-hidden.png、firstlight-cached-restored.png。
- FilePreviewPane.tsx 将差异统计移出滚动区，npm run build 通过。
- conversation.css 固定左侧行号，完整覆盖长行的变更底色，并加上增删标记线。npm run build 与 git diff --check 通过。CUA 窗口 328570 已查看新增行与顶部统计，未实拖横向滚动条。
- FilePreviewPane.tsx 为预览模式按钮接入 Tooltip 与独立文本标签，npm run build 通过。
- conversation.css 窄栏使用 28px 方形按钮居中图标，区分 hover 和键盘焦点底色。npm run build 通过。CUA 窗口 328570 确认可访问的「显示文件」按钮，未取得截图验证悬停。
- conversation.css 将行内代码与正文垂直居中、收紧行高并限制为正文宽度的 65%，给前后正文留空间。npm run build 通过，未做桌面截图验收。
- ConversationPage.tsx 保留右侧空面板节点以支持淡出，保持预览宽度与文件缓存。npm run build 通过。
- conversation.css 为左右面板加入 180ms 淡入淡出，跟随系统减少动态效果。npm run build、git diff --check 通过，尚未完成桌面动效验收。
- conversation.css 为右侧预览加入 240ms 滑入滑出与淡入淡出，正文同步伸缩，拖动调宽和减少动态效果时跳过布局过渡。npm run build、git diff --check 通过，未实测桌面动效。
- FilePreviewResizeHandle.tsx 提取共用拖动手柄，使用指针捕获。npm run build 通过。
- FilePreviewPane.tsx 与 ConversationPage.tsx 接入同一个手柄，空预览和文件预览共用宽度。npm run build 通过。
- conversation.css 拖动期间即时更新布局。git diff --check 通过，尚未实际拖动桌面窗口。
- rain.css 为 FirstLight 内所有 Rain UI UICheckbox 增强外框、勾选标记、hover 和键盘焦点对比度。npm run build、git diff --check 通过，未做桌面截图验收。
- DebugPanel.tsx 改用 Rain UI Checkbox，rain.css 移除上一轮 UICheckbox 覆盖。npm run build 通过。
- ConversationThread.tsx 保持事件原始顺序，过滤仅含 Quick ephemeral_react 标记的思考块。npm run build 通过。
- ConversationPage.tsx 已选对话时不再触发新会话预热。npm run build 通过。
- lib.rs 将常规模型目录探测放进隔离的 ACP 进程并缓存结果。cargo check 通过。未在本机 DeepSeek Harness 实测设置页往返。
- rain.css 为 Rain UI Checkbox 未勾选态补上边框，保留组件原生勾选配色。npm run build、git diff --check 通过。
- ConversationThread.tsx 恢复显示引擎传来的完整思考块，保持事件顺序。npm run build、git diff --check 通过。ACP 源码已核对回合内工具更新与回合结束后的消费限制，尚未实测 Harness 子任务。
- lib.rs 延长 ACP 事件接收至回合结束后，下一轮接管订阅。保留后台工具调用关联，收到进度和结果时不重开主回合，并按正文、思考和工具事件的接收顺序分块。cargo check 通过。
- acp-core/src/map.rs 保留仅含状态的 ACP 工具进度及补充入参。cargo check 和 git diff --check 通过。
- 核对本机 Harness 0.2.2-rc.5 的 dsh-acp Bridge，reasoning 块逐字转发，父会话工具调用及结果通过 ACP 输出，子会话内部事件未在父会话订阅中转发。
- cargo test --manifest-path src-tauri/Cargo.toml --lib 通过 24 项，包含后台工具回合结束后更新和思考原文顺序回归检查。尚未用真实 Harness 子任务做端到端验收。

## DeepSeek Harness 接入审计

- 已有：智能体检测和安装，模型分组及刷新，思考强度，ACP 发送、恢复、停止、工具状态、一次性授权，已知调用在主回合结束后的更新，整体上下文用量。
- 本轮：manager.rs 按握手能力发送 session/close。lib.rs 阻止权限切换重启有后台工具运行的 DSH 进程，并把仍运行的后台工具关联到原消息。ConversationThread.tsx、ResponseStream.tsx、execution-layout.css、types.ts 显示后台运行计数，保留思考原文的换行和格式字符。
- 首要缺口：Harness 同源实时片段、子会话目录与完整历史、后台任务目录及独立取消、断线后的事件补齐。ACP v1 没有这些完整数据。Dsh 0.2.2-rc.5 的 acp 默认配置不启动 Web 会话控制器，web 配置有控制器与 Gateway。sdk 默认配置有 JSON-RPC 服务，已实测 initialize 返回 deepseek-harness-sdk-runtime，shutdown 正常退出。握手成功不代表可以跨进程订阅现有 ACP 会话。
- 下一步：用单一 Harness 实例验证父会话创建、session.follow()、子会话目录和后台控制，同时记录同轮 ACP 与原生日志事件。按会话 ID 和日志序号合并及恢复。若单 Host 双入口无法获得支持，评估以原生 Host 为新 DeepSeek 会话的唯一所有者，保留已有 ACP 会话恢复路径。其他引擎单独迁移 ACP v2 状态与子会话路由。
- 其他缺口：客户端未接 Harness session/list 导入、原生历史分页/分叉/归档，ACP 会话建立与恢复仍传空 MCP 清单，发送入口只有文本，未接图片或资源引用。引擎命令目录已解析但未显示，计划和压缩事件缺独立界面。上下文只有总量，无可靠的逐类用量或成本。权限档目前仍是进程级切换，缺每会话切换、后台权限交互和独立任务取消。
- 协议参考：[Harness ACP](https://github.com/deepseek-ai/deepseek-harness/blob/master/packages/acp/acp/README.md)、[Harness 会话控制器](https://github.com/deepseek-ai/deepseek-harness/blob/master/packages/api/session-controller/README.md)、[Harness SDK](https://github.com/deepseek-ai/deepseek-harness/blob/master/packages/sdk/protocol/README.md)、[ACP v2 迁移](https://github.com/agentclientprotocol/agent-client-protocol/blob/main/docs/protocol/v2/migration.mdx)。
- 验证：npm run build 通过，cargo test --manifest-path src-tauri/Cargo.toml --lib 通过 24 项。临时 DSH_HOME 中实际执行 ACP initialize、session/new、session/close 均成功，进程正常退出；原生 SDK initialize 与 shutdown 也成功。尚未实测 Web Gateway 对同一活动 ACP 会话的 follow，未发送真实子任务。
- dsh-observer.mjs 注册 Harness 同进程事件插件，保留实时思考、原生会话事件和子会话关系。真实 codeArts-ds 回合产生 12 条原生思考增量、1 个子会话、2 次工具调用和对应结果。默认路由真实测试返回 Insufficient Balance。
- dsh_observer.rs、agent.rs、lib.rs 接入 FirstLight 自有启动补丁、逐页事件读取和父子访问校验、后台任务与子智能体停止，以及原生后台活动期间的权限重启保护。隔离 Harness 的原生任务测试成功读到进度与输出，并独立停止为 killed。
- ConversationPage.tsx、DshActivity.tsx、types.ts 接入原生记录、子会话和后台任务列表，npm run build 通过。design.md 更新原生记录约定，git diff --check 通过。
- 原生验收：真实 codeArts-ds 子智能体成功执行，再次运行时独立发出停止请求，子会话报告 aborted，父回合仍报告 end_turn。真实 Harness Jobs 注册测试输出和进度后停止为 killed。Rust 单测 25 项通过，包含分页完整行与父子访问边界。前端构建和 Node 语法检查通过；桌面窗口已枚举确认开发版，未在桌面中再发真实请求。
- 思考路由实测：advanced 完成一次只读 Markdown 文件名查询，ACP 未发送 agent_thought_chunk，Harness 原生通道也没有 reasoning 增量或提交的 reasoning 块。本轮未复现 Quick 标记。现有 desktop overlay 的 advanced 未声明 reasoningEfforts；codeArts-ds 有低至最高档声明，真实回合抓取到父子详细思考。未修改路由配置。
- DshActivity.tsx 删除主对话底部重复的 Harness 原生历史卡，保留子会话和后台任务。npm run build 通过。
- TurnDiffRollup.tsx 和 execution-layout.css 给过程内编辑列表加 file-diff 图标并对齐思考和工具行，文件名对齐标题，增删统计靠右。npm run build 与 git diff --check 通过。
- 对照 Android-Toolkit processSegments.ts、AgentActivityTimeline.tsx 与 turn/body/parallel.rs。界面按可见正文断开过程，后端独立管理工具调度、受限并发和结果顺序。FirstLight 继续消费 ACP 引擎事件。
- design.md 记录编辑列表和原生事件展示。CUA 读取开发窗口 1449714 的已编辑节点，窗口最小化，未做视觉验收。
- TurnDiffRollup.tsx 将执行过程内编辑列表改为每个文件一行，编辑图标、标签、文件名与增删统计共用一行。npm run build 通过。
- execution-layout.css 使用内容宽度并在窄栏省略文件名，design.md 记录同行规则。npm run build、git diff --check 通过。
- 桌面 CUA 读取确认执行过程的列表项为「已编辑 note2.md+19−0」，桌面截图未取得。
- TurnDiffRollup.tsx 仅保留行内文件名作为点击入口，其他内容在同一行。npm run build 通过。
- execution-layout.css 为行内文件名加下划线和键盘焦点，移除行背景。npm run build、git diff --check 通过。
- execution-layout.css 降低行内文件名亮度，改为淡色 1px 点状下划线，悬停与选中只轻微提亮。npm run build 与 git diff --check 通过。
- DshActivity.tsx 分离根会话数据读取和子智能体详情，下移的子智能体列表移除，查看子会话时显示状态、当前工具、思考和消息。npm run build 通过。
- DshChildPicker.tsx 和 ConversationHeader.tsx 添加顶栏 Popover、运行状态和父子面包屑。npm run build 通过。
- ConversationPage.tsx 将点击子智能体接入独立查看页，返回可恢复父对话。conversation.css、design.md 定义中央入口和列表布局。npm run build、git diff --check 通过。
- CUA 开发版窗口 1449714 验证「2 个子智能体」入口、名单中的写一首短诗空闲状态、切入后的子会话回复、点击父标题返回。未进行鼠标悬停实测。
- ConversationThread.tsx 的会话参数收窄为消息渲染所需字段，供子会话复用。git diff --check 通过。
- DshActivity.tsx 把子会话原生任务、思考、工具和回复转换为通用消息，保留后台任务。git diff --check 通过。
- Composer.tsx 支持同款只读输入框与发送键说明。git diff --check 通过。
- ConversationPage.tsx 将子智能体接到共享消息流、输入区和独立停止操作。git diff --check 通过。
- conversation.css 移除子会话专用卡片布局和隐藏输入框的规则，沿用主对话间距。git diff --check 通过。
- design.md 记录子会话复用主对话消息流和输入区的规则。git diff --check 通过。
- ConversationPage.tsx 为子会话接入同款回到最新消息按钮，独立记录父子滚动状态。git diff --check 通过。
- conversation.css 保留子智能体原生回复中的单个换行，避免诗句被合并。git diff --check 通过。
- 子会话同款布局验收：npm run build 通过，npm test 18/18，git diff --check 通过。CUA 开发版窗口 1449714 实测子会话消息气泡、执行过程、原有四行回复和底部只读输入框，点击父标题后显示主对话输入框。
- WorkspaceSidebar.tsx 改用删除项目与垃圾桶图标。git diff --check 通过。
- RemoveWorkspaceItemDialog.tsx 使用删除标题和红色确认按钮，说明项目入口移除后的保留范围。git diff --check 通过。
- lib.rs 记录消息结束时间与回合结算时间，覆盖正常完成、失败、取消和关闭。git diff --check 通过。
- dsh-observer.mjs 为新提交的现场事件记录接收时刻，node --check 通过。
- DshActivity.tsx 为子会话消息使用新事件时间，保留无时间戳旧记录。git diff --check 通过。
- types.ts 接入可选的回合完成时间。git diff --check 通过。
- ConversationHeader.tsx 将子智能体停止入口放进顶栏；Composer.tsx 移除只读输入分支。
- effects.ts、TurnElapsed.tsx、effects.test.mts 实现秒、分秒、时分秒的回合计时，单元测试 4/4。
- ConversationPage.tsx 移除子会话输入栏和预留高度，接入主对话耗时与子会话顶栏停止按钮。git diff --check 通过。
- conversation.css 对齐输入框上方的计时和运行提示。git diff --check 通过。
- ConversationThread.tsx、TurnDiffRollup.tsx、conversation.css 在复制右侧显示逐条消息完成时刻，文件卡下沿用同一时间规则。git diff --check 通过。
- design.md 记录消息结束时间、回合计时及子会话无输入栏布局。git diff --check 通过。
- lib.rs 增加消息块结束时刻与回合时钟冻结的回归用例。git diff --check 通过。
- DshActivity.tsx 合并快照与实时事件时保留后到的时间戳。git diff --check 通过。
- 最终验证：npm run build 通过，npm test 19/19，cargo test --manifest-path src-tauri/Cargo.toml --lib 26/26，git diff --check 通过。CUA 开发版窗口 853034 实测删除项目菜单、红色确认按钮（取消退出）和无输入框的子会话；计时通过前后端单元用例验证。
- RemoveWorkspaceItemDialog.tsx 统一删除对话和删除项目弹窗的按钮组合，两个动作使用相同尺寸、宽度和对齐。git diff --check 通过。
- 删除确认弹窗恢复取消按钮原有描边，保持共用尺寸。CUA 窗口 853034 验证按钮同行对齐并取消退出；git diff --check 通过。
- ConversationPage.tsx 为项目删除和对话删除补充全局 Sonner 提示，对话失败附带原因。
- rain.css 和 design.md 对照 AndroidToolkit，使用语义状态图标配色与浮层底色。git diff --check 通过。
- npm run build 通过、npm test 19/19。CUA 开发版窗口 853034 添加并删除临时项目，在右下角检测到 Sonner「项目已删除」。
- App.tsx 将全局 Sonner 移到标题栏下方居中；rain.css 使用自适应内容宽度的胶囊；design.md 更新位置和形态。git diff --check 通过。
- npm run build 通过。CUA 窗口 853034 删除临时项目，截图确认「项目已删除」为标题栏下方居中的胶囊，宽度随内容收缩。
- AGENTS.md 与 design.md 写入顶部胶囊和右下角更新列表规则。
- app_updates.rs、lib.rs 接入 FirstLight 正式发行版检查和官方发行页入口，agent_packages.rs 复用版本比较。git diff --check 通过。
- StartupUpdates.tsx 新增启动检查与右下角更新列表，限制智能体检测并发，按应用和目录顺序显示。
- App.tsx、SettingsPage.tsx 接入更新提示的智能体设置入口。git diff --check 通过。
- StartupUpdates.tsx 使用 Rain UI 已有 close 图标，修复类型检查。git diff --check 通过。
- npm run build 通过，npm test 19/19，cargo test --manifest-path src-tauri/Cargo.toml --lib 26/26。CUA 开发版窗口 141478 验证启动后在右下角按顺序列出 5 个真实智能体更新，点击查看跳转到智能体设置。GitHub 正式发行版接口返回 404，当前无法实测应用更新条目。
- AGENTS.md、design.md 添加事件界面必须有 Debug 预览的规则；types.ts、ConversationPage.tsx 接入同款 AI 询问示例，真实询问与授权优先。git diff --check 通过。
- StartupUpdates.tsx、App.tsx 让 Debug 复用更新面板和删除确认组件，模拟动作不访问发行页、更新或删除记录。git diff --check 通过。
- DebugPanel.tsx、DesktopChrome.tsx 增加提示、更新、删除确认和 AI 询问入口，触发后收起 Debug 并保留自检功能。git diff --check 通过。
- StartupUpdates.tsx、desktop.css 防止更新面板遮挡待回答或授权卡。App.tsx 切到版本预览时结束模拟询问。git diff --check 通过。
- 最终验证：npm run build 通过，npm test 19/19，git diff --check 通过。CUA 开发版窗口 141478 验证 Debug 的 AI 询问单选、多选、提交与拒绝，顶部成功胶囊，右下角应用与智能体更新预览，以及删除项目确认；询问显示时更新面板已避让。真实引擎询问路径按 ACP 源码核对，本轮未向实际引擎发送请求。
- InquiryPrompt.tsx 使用 Rain UI RadioGroup、RadioGroupItem 和 UICheckbox，保留提交条件与多选上限。git diff --check 通过。
- rain.css、App.tsx、execution-process.css 让浮层和通知共用输入区底色。App.tsx、SettingsPage.tsx 移除跳到设置的更新入口。git diff --check 通过。
- StartupUpdates.tsx 新增每行更新动作、最小化和可重开的右下角入口。智能体复用安装通道，Debug 更新只演示提示。git diff --check 通过。
- AGENTS.md、design.md 记录统一浮层颜色、Rain UI 询问控件、逐项更新和右下角入口。StartupUpdates.tsx 为 FirstLight 更新按钮提供独立无障碍名称。git diff --check 通过。
- 最终验证：npm run build 通过、npm test 19/19、git diff --check 通过。CUA 开发版窗口 141478 验证更新面板与输入框一致的底色、逐项更新按钮、最小化及右下角重开、模拟更新提示，以及 Rain UI 单选与多选后提交。未安装任何实际更新。
- InquiryPrompt.tsx 改为逐题作答，单选使用无圆点的 Rain UI 按钮并自动推进，多选复用 Debug 的 Checkbox。git diff --check 通过。
- StartupUpdates.tsx 在更新行左侧显示真实阶段或模拟百分比，右侧提供暂停与继续。真实暂停仅在安装启动前生效，安装开始后保留状态和原因。git diff --check 通过。
- App.tsx、DebugPanel.tsx 把「更新进度」接入右下角面板；desktop.css 定义进度条；design.md 记录询问选择方式、Checkbox 和更新暂停规则。git diff --check 通过。
- StartupUpdates.tsx 修复 TypeScript 对异步更新任务引用的过度收窄。git diff --check 通过。

## 提交前总验证（2026-12-04）

- 收工前跑全套：`npm run build` 通过（tsc --noEmit + vite build）；`npm test` 19/19；`cargo test --manifest-path src-tauri/Cargo.toml --lib` 26/26；`cargo test --manifest-path crates/Cargo.toml` 34 + 6 + 9 全过；`git diff --check` 无空白错误。
- 首次跑 crates 单测时 `resolve_launch_wraps_cmd_shim` 失败，报 `ProgramMissing`。查下来不是产品代码问题：它和 `resolve_launch_keeps_explicit_program_direct` 共用 `%TEMP%\acp-core-profile-<pid>`，并行跑时后者先 `remove_dir_all` 把前者刚写好的 `.cmd` 删掉了。两个用例改成 `-shim-` / `-direct-` 各自一个目录，连跑 3 次全过。
- 本轮改动同一批提交，未单独打标签。

## 更新进度环改造（2026-12-05）

- 需求：右下角更新列表只保留两行文字（名称、版本），进度环与安装/暂停/继续按钮在右侧，并加厂商品牌图标；进度统一换成圆形进度条，删除横条进度和「模拟更新完成/模拟下载」这类多行文案。参考图为浅色轨道 + 一小段高饱和进度弧 + 居中大号数字。
- `src/components/ui/animated-circular-progress-bar.tsx` 保留 layro CLI 落盘的一份，仅按项目适配：`cn` 用 Rain UI、v4 写法改 v3（`delay-[var(--delay)]`、`duration-[var(--transition-length)]`）、补 `showValue`。轨道色约定写进组件注释：传半透明语义色（`hsl(var(--muted-foreground) / 0.25)`）比实心 token 更接近参考图。
- `src/shell/StartupUpdates.tsx` 行结构改为 `UpdateRow`：品牌标 + 名称 / 第二行「本地 x → 远程 y」；右侧 40px 环（`size-10`、`text-[11px]`、居中整数百分比）+ 暂停/继续或更新按钮；状态文案进 `sr-only` 的 `role="status"`。进度弧 `hsl(var(--primary))`，暂停态转 `hsl(var(--muted-foreground))`，完成后隐藏进度环只留更新按钮。删掉旧的 `UpdateVersion` 横排版本组件。
- `src/shell/updatePhases.ts` 新增阶段百分比映射（preparing/paused 15、installing 65、verifying 92），右下角面板和设置页共用，不再各写一套。
- `src/shell/desktop.css` 删除横条进度的 `.startup-update-progress`、`.startup-update-paused`；`src/lib/utils.ts` 删除，`cn` 统一从 `rain-ui` 取。
- `src/pages/settings/AgentSettings.tsx` 安装/更新期间按钮内显示同一款环形进度条（`size-4`、不显示数字），轨道色与右下角面板一致，阶段文案在安装中/验证中之间切换。
- `AGENTS.md`、`design.md` 写入规则：更新进度只用这个环形组件、阶段百分比只从 `updatePhases.ts` 取、更新行只排两行文字、进度环与按钮在右侧、状态走 `sr-only`。
- 验证：`npm run build` 通过（tsc --noEmit + vite build）；`npm test` 19/19；`git diff --check` 无空白错误。CUA 开发版窗口 141478（pid 30288）在 Debug → 更新进度 预览下截图核对：运行态 66%（紫色弧从 12 点顺时针、浅灰轨道、居中 66、右侧暂停按钮）、暂停态 74%（弧转灰、按钮变继续）、完成态 100% 后进度环隐藏并回到更新按钮；暂停/继续按钮点击后无障碍树同步出现「继续更新 Codex」「暂停更新 Codex」。设置页的环形进度条要真实安装才会出现，本轮未触发安装，仅静态核对代码路径。系统减少动态效果只做了 `motion-reduce` 类核对，未改系统设置实测。真实更新仍不可实测：GitHub 发行版接口 404。

## 更新进度环缩小与关闭后气泡（2026-12-05）

- 进度环外径 40px → 32px（`size-8`），中间数字 11px → 10px，保留 `tabular-nums`。CUA 截图里轨道、进度弧和「15」都清楚，右侧更新/暂停按钮高度与环相当。
- `collapse()` 收紧焦点处理：先用 `document.activeElement.matches(":focus-visible")` 判断是否键盘操作，只有键盘关闭才把焦点送回右下角入口。Rain UI 的 `Tooltip` 在 `onFocus` 时也弹出，鼠标关闭后程序化聚焦会让「打开版本更新」气泡一直挂在画面上。
- 规则写进 AGENTS.md（浮层关闭与带气泡入口的焦点处理）；design.md 更新环尺寸与数字字号。
- 验证：`npm run build` 通过；`npm test` 19/19；CUA 窗口 141478（pid 30288）在 Debug → 更新进度预览里点「更新 Codex」后出现 32px 环（15%，紫弧 + 灰轨道 + 居中 15），再点关闭按钮，无障碍树里不再有 ToolTip 节点，截图只剩圆形入口按钮。
- 未验证：键盘关闭后焦点回到入口这条路径（UIA Invoke 不产生 `:focus-visible`，只能按代码路径推断）；真实安装的进度仍未实测。

## 只更新 CLI、按通道并行（2026-12-05）

- 需求口径（用户）：只更新 CLI，桌面应用不代为更新，只提示用户自己去更新；同时问过能否并行，选定「按通道并行（npm 一条队列、winget 一条队列，各自内部串行）」。
- `src/shell/updateEligibility.ts`（新）收口判定 `canUpdateInApp`：npm 装的恒可更新；winget 装的只有探测到 CLI 且没有桌面目录时（Qoder 的 CLI 变体）可更新；探测到桌面应用一律 false。设置页和右下角面板都调它。
- `src/shell/updateQueue.ts`（新）`nextToStart(state)`：一条通道一轮只放一个任务，同通道串行；`installing`/`verifying` 都算占用通道；`paused`/`preparing` 不自动起。
- `src/shell/StartupUpdates.tsx`：worker 组装条目时带上 `updatable`，不可更新的行在按钮位显示「在应用内更新」提示（带 Tooltip，键盘可聚焦），不再给更新/暂停按钮；调度改走 `nextToStart`，两条通道可同时各跑一个。
- `src/pages/settings/AgentSettings.tsx`：同一判定决定按钮位；标题行改两行（名称 / 版本），远程版本只有真的更新时才写，修掉 Grok CLI 和 WorkBuddy 那种「本地比远程新」的倒退箭头。
- `src-tauri/src/agent_packages.rs`：`updating_cli_only` 后端兜底——更新请求落在桌面应用上直接返回「这是桌面应用，请在它自己的界面里更新。」，绕过界面直接 invoke 也过不去；补 5 条单测（ZCode 桌面拒更新、Codex CLI 放行、Qoder 仅 CLI 放行、Qoder CLI+桌面拒绝、探测不到按放行）。
- 测试：`tests/updateQueue.test.mts` 5 条、`tests/updateEligibility.test.mts` 3 条，挂进 `package.json` 的 `test`。
- `AGENTS.md` 记规则：只更新 CLI、判定单点写在 `updateEligibility.ts`、按通道并行不改全局单队列、远程不比本地新时不画箭头；`design.md` 同步两行行型、两种环尺寸（面板 `size-8` 带百分比 / 设置按钮 `size-4` 不带数字）和桌面应用只提示。
- 验证：`npm run build` 通过；`npm test` 27/27；`cargo test --manifest-path src-tauri\Cargo.toml --lib` 27/27；`cargo test --manifest-path crates\Cargo.toml` 34 + 6 + 9 全过；`git diff --check` 无输出。CUA 开发版窗口 pid 37240 / window_id 600204：点「重新检测」后 Grok CLI 只写「本地 2.0.7」、WorkBuddy 只写「本地 5.11.3」（不再出现倒退箭头），Qoder、ZCode 行显示「在应用内更新」，Claude Code、Gemini CLI 仍有「更新」按钮；右下角面板四行与设置页一致（Screenshot：`%TEMP%\fl-agents-final.png`、`%TEMP%\fl-panel-open.png`）。
- 未验证与已知缺口：真实 npm / winget 更新本轮没触发（不去动用户已装环境），所以「桌面应用被拒更新」只有单测覆盖、没有真机请求；Codex 行显示「本地 版本未知」——本机只有 `AppData\Local\Programs\Codex++` 这个 GUI 程序，PATH 和常见 npm/pnpm 全局目录里都没有 `codex.cmd`，取不到版本号，非本轮引入；安装探针曾全局装 `opencode-ai`，需要时 `npm uninstall -g opencode-ai` 清掉。

## 使用方式回到行内，版本行跟着它走（2026-12-05）

用户原话：「把之前的 select 的 cli 和应用切换放回来，我切换为应用，他应该去识别应用的版本。cli 就 cli 的版本」，同一条里还有「hover 配色不对」和「tooltip 这个删除掉」。

- `src/pages/settings/agentSurface.ts`（新）：`app` / `cli` 两种使用方式存在 `firstlight.agent-surface`。`surfaceChoices` 只在应用和命令行都探测到时给两个选项，只有一种就不摆选择器；`agentSurface` 保存值失效时回落到第一个可用项，订阅接口让同屏的地方一起跟上。
- `src-tauri/src/agent_packages.rs`：`AgentVersions` 加 `app_version`，三条通道都填——npm 通道取桌面版本，WinGet 通道的 local 依次看桌面目录自报版本、应用版本、CLI 版本，没有包可比的通道只带应用版本。`desktop_version` 读主程序 `VersionInfo.ProductVersion`（只跑一次 PowerShell，超时 6s），`app_executable` 跳过 `Uninstall` / `Setup` / `Crash` / `Repair` / `Elevate` 这类同名程序，名字对不上时退到体积最大的 exe。
- 同文件新增 `short_version`：文件版本常多带一段构建号（ZCode 报 `4.0.0.10870`，winget 报 `4.0.0`），界面上按应用自己的写法显示三段，`2.1.335` 这种本来就是三段的原样保留；只用在桌面版本上，CLI 的 `--version` 输出不动。
- `src/pages/settings/AgentSettings.tsx`：行右恢复「使用方式」`Select`（`size="sm"`、`settings-select w-20`，选项说明写清看哪边的版本），`versionLinesFor` 按选中的安装出内容——选应用只写「应用 · 4.0.0（→ 远程）」，选命令行才列「引擎」和「对话适配器」两行；应用行的远程版本只取 WinGet 通道的，npm 的远程版本属于包，不能拿来画应用的箭头。
- `src/shell/updateEligibility.ts`：`surface === "app"` 直接返回 `false`，选了应用的行不出现「更新」按钮，只留「在应用内更新」；`tests/updateEligibility.test.mts` 补一条「选了应用就不给应用内更新，哪怕命令行也用 npm 装着」。
- 配色：整行展开的点击面不再用 `bg-muted/25`，改由 `settings.css` 的 `.settings-row:hover` 叠 5% `--foreground`；那层 `Tooltip`（「配置默认模型与交互方式」/「收起配置」）删掉，无障碍名走 `aria-label`。
- `design.md` 同步：版本行前缀的含义（引擎 / 对话适配器 / 应用）、使用方式选择器与版本行的绑定关系、应用版本显示三段、整行 hover 只叠前景色不用 muted。
- 验证：`cargo test --lib` 29/29（`agent_packages` 5 条，含新增 `app_version_shows_what_the_app_shows`）；`cargo check --all-targets` 通过；`pnpm test` 30/30；`pnpm exec tsc --noEmit` 仍是 65 条存量 TS2322（Rain UI `ButtonProps` 类型漂移），改动文件里只有 `AgentSettings.tsx` 原有的 4 条 Button 报错，`agentSurface.ts`、`updateEligibility.ts`、`conversation/api.ts`、`conversation/types.ts` 均干净；`git diff --check` 无输出。Rain UI `Select` 的 props 已核对（`options[{value,label,description}]`、`value`、`onChange(val: string)`、`size`、`className`、`aria-label` 全在）。
- 未验证：CUA 没做成画面验收——开发版窗口 pid 33340 / window_id 728904 处于最小化（bounds 292x39），无障碍树能读、截图和点击都被 `window_minimized` 拒掉；恢复窗口和切前台需要用户授权。所以「版本行随选择切换」和「hover 看着对不对」目前只有代码、类型和单测证据。`EngineDto` 没有加 `appVersion`：设置页读的是 `agent_versions` 返回值（已带 `appVersion`），`engines` 只提供 `appPath`。

## 使用方式认得出 Store 应用，应用自带的命令行不再冒充 CLI（2026-12-05）

- 截图里三个问题一起修：下拉说明被截成「看…」；DeepSeek Harness 只该有「应用」；Claude 和 Codex 明明装着应用却不给「应用」。
- `crates/agent-catalog/src/presence.rs`：`AgentEntry.app_packages` 之前没人读，现在真读——Store / MSIX 装的桌面应用不在 `Programs` 下，按 `HKCU\Software\Classes\Local Settings\...\AppModel\Repository\Packages` 里的包名整段相等来认，版本直接取包名里的那一段（就是应用界面上的写法）。`OpenAI.Codex` 与 `OpenAI.CodexPrimaryRuntime.v26-…` 是两个包，只认前者。本机 Claude 同时登记着 `Claude`（6.28899.6.0，11/28）和 `AnthropicPBC.Claude`（18.19841.1.0，12/04）两份，按目录改动时间取新的，选到 18.19841.1.0。`PackageRootFolder` 读不到时退回 `C:\Program Files\WindowsApps\<完整包名>`，不做可执行文件探测——那个目录普通权限读不了，探了只会把真装的说成没装。
- `AgentPresence` 加了 `app_version` 和 `bundled`。`bundled` 是「命中的命令行就在这个应用目录里」：DeepSeek Harness 的 `dsh.cmd` 在应用自己的 `resources\runtime\cli\bin` 下，那是应用自带的运行时。`EngineDto.bundled_cli` → `Engine.bundledCli` → `src/pages/settings/agentSurface.ts` 的 `surfaceChoices()`，这种条目只给「应用」，不给一个装了也没法单独升级的「命令行」。
- `src/pages/settings/AgentSettings.tsx`：使用方式的下拉给了 `contentClassName="w-56"`，说明缩成「读应用自己报的版本」「读命令行与对话适配器」，整句显示。
- `src-tauri/src/agent_packages.rs`：`versions()` 先看 `presence.app_version`（注册表里就有，不必再起 PowerShell 读文件版本），没有才走原来的 `desktop_version`。
- 验证：`cargo test -p agent-catalog` 12/12（含新增的 `msix_package_name_is_matched_as_a_whole_segment`、`cli_inside_the_app_is_bundled`）；`cargo check --manifest-path src-tauri/Cargo.toml` 通过（winreg 0.55 进 `crates/Cargo.lock`）；临时探针（跑完即删）实测 `claude app=…AnthropicPBC.Claude_18.19841.1.0… ver=18.19841.1.0`、`codex app=…OpenAI.Codex_26.1123.13983.0… ver=26.1123.13983.0`、`dsh app=…\DeepSeek Harness bundled=true`；`pnpm exec tsc --noEmit` 仍是 65 条存量 TS2322，改动文件无新增。
- 未验证：界面上的实际效果还是没做成画面验收，窗口最小化、切前台要授权；这轮结论只有编译、单测和探针输出。
## 使用方式接上真正的启动分支（2026-12-05）

用户原话：「直接 copy orca 即可，改写为 rust」；对「命令行没装也别藏起来」回的是「要，接上真正的启动分支」。所以先把 Orca 那套「这次走哪个面」的模型整段搬过来，再让它真的决定起哪个程序。

- 对照 Orca（`D:\workspace\tmp\orca-main`）只搬模型，不搬界面：`AgentLaunchRoute` 收敛成 `crates/agent-catalog/src/launch.rs` 的 `Surface { Chat, Cli }`；`resolveAgentLaunchRoute` 的那串 blocker 压成三种拒绝理由 `RouteRefusal { NoChat, NoCli, CliMissing }`，每种都带一句人话（「只有桌面应用，接不了对话」/「没有单独的命令行，只能走内置对话」/「命令行还没装，装上就能用它起会话」）。历史值 `app` 读成 `chat`，别让人上一次的选择把行弄坏。同文件里 `offers_cli`（有对话能力且自带 CLI 列表）、`cli_missing`、`route`，四条单测。
- `crates/agent-catalog/src/lib.rs` 导出这组函数；`catalog` 只产出数据，不含任何进程或 Tauri 依赖。
- 前端 `src/pages/settings/agentSurface.ts` 按同一套重写：`AgentSurface` 就是 `"chat" | "cli"`；`offersCli` 只认 `cliInstallable && !bundledCli`（应用自带的那套命令行装不了也升不了，不给这一项）；`cliMissing` = 给了这一项但本机没装；`surfaceChoices` 两种能力都有才摆选择器。`Engine.cliInstallable` 来自后端 `EngineDto.cli_installable`，源头是 `agent_catalog::offers_cli`。
- `src/pages/settings/AgentSettings.tsx`：下拉两项写「对话」/「命令行」，说明分别是「在 FirstLight 里直接聊」和「用它自己那套命令行起会话」；选命令行却没装时版本行写「命令行 · 未安装」，右侧按钮退回「安装」而不是「更新」。「在应用内更新」不再看选择器——它只跟桌面应用版本有关，选哪个都该给。
- `src/shell/updateEligibility.ts`：这一行选了命令行、命令行却还没装时不谈更新，先装。
- 真启动分支（这轮的重点）：`SubmitInput.surface` → `submit_turn` 先按 `agent_catalog::route` 卡一道（不满足就直接给出理由，不落到通用「引擎未就绪」），再把 `Surface` 一路带到 `AgentBackend::open` / `resume`。`agent::launch_program` 决定程序名：选「对话」用预设写的那个名字，交给 `acp-core` 自己解析（本机有就用本机的，没有才 `npx -y` 免装运行）；选「命令行」只认 `preset.resolve_entry()` 出来的绝对路径，找不到就明确拒绝「本机还没装命令行，先装上再用它起会话」，绝不偷偷改成临时下载。`pin_launch` 比对生效档案里的 `program`，真变了才 `upsert_profile` + `shutdown_engine`，下一条消息用新程序重起；参数跟着预设重置，因为临时下载那份的 argv 只属于被换掉的那个程序。Debug 的握手自检显式用「对话」。
- 顺手修了两处存量测试问题（`cargo test --lib` 之前根本编译不过，`cargo check` 不编 `#[cfg(test)]` 所以一直没暴露）：`agent_packages.rs` 的 `AgentPresence` 初始化少了 `app_version` / `bundled`。
- 验证：`cargo test --lib` 32/32（新增 `the_chat_surface_leaves_the_preset_program_alone`、`the_cli_surface_only_accepts_a_program_that_is_already_installed`、`an_unknown_preset_has_no_launch_program_to_guess`）；`cargo test -p agent-catalog` 16/16；`cargo check`（src-tauri）通过；`pnpm test` 37/37（`tests/agentSurface.test.mts` 7 条覆盖两种面、命令行没装仍给「命令行」、应用自带命令行只给「对话」、历史 `app` 读成 `chat`）；`pnpm exec tsc --noEmit` 仍是 65 条存量 TS2322（Rain UI `ButtonProps` 类型漂移），改动文件无新增。
- 未验证：没在真机上用「命令行」分支起过一次会话——本机 `codex` 的 ACP 适配器只在 npx 缓存里，`resolve_entry()` 找不到，按设计会被拒；`claude` 的适配器是否在本机也没单独确认，所以这条分支目前只有单测证据。界面上的按钮与标签这轮没重做画面验收（没有动用户窗口）。
- 已知缺口（沿用）：`AgentPresence::ready()` 仍不看 `app`；`usage.rs` 只读 Claude 的 transcript；Windows 孙进程回收还是靠 `taskkill /T /F`；`StartupUpdates.tsx` 调 `canUpdateInApp` 时没传 `surface`（列表里的更新按钮只管 CLI 包，缺命令行时按 `cliPath` 已为空自然落空）。

- 2026-12-04：新增对话调度需求设计 docs/conversation-dispatch-requirements-20261204.md。rg 确认 R1–R8，git diff --no-index --check 未报空白问题。
- 2026-12-04：新增 docs/conversation-dispatch-test-plan-20261204.md。已检查 8 项需求、9 条测试用例、两份文档的相对链接和空白差异。业务测试留待实施阶段执行。
- 2026-12-04：`crates/agent-catalog/src/launch.rs` 兼容旧 `cli` surface 时统一解析为 ACP 对话 `chat`；Rust 单测断言同步。下一步跑 agent-catalog 测试。
- 2026-12-04：`src/pages/settings/agentSurface.ts` 删除每智能体的启动方式偏好，旧调用统一返回 `chat`。`src/pages/settings/AgentSettings.tsx` 移除对话／命令行选择器，CLI 安装与更新按钮继续由安装通道控制。`tests/agentSurface.test.mts` 改为验证新旧会话统一走 ACP。随后执行前端测试。
- 2026-12-04：`AGENTS.md` 将「使用方式」规则更新为统一 ACP 对话调度，保留 CLI／桌面应用独立安装更新。下一步同步 design.md 的旧交互说明。
- 2026-12-04：`design.md` 更新智能体版本行与启动调度规则，移除使用方式选择器描述，保留 CLI／桌面应用独立安装更新规则。下一步执行前端与 Rust 回归。
- 2026-12-04：验证 `cargo test --manifest-path crates/agent-catalog/Cargo.toml` 16/16、`cargo test --manifest-path src-tauri/Cargo.toml --lib` 32/32、`cargo check --manifest-path src-tauri/Cargo.toml` 通过、`pnpm test` 31/31。`pnpm exec tsc --noEmit` 仍被项目既有 Rain UI `ButtonProps.variant` 类型漂移阻断，检查错误分布于多处未改 UI 文件；此次 TS 模块的运行测试通过。下一步对照改动清单并做 diff 检查。
- 空白检查发现 AGENTS.md 与 design.md 文件尾部多一个空行，已清理并复查。
- 2026-12-04：设计并生成亮色版「棱镜初芒（Light Prism Ray）」图标矢量文件 `public/icon.svg` 与 `src/assets/firstlight-icon.svg`，在 `index.html` 接入 `<link rel="icon" type="image/svg+xml" href="/icon.svg" />`，并运行 `npx tauri icon public/icon.svg` 生成 `src-tauri/icons/` 全套桌面/任务栏图标（`icon.ico`、`icon.icns`、`32x32.png`、`128x128.png`、`128x128@2x.png` 等，已读取检查 `128x128@2x.png` 渲染效果）。`npm test` 31/31 通过；`npm run build` / `npx vite build` 受存量本地 `rain-ui` 依赖（`ButtonProps.variant` 类型漂移与 `clsx` 解析）阻断。
- 2026-12-04：确认 Gemini 更新的图标资源已覆盖 Tauri Windows `icon.ico`、PNG/ICNS 及应用磁贴图，`tauri.conf.json` 已包含 ICO、PNG 资源；`index.html` 引入 `public/icon.svg` 作为网页图标。`cargo check --manifest-path src-tauri/Cargo.toml` 通过，`cargo build --manifest-path src-tauri/Cargo.toml --release` 完成（release 1m59s）。前端打包尝试遇到 Rain UI 的 clsx 运行依赖缺失，临时安装依赖后又遇到 esbuild 临时文件 Access denied，未产出可确认的安装包。
- 2026-12-04：开发版窗口通过配置中的 `icons/icon.png` 显式设置原生窗口图标，`AgentSettings` 将仅有桌面应用但缺 ACP/CLI 的智能体视为仍需安装对话通道。后端就绪与 Debug 状态改为只认可本地 ACP 或有效的固定版本 npx 回退，不再以厂商 CLI 路径冒充 ACP。下一步 cargo 检查并恢复 pnpm 依赖树。
- `WebviewWindowBuilder::icon` 首轮编译发现 Tauri 默认未启用 PNG 解码，已在 `src-tauri/Cargo.toml` 启用 `image-png`。重新执行 cargo check。
- 前端白屏根因已定位为 Rain UI 的运行时代码外部引用 `clsx` 未在应用依赖中声明，`package.json` 已新增 `clsx`。pnpm 安装仍报告仓库策略忽略 esbuild build script。下一步重试 Vite 并启动开发窗口。
- 2026-12-04：`package.json` 将 Rain UI 缺失的运行依赖 `clsx` 补为直接依赖；`node -e "import('clsx')..."` 验证模块可解析。`pnpm exec vite build` 已转换 619 个模块，但暂受 Windows esbuild/Vite 优化缓存 `Access is denied` 阻断。
- 2026-12-04：更新 `pnpm-lock.yaml` 记录 `clsx` 运行依赖；pnpm 校验输出确认锁文件通过 supply-chain policies，脚本检查仍报告仓库配置忽略 esbuild build script。
- 2026-12-04：`vite.config.ts` 将依赖预扫描入口限制为 `index.html`，避免将 `tmp/` 下 Orca 参考页面和探针页面作为应用入口；待重启开发服务验证白屏与预构建。
- 2026-12-04：`vite.config.ts` 将 Vite 缓存从 `node_modules/.vite` 移至仓库 `.cache/vite`，依赖预构建入口限制为 `index.html`；此前旧进程错误日志确认 50 个预构建文件写入 `node_modules/.vite/deps_temp_*` 均 `Access is denied`。
- 2026-12-04：`.gitignore` 忽略新 Vite 缓存目录 `.cache/`，避免构建产物进入版本控制；下一步重启开发服务观察 Vite 优化与界面渲染。
- 2026-12-04：新增 `scripts/run-vite.mjs`：Windows 启动 Vite 前将 esbuild 二进制复制到 `.cache/esbuild`（普通完整性级别），并通过 `ESBUILD_BINARY_PATH` 指向副本。已用副本直接编译探针文件成功；待接入 npm 脚本验证。
- 2026-12-04：`package.json` 的 `dev` 与 `build` 改为经 `scripts/run-vite.mjs` 启动，让 `npx tauri dev` 的 `beforeDevCommand` 自动使用可写 esbuild 副本。下一步运行开发服务和生产构建。
- 2026-12-04：`scripts/run-vite.mjs` 首次运行发现 pnpm 的 `esbuild` 入口解析保留软链接路径，二进制查找路径偏了一层；改为 `realpathSync` 解析实体路径后重试。
- 2026-12-04：`scripts/run-vite.mjs` 的二进制包位于 esbuild 包同级的虚拟依赖目录；修正源文件查找路径，避免误查找 esbuild 包内部的 `node_modules`。
- 2026-12-04：`node scripts/run-vite.mjs build` 成功，619 个模块完成转换并生成 `dist/index.html` 与产物；仅有 Tailwind ambiguous utility 和 bundle chunk size 警告。下一步用 `npx tauri dev` 验证窗口不再白屏及图标生效。
- 2026-12-04：`npx tauri dev` 经包装脚本运行成功，Vite 依赖重优化无 `Access is denied`，Rust 开发二进制完成启动；CUA 新窗口截图/无障碍树已恢复主页、导航、设置和输入框，白屏问题解决。
- 2026-12-04：`pnpm test` 31/31 通过。`npm run build` 被项目现存的 Rain UI `ButtonProps.variant` 类型不匹配挡在 `tsc --noEmit`；独立运行的 `node scripts/run-vite.mjs build` 已成功生成 production 产物。下一步做 diff/空白检查并记录图标验收。
- 2026-12-04：CUA 桌面截图确认开发版已正常显示；读取运行窗口的原生 HICON 并转图检查，确认任务栏/窗口图标已切换为新浅色棱镜图标。`git diff --check` 未发现空白错误。
- 2026-12-04：将 GPT Image 透明玻璃棱镜图拷入 `public/icon.png` 作为唯一图标母版；像素检查确认画布角落 alpha=0，32px 浅色/深色预览均可识别棱镜。
- 2026-12-04：`index.html` favicon 改为引用透明 PNG `public/icon.png`，浏览器和桌面使用同一份母版。
- 2026-12-04：移除已不再使用、带浅色底板的旧 `public/icon.svg`，避免保留会误用的旧 favicon。
- 2026-12-04：删除未被页面引用且样式过时的 `src/assets/firstlight-icon.svg`；新母版统一存放于 `public/icon.png`。
- 2026-12-04：`npx tauri icon public/icon.png` 成功重生成 Windows ICO、Tauri PNG、macOS ICNS、Android/iOS 图标全套。下一步检查 alpha、Vite 产物并重启窗口验收任务栏图标。
- 2026-12-04：验证新 PNG 生成的 Tauri 32×32、128×128、512×512 图标均保留透明角 alpha=0；`node scripts/run-vite.mjs build` 与 `cargo check --manifest-path src-tauri/Cargo.toml` 均通过。下一步重启 `npx tauri dev` 并验收原生 HICON。
- 2026-12-04：`npx tauri dev` 重启并完成 Rust 编译；CUA 窗口截图确认主界面正常，桌面截图确认任务栏显示新图标，读取原生 HICON 后确认透明玻璃棱镜已加载。
- 2026-12-04：`AgentPresence::ready()` 改为只认 ACP 入口或已声明的固定版本 npx 回退，不再把任意厂商 CLI 当成可对话；待跑 agent-catalog 测试。
- 2026-12-04：`src-tauri/src/lib.rs` 的设置状态和发送前检查改为共用 `AgentPresence::ready()`，删除重复的后端就绪算法；待 cargo 回归。
- 2026-12-04：`src-tauri/src/agent.rs` 增加 ACP 启动诊断（解析后程序、参数、来源与版本），并将 `pin_launch` 改为比较规范化后的真实可执行路径及参数，避免同一适配器因裸名/绝对路径不同被重启；待 cargo 检查。
- 2026-12-04：`crates/acp-core/src/error.rs` 为 ACP 错误新增稳定、脱敏的 `category()` 分类，区分缺入口、启动、握手、认证、会话恢复/创建、prompt、RPC 与存储故障；待 Rust 测试。
- 2026-12-04：`src-tauri/src/lib.rs` 的 Debug 握手现在先报告解析后的 ACP 实际程序、参数、启动来源和适配器版本，失败时附稳定故障类别；待 cargo check 验证。
- 2026-12-04：`src-tauri/src/lib.rs` 的消息与会话新增向后兼容的持久化请求 ID、投递状态和待发送原文字段，为去重及失败恢复草稿做准备；未运行检查。
- 2026-12-04：`src-tauri/src/lib.rs` 的发送入口按持久化 request ID 去重，prompt 受理状态落盘；发送失败恢复原草稿，并对受理状态不明的失败提示可能重复执行；未运行检查。
- 2026-12-04：`src-tauri/src/lib.rs` 收到终态错误时恢复原消息草稿，并标记投递结果不确定；成功与取消则清除待发送缓存并标记已发送；未运行检查。
- 2026-12-04：`src-tauri/src/lib.rs` 的工具事件在恢复后按持久化 `call_id` 重建映射并去重；新增恢复重放与失败草稿回归用例；未运行检查。
- 2026-12-04：`src/pages/conversation/ConversationPage.tsx` 在 invoke 失败后复用同一 request ID，避免确认结果未知时生成重复请求；同会话收到后端恢复的草稿时仅在输入框为空时回填；未运行检查。
- 2026-12-04：`src-tauri/src/lib.rs` 允许明确失败的相同 request ID 重新提交，同时仍拦截已发送或结果不明的重放；未运行检查。
- 2026-12-04：对 `src-tauri` Rust 代码运行 `cargo fmt`，格式化 ACP 诊断、消息投递状态和事件去重实现；下一步运行 cargo check 与目标 crate 测试。
- 2026-12-04：`src-tauri/src/lib.rs` 的会话恢复、模型切换与 prompt 失败文案补入稳定 ACP 故障类别，Debug 握手同时报告类别和实际启动来源/版本；待回归复跑。
- 2026-12-04：对 ACP 故障分类文案变更再次运行 `cargo fmt`；准备复跑 Rust 编译、Rust 回归与前端类型检查。
- 2026-12-04：`src-tauri/src/lib.rs` 增加启动恢复：应用崩溃后把未完成 prompt 的原文还原为草稿，按提交标记区分未提交与可能已执行，并保存迁移结果；新增重启恢复回归用例；待复测。
- 2026-12-04：对应用启动时的 pending prompt 恢复逻辑运行 `cargo fmt`；下一步复跑 FirstLight 回归并检查 diff。
- 2026-12-04：`src-tauri/src/lib.rs` 的启动恢复测试未编译，原因是测试模块漏导入 helper；已补齐导入，重跑 FirstLight 测试。
- 2026-12-04：修正测试 helper 导入后再次格式化 FirstLight Rust 源码；继续重跑 cargo test。
- 2026-12-04：Rust 验证通过：`cargo check --manifest-path src-tauri/Cargo.toml`；FirstLight 35 项、agent-catalog 16 项、acp-core 43 项测试均通过；`cargo fmt --manifest-path src-tauri/Cargo.toml --check` 通过。
- 2026-12-04：前端 `pnpm test` 31 项通过；`pnpm build` 未通过，TypeScript 报错均为项目现有 Rain UI `Button` 类型不接受 `variant` 属性，分布在多个未涉及文件，本次新增的恢复草稿代码未报类型错误。
- 2026-12-04：`git diff --check` 通过，仅有工作区 LF/CRLF 转换提示；修复范围覆盖 `src-tauri/src/lib.rs`、`src-tauri/src/agent.rs`、`crates/acp-core/src/error.rs`、`crates/agent-catalog/src/presence.rs` 与 `src/pages/conversation/ConversationPage.tsx`。
- 2026-12-05：`src/pages/conversation/ConversationPage.tsx` 扩大历史会话模型选项自愈范围：非 DeepSeek 会话缺可用模型时也会从隔离 ACP 会话刷新，并提供手动重试状态；待前端检查。
- 2026-12-05：`src/pages/conversation/pickers.tsx` 为模型选择器补充加载与重试所需接口；正在补齐无模型选项时的可见入口。
- 2026-12-05：`src/pages/conversation/pickers.tsx` 在历史会话没有模型/思考选项时显示可见的读取中或重试按钮，不再静默隐藏模型入口；待验证。
- 2026-12-05：`src/pages/conversation/pickers.tsx` 的局部类型检查发现 Rain UI 图标名应为 `refresh` 而非 `refresh-cw`，已改正；按钮 `variant` 类型报错与全项目既有问题相同。
- 2026-12-05：对 Claude 历史会话进行 CUA 验收：模型入口现可见且可打开；ACP 实际只返回一个已选模型 `deepseek-v4.1-flash`，因此没有其他可切选项。`pnpm test` 31 项通过；`git diff --check` 通过（仅有换行符转换提示）；`pnpm build` 仍受项目既有 Rain UI Button `variant` 类型错误阻塞。截图中的 CLI 错误是旧失败消息；当前 `surfaceFor()` 与 Rust 兼容解析均把旧 `cli` 会话路由为 chat。
- 2026-12-05：`design.md` 记录首条发送前显示交互模式、乐观清空并在发送失败时恢复草稿，以及新建对话 Select 与项目加号的统一外观；下一步实现对应页面状态和样式。
- 2026-12-05：`ConversationPage.tsx` 提交开始时乐观清空输入框，发送失败且编辑框仍为空时恢复草稿；待发送会话开始携带弹窗选项；继续补齐首发前的交互模式展示。
- 2026-12-05：`ConversationPage.tsx` 在待发送会话输入栏中保留 Agent 与已选交互模式，模式更改同步写回待发送选项；首条发送前即可看到「接受编辑」。
- 2026-12-05：`NewSessionDialog.tsx` 将已探测的完整 ACP 选项随新建结果交给对话页，以便首条消息前复用所选模式；待验证。
- 2026-12-05：`ConversationPage.tsx` 补齐待发送 ACP 选项类型，供首条发送前的模式选择器复用；下一步修正浮层和侧栏加号样式。
- 2026-12-05：`NewSessionDialog.tsx` 为 Rain UI Select 增加页面局部样式钩子，让触发器遵循对话框浮层色；待样式实现。
- 2026-12-05：`WorkspaceSidebar.tsx` 将项目区和工作区行两个加号按钮接入同一外观类，保持图标控件尺寸一致；待补统一状态样式。
- 2026-12-05：`sidebar.css` 统一两个加号的静止态颜色、hover、键盘焦点和动效设置，并移除工作区行加号原有的 55% 透明度差异。
- 2026-12-05：`rain.css` 将 Rain UI 的 Select 浮层菜单纳入统一 `--floating-surface`，避免下拉面板另用纯黑 popover 色。
- 2026-12-05：`conversation.css` 为新建对话 Select 定义默认、悬停、展开与键盘焦点状态，使用浮层派生底色和语义焦点环。
- 2026-12-05：`pnpm build` 首次发现 `composerMode` 的 pending 可空类型缺少保护，已改为可选读取；其余类型错误仍是 Rain UI Button `variant` 的既有全局问题。
- 2026-12-05：`ConversationPage.tsx` 补充已提交草稿标记，阻止后端暂时返回的旧 `session.draft` 在回复期间把输入框重新填回；观察到后端草稿清空或发送失败恢复时解除标记。
- 2026-12-05：`conversation.css` 将 Select 触发器背景提高为明确的局部覆盖，避免 Rain UI 默认 muted 填充压过新建对话浮层色；正用桌面窗口复验。
- 2026-12-05：`conversation.css` 将 Select 触发器覆盖改为直接匹配对话框内 Rain UI 按钮，去除依赖包装器类的选择条件；继续验证实机主题色。
- design.md 更新对话消息卡按内容收缩、思考卡限宽及新建对话 Select 使用 secondary 灰底规则；已检查现有对话页设计段落，待跑前端检查。
- execution-layout.css 将思考详情卡与 ACP 思考详情卡改为内容宽度、40rem 上限并允许窄列换行；已核对两类卡片原先由块级布局占满父列，待跑前端检查。
- conversation.css 新建对话 Select 触发器基础与聚焦底色改为输入区共用的 secondary 派生 token；此前黑色浮层底色不符合图 3，待跑前端检查。
- conversation.css 明确用户消息气泡使用 fit-content，保留正文最大宽度限制，避免短句气泡被消息列拉宽；待跑前端检查。
- DshActivity.tsx 为 Harness 活动容器加专属样式钩子，便于活动详情卡按内容收缩而不影响其他 Rain UI 卡片；待跑前端检查。
- execution-layout.css 限制 Harness 活动详情卡宽度，并使短内容按内容收缩；执行过程里的结构化差异和工具输出仍占正文列，适合代码与表格阅读。
- 本轮验证：`pnpm test` 31/31 通过；`git diff --check` 无空白错误（仅仓库既有 LF/CRLF 警告）。`pnpm exec tsc --noEmit` 仍失败于 Rain UI ButtonProps 不含 variant 的既有类型错误；CUA 窗口 PID 28920 已最小化，按授权要求未将窗口切至前台，故未完成截图验收。
- sidebar.css 在鼠标移到工作区加号时只点亮按钮，避免目录行与按钮使用相同底色而看不出悬停反馈。定向 git diff --check 通过。
- conversation.css 让短消息气泡按正文宽度收缩且右边缘与消息操作行对齐；复制和时间即使撑宽消息行也不会把气泡推离右边。定向 git diff --check 通过。
- CUA 验收开发版 FirstLight（PID 28920，窗口 3544900）：截图确认短气泡右边缘与输入区右边缘对齐；窗口级 move_cursor 只移动代理光标，未实测工作区加号真实悬停。已结束 CUA 会话。
- conversation.css 根据 Vite 实际加载的 Rain UI Select 调整选择器，改为匹配弹窗内 button[role=combobox]，四项统一使用与设置相同的灰底、悬停及焦点色。定向 git diff --check 通过。
- design.md 修正新建对话 Select 的旧配色规则，并记录真实触发按钮及悬停 token。定向 git diff --check 通过。
- CUA 在开发版 FirstLight（PID 28920，窗口 3544900）验收新建对话弹窗，四个 Select 截图实测均为 #2d2d2d，弹窗底为 #232323。已结束会话，定向 git diff --check 通过。
- NewSessionDialog.tsx 为开始对话显式使用 Rain UI secondary 灰色按钮，保留组件自带的悬停、焦点和禁用状态。定向 git diff --check 通过。
- design.md 明确新建对话弹窗的开始对话按钮使用 secondary 灰底。定向 git diff --check 通过。
- CUA 在开发版 FirstLight（PID 28920，窗口 3544900）通过工作区加号打开新建对话弹窗，确认开始对话按钮已启用，截图取色为 #2d2d2d，与 Select 一致。已结束会话。
- StatusPill.tsx 将状态文字与计时分开，计时更新不会进入状态播报区。定向 git diff --check 通过。
- ConversationPage.tsx 将本轮用时放进转圈状态条，共用显示条件。定向 git diff --check 通过。
- conversation.css 计时采用较小的次级文字，窄窗时状态文本先省略。定向 git diff --check 通过。
- design.md 记录本轮用时随运行状态条显示与消失的规则。定向 git diff --check 通过。
- node --experimental-strip-types --test tests/effects.test.mts 通过 4 项。CUA 开发版 FirstLight（PID 28920，窗口 3544900）截图确认回合结束后输入框上方没有残留计时。运行中的样式未发送新消息实测。
- ConversationThread.tsx 去掉已结束思考内容的尾部空白。定向 git diff --check 通过。
- ResponseStream.tsx 仅在显示思考纯文本时裁掉末尾空白，保留流式累积内容。定向 git diff --check 通过。
- DshActivity.tsx 对 Harness 实时思考应用同一尾部空白规则。定向 git diff --check 通过。
- Vite 对三份改动模块都返回 HTTP 200。CUA 在开发版 FirstLight（PID 28920，窗口 3544900）展开已有思考详情，截图确认正文末尾只留卡片正常内边距。实时思考和 Harness 路径未发送新消息实测。
- ConversationThread.tsx 在当前轮及已知后台任务结束前隐藏回复复制和时间。定向 git diff --check 通过。
- lib.rs 后续消息始终携带已保存的引擎会话 ID，避免内存映射丢失时静默另开。定向 git diff --check 通过。
- ConversationThread.tsx 按用户消息边界统一关闭整轮回复操作，包括出现在后台任务之前和之后的正文。定向 git diff --check 通过。
- manager.rs 优先复用活跃引擎会话，只有实际恢复时才要求恢复能力。定向 git diff --check 通过。
- claude_transcript.rs 按原生会话、工具 ID 和任务 ID 匹配 Claude 后台启动及完成通知。定向 git diff --check 通过。
- claude_transcript.rs 仅接受 UUID 形状的 Claude 原生会话 ID，复用已有转录路径解析，无新增依赖。
- lib.rs 在 Claude ACP 活跃期间观察本地转录，启动回执维持后台状态，终态按原工具行覆盖结果，并补读历史；定向 git diff --check 通过。
- claude_transcript.rs 增加后台任务回归用例，覆盖启动、无关任务通知与正确结果关联。定向 git diff --check 通过。
- design.md 记录回复操作等待回合及后台任务、Claude 转录按会话和工具匹配的规则。定向 git diff --check 通过。
- cargo check --manifest-path src-tauri/Cargo.toml --offline 通过。Claude transcript 定向单测 3/3 通过。开发版窗口 PID 29104（3938880）打开用户截图对应历史并展开 Agent 工具行，截图确认已显示原生任务结果；无障碍短文本匹配未找到，截图已人工核对。未发送新 Claude 请求验证连续两轮或实时后台流程。
- ConversationThread.tsx 将同一用户轮次的执行过程和回复片段放进一个助手消息，操作只在轮末渲染，复制完整回复。定向 git diff --check 通过。
- TurnDiffRollup.tsx 有回复时由整轮底部提供唯一复制动作，只有文件变动且整轮已经结束时保留复制文件清单。定向 git diff --check 通过。
- design.md 记录同一轮只渲染一个助手回复，完成时组尾统一复制与时间。定向 git diff --check 通过。
- 开发版 FirstLight（PID 29104，窗口 3938880）无障碍树核对用户截图中的回合：两段执行过程和两段正文同属一个助手回复，中间无复制，尾部仅一组复制及时间 01:16:00。两个改动模块均由 Vite 返回 HTTP 200。
- Claude 转录读取后台子任务名称。定向 git diff --check 通过。
- 工具记录和快照带上后台子任务名称，旧记录兼容。定向 git diff --check 通过。
- Claude 后台启动回执不作为完成结果，补读时保存子任务名称。定向 git diff --check 通过。
- Claude 后台终态仅展示终态通知的输出，启动回执不冒充结果，明确区分已停止和状态未确认。定向 git diff --check 通过。
- 前端工具类型接收后台子任务名称。定向 git diff --check 通过。
- 回复末尾直接显示后台子任务名称、状态和终态结果，保留原执行过程日志。定向 git diff --check 通过。
- design.md 规定后台子任务名称、状态和终态结果须在所属回复末尾直接可见。定向 git diff --check 通过。
- Claude 转录单测 3/3 通过。开发版 PID 6124（窗口 8266810）打开 01:12 的原对话，截图和无障碍树确认执行过程折叠时仍能直接看到子任务名称、已完成以及重新生成 demo.html 的结果。未额外发送请求验证实时状态。
- Claude 转录识别后台命令 ID，并限制输出只读取对应会话的任务文件。定向 git diff --check 通过。
- lib.rs 纳入 Claude 后台命令，回合结算前同步后台状态，活动后台阻止发送并支持 ACP 停止请求。定向 git diff --check 通过。
- API 支持发送仅后台运行时的停止请求。定向 git diff --check 通过。
- 复用 DeepSeek 顶部悬浮列表展示 Claude 子智能体和后台命令。定向 git diff --check 通过。
- 对话顶栏增加 Claude 后台任务入口。定向 git diff --check 通过。
- 为顶栏选择项提供准确的任务结果跳转目标。定向 git diff --check 通过。
- Claude 后台运行时复用输入框停止状态和转圈，顶部可查看及定位任务，停止请求等待引擎确认。定向 git diff --check 通过。
- lib.rs 比较实际展示的后台任务标题，避免观察器重复保存相同快照。定向 git diff --check 通过。
- 后台命令增加启动后仍在跑、收到终态才完成的解析回归用例。定向 git diff --check 通过。
- 记录 Claude 子智能体和后台命令共用顶栏入口，任务结束前保留停止且隐藏所属回复操作。
- Claude 转录回归 4/4 通过。实际 15 秒命令的通知为 completed，任务输出为 1 且退出码 0。开发版 PID 3880（窗口 7804622）最小化，后台截图/点击均被拒绝；未切前台，未实测运行中停止和顶部列表交互。
- Claude 命令退出码从输出末行拆成结构化元数据，保留标准输出并加回归测试。定向 git diff --check 通过。
- 工具存储与快照传递后台命令或子智能体类别并兼容历史。定向 git diff --check 通过。
- 原生任务类型与退出码随转录回读更新，包含旧历史。定向 git diff --check 通过。
- 前端类型明确区分子智能体与后台命令。定向 git diff --check 通过。
- 构建顶栏列表时保留任务类型。定向 git diff --check 通过。
- 顶栏列表的命令入口使用终端图标。定向 git diff --check 通过。
- 对话顶部独立显示子智能体和后台命令两个列表。定向 git diff --check 通过。
- 两个任务入口共用顶栏中间容器，保持对齐。定向 git diff --check 通过。
- 命令结果用终端图标和等宽输出，非零退出码在状态区显示，子智能体继续显示 Markdown 结果。定向 git diff --check 通过。
- 移植 Orca 的任务行与可展开命令输出，沿用 Rain UI 图标和主题。定向 git diff --check 通过。
- 从顶部选任务时自动展开命令结果。定向 git diff --check 通过。
- design.md 记录 Orca 紧凑行、命令输出默认折叠、两类顶栏列表和许可。
- docs/orca-license.txt 保留 Orca 原始 MIT 许可，SHA256 与本地参考副本相同。
- 放宽列表状态文案回调的返回值到任意本地化字符串。定向 git diff --check 通过。
- 兼容未含后台任务 ID 的旧快照。定向 git diff --check 通过。
- Rust 定向测试 5/5 通过，包含 stdout 与退出码分离。目标前端文件类型检查仅剩既有 Rain UI Button variant 类型错误。开发版 PID 29436（窗口 28311774）最小化，后台截图不可用。
- Rust 仅从已关联 Claude 原生父会话读取对应子智能体日志，将任务、回复、思考、工具调用和结果投影成标准对话消息。
- 增加 Claude 只读子会话 IPC，只允许按当前父会话中已记录的子智能体调用读取。
- 复用顶部悬浮窗，后台命令点选后在原悬浮窗打开详情。定向 git diff --check 通过。
- 顶栏的子智能体选中态和后台命令详情分流。定向 git diff --check 通过。
- 命令详情悬浮窗随可用宽度收缩。定向 git diff --check 通过。
- Claude 子智能体复用父对话面包屑、滚动和只读输入布局，运行中轮询日志。定向 git diff --check 通过。
- 悬浮窗显示后台命令、状态、退出信息和实际输出。定向 git diff --check 通过。
- 从 Claude 原生后台命令回执声明的已校验任务文件读取实时输出。定向 git diff --check 通过。
- 后台任务观察器发布运行中的命令输出，等待终态通知确认结束。定向 git diff --check 通过。
- 命令悬浮窗同步显示运行过程输出。定向 git diff --check 通过。

- 额度任务开始前提交当前工作区：`691880b`；`npm test` 31 项通过，`npm run build` 因本地 Rain UI 类型版本不匹配失败。已读 Orca 的 Codex RPC 和 Claude OAuth 额度实现；首次接入两家，只读当前账号，不复用 Orca 会话或复制上游代码。
- 新增 `agent_usage.rs`：Codex App Server 与 Claude 本地订阅登录查询、窗口归一化；`rustfmt --edition 2021` 通过。
- 修改 Cargo.toml：声明 HTTP 重定向控制和 tokio 文件/流 I/O，cargo metadata 返回 0。
- 修改 lib.rs：额度命令注册；`rg -n agent_usage` 命中模块和命令。
- 补齐 `agent_usage.rs` 的 Rust 2021 Future 导入，rustfmt 通过；首次 cargo test 报 E0405，已修正并重跑。
- 新增 AgentUsage.tsx：后台刷新、简要额度、详情和本地预览；TypeScript TSX 语法诊断为空。
- 新增 agent-usage.css：胶囊、可移入的详情浮层及语义色；PostCSS 解析通过。
- DesktopChrome.tsx 将额度胶囊放到齿轮上方；rg 命中改动。
- desktop.css 将额度和齿轮一起对齐底部；rg 命中改动。
- DebugPanel.tsx 增加额度预览动作；rg 命中改动。
- App.tsx 串联 Debug 和导航预览；rg 命中改动。
- 修正 App.tsx 的预览绑定，`rg` 命中状态、事件及参数。
- 修正 DebugPanel.tsx 的预览绑定，`rg` 命中属性、类型和动作。
- 修正 DesktopChrome.tsx 胶囊与设置的导航绑定；`rg` 命中导入、属性和组件。
- 调整 AgentUsage.tsx 焦点离开判断，键盘可以进入滚动区；`rg` 确认只在组合容器处理 blur。
- design.md 记录额度胶囊的摘要口径、键盘、缺失状态和 Debug 行为；`rg` 命中。Cargo.lock 仅新增 FirstLight 对已锁定 reqwest 0.12 的直接依赖，额度 Rust 测试 2 项通过。
- package.json / pnpm-lock.yaml 增加 Rain UI 对外类型所需的 class-variance-authority。pnpm 离线安装加包成功，但提示项目未批准 esbuild 安装脚本；TypeScript 按钮类型错误已消失，剩余 AgentSettings.tsx 的旧 CLI 分支报 TS2367。
- AgentSettings.tsx 删除只允许 ACP chat 后不可达的 CLI 分支，`npm run build` 通过（621 模块，只有 Tailwind 和包体警告）。
- Windows CUA 后台验收开发构建（PID 34276，窗口 1839644）：胶囊在设置上方；Debug 示例显示 5 小时、7 天、Sonnet 及重置时间，后台点按可退出示例。截图核对周用量 65%（UIA 未返回该数字文本）。实时查询 Codex 返回读取失败，Claude 返回未使用订阅登录；现场无实时数值，实体悬停和键盘未独立回放。已 end_session。
- 最终验证：前端 `npm test` 31 通过，Rust `cargo test --manifest-path src-tauri/Cargo.toml --lib --offline` 40 通过，`npm run build` 和 `cargo build --manifest-path src-tauri/Cargo.toml --features custom-protocol --offline` 均通过。
- agent_usage.rs：用厂商账号状态区分未登录、API 或查询失败；新增按需查询 DeepSeek 官方 API 余额。定向 Rust 测试退出码 0。
- usagePreferences.ts：默认两家、保留全关、过滤未知及重复项目，Node 3 个断言通过。
- AgentUsage.tsx 按选择查询和渲染，显示完整状态及多币种余额；TSX 语法诊断 0。
- App.tsx 接入额度选择和持久化，rg 命中两处消费者及保存逻辑。
- DesktopChrome.tsx 向胶囊传递选择，rg 命中类型与属性。
- SettingsPage.tsx 新增可搜索的智能体额度分类和 Rain UI 开关；rg 命中标题和开关事件。
- agent-usage.css 胶囊两端留白 10px、统一中心、相邻项目之间加入 12px 短线；PostCSS 解析通过。
- agent_usage.rs：仅当 Claude 确认使用 claude.ai 账号时才读取本地订阅凭据，避免误读旧账号；rustfmt 检查通过。
- design.md 更新状态口径、显示设置和留白规范；rg 命中。
- 上一条 rustfmt 首次实际报告 match 换行差异；已运行 rustfmt 并再次 --check，退出 0。
- 本轮验证：npm test 31/31，cargo test --lib --offline 42/42，npm run build、桌面 custom-protocol 构建和 git diff --check 通过。Windows CUA 后台验收 PID 18364、窗口 792038：进入额度设置切换三家后恢复默认，Debug 示例截图确认图标与百分比居中、分隔线及两端留白；已结束会话。未核验有效 API Key 的实时余额。
- agent_usage.rs 按厂商认证状态识别接入方式并查询自定义 GET 余额，定向 Rust 测试退出码 0。
- usagePreferences.ts 新增接口配置持久化、公共类型、校验和金额显示；Node 断言退出 0。
- AgentUsage.tsx 轮询使用已保存配置并在配置变化后重查；rg 命中命令参数和效果依赖。
- DesktopChrome.tsx 传入额度接口配置；rg 命中类型和组件。
- 修正公共金额字符串和 AgentUsage 导入；金额断言通过。
- AgentUsageSettings.tsx 新增单行品牌、悬停/键盘展开及 API 表单；TSX 语法诊断 0。
- App.tsx 保存接口并连接设置和胶囊；SettingsPage.tsx 去掉独立分类；AgentSettings.tsx 底部挂载额度；DebugPanel.tsx 新增无请求、不可写入的额度表单预览。rg 命中四处接线。
- AgentUsageSettings.tsx 预览自动滚到底部示例；rg 确认真实页面不触发自动滚动。
- agent_usage.rs 本机自定义接口绕开代理，新增真实本机 HTTP GET 集成测试；全量 Rust 测试退出 0。
- design.md 更新额度组位置、展开方式、接口约定和鉴权限制；rg 命中。
- AgentSettings.tsx 等异步智能体目录填充后重新对齐 Debug 预览，前端构建退出 0。
- 最终检查：npm test 31/31，Rust 45/45（包括本机 HTTP GET、JSON Pointer 和鉴权模式），前端与 desktop custom-protocol 构建通过。Windows CUA PID 5360 / 窗口 922426 使用后台 UIA 从 Debug 打开「额度接口设置」，确认内嵌示例、API 接入与保存表单；截图发现首次目录异步填充影响滚动，修正后前端构建通过，未再回放实际鼠标悬停和滚动。已结束 CUA 会话。
- AgentUsageSettings.tsx 改为点按/键盘展开，移除标题示例后缀，复用上方智能体的行高和内边距，Switch 独立；TSX 诊断 0。
- settings.css 让 Switch 所在的整行共用已有悬停底色；PostCSS 解析通过。
- AgentUsage.tsx 左栏改为独立厂商触发器，显示当前厂商且移除浮窗示例字样；TSX 诊断 0。
- agent-usage.css 改为单项高亮，保留分隔和顶部底部留白，增加指针从胶囊进入浮窗的连续命中区域；PostCSS 解析通过。
- design.md 更新设置行点击才展开、整行高亮和胶囊分厂商联动；rg 命中。
- Windows CUA 发现开关的读屏名称错误地包含字面量，已改为拼接真实厂商名称，rg 确认。
- AgentUsage.tsx 按当前按钮的垂直中心定位浮层，仅在窗口边缘限位；rg 命中锚点、尺寸监听和定位。
- agent-usage.css 浮窗位于胶囊右侧，取消整颗胶囊的底部定位；PostCSS 解析通过。
- design.md 记录浮窗以当前按钮右侧居中和窗口边缘限位；rg 命中。
- AgentUsage.tsx 显式按接入方式区分：账号仅显示周期额度，API 仅显示余额；rg 命中两个分支。
- AgentUsageSettings.tsx 内嵌详情同样只显示对应类型的数据；rg 命中分支。
- design.md 补记账号与 API 的数据展示互斥；rg 命中。
- 本轮验证：前端构建、npm test 31/31、git diff --check 通过；锚点版桌面构建通过。Windows CUA PID 8676 / 窗口 4592764 验证设置行点按收起、再次展开；PID 30292 / 窗口 1579532 保存单厂商锚点截图，后台未回放实体鼠标悬停。会话已结束。
- AgentUsageSettings.tsx 将币种改成可搜索的 Rain UI Select，保留旧值；Node 确认运行时提供 CNY、USD。
- StartupUpdates.tsx 收起态入口无底色，5 秒未点自动隐藏，靠近右下角或键盘聚焦唤回；rg 确认计时及唤回路径。
- desktop.css 更新入口悬停保持透明，超时隐藏但保留热区和键盘访问；PostCSS 解析通过。
- design.md 记录更新入口 5 秒隐藏、重新唤回及币种 Select；rg 命中。
- AgentUsageSettings.tsx 币种 Select 仅提供人民币和美元，旧配置不自动换币；保存时要求二选一。前端构建退出 0。
- design.md 更新人民币 / 美元限制，rg 命中。
- 币种最终版 npm run build、npm test 31/31 与 git diff --check 通过。Windows CUA PID 41552 / 窗口 1180146 验证更新面板收起后出现入口；随后目标窗口处于最小化，未取得 5 秒后的截图，也未切前台。已结束会话。
- desktop.css 将右下角下载入口改为输入区选择器同款底色、内高光及 hover token，不改 5 秒定时；PostCSS 通过。
- design.md 记录下载入口与输入区选择器共用底色；rg 命中。
- 前端构建及 git diff --check 通过。本轮使用标准 FirstLight 二进制构建路径，不另建临时验收 exe。
- 标准桌面构建未完成：Windows 无法替换 target/debug/firstlight.exe（os error 5）；未再创建临时 exe，未做桌面截图验收。
- StartupUpdates.tsx 将 5 秒计时改到展开的更新浮窗，浮窗交互重计时，超时只收起列表；rg 确认原入口计时已移除。
- desktop.css 移除更新图标自动隐藏样式，保留同款灰底；PostCSS 通过。
- design.md 修正自动收起目标与用户交互口径；rg 命中。
- 前端构建、npm test 31/31、git diff --check 通过。标准调试 EXE 正在运行；未关闭用户窗口、未新建临时 EXE，未回放桌面 5 秒计时。
- StartupUpdates.tsx 展开时监听窗口内外部点击，只收起悬浮窗，不拦截外部按钮事件；TypeScript 检查退出 0。
- design.md 记录点击外部立即收起；rg 命中。
- SSH 调研已核对 core-libs da26bdd、remote-core/russh_runtime、FirstLight ACP 启动和插件需求，新增 docs/ssh-execution-plugin-design.md；章节与空白检查完成，仅方案，未改运行代码或连接远端。
- Cargo.toml 直接引用同级 core-libs 的 remote-core，不复制 russh 实现。定向 git diff --check 通过。
- Cargo.toml 初次解析因两套 libsqlite3-sys 冲突，FirstLight 对齐共享库的 rusqlite 0.32，仅会话存储消费该依赖。
- 为 SSH 主机清单提供按发行通道隔离的设置路径。定向 git diff --check 通过。
- 注册 SSH 设置读取、保存和 russh 测试入口。定向 git diff --check 通过。
- 设置的开发环境分组新增 SSH 入口。定向 git diff --check 通过。
- ssh_settings.rs 保存共享连接配置并用 russh 执行真实验证；强制 known_hosts 校验，密码仅用于本次连接。rustfmt --check 通过。
- SshSettings.tsx 支持多主机添加、编辑、移除、保存和 russh 测试，采用 Rain UI 与 Sonner。定向 git diff --check 通过。
- design.md 记录公共 SSH 设置、remote-core、known_hosts 与凭据约定；Cargo.lock 锁定共享依赖，定向 diff 检查通过。npm run build 完成 624 个模块。
- SSH 集成验证：Rust 全量 45/45（含会话存储重开），前端生产构建成功，git diff --check 通过；已启动 tauri dev 供设置入口验收。
- CUA 开发版 PID 30904、窗口 7672616 后台核对设置 SSH 入口、添加主机表单和空表单测试按钮禁用，撤销未保存草稿并结束会话。未连接真实 SSH 主机。先完成独立提交 636a7cb，SSH 草案留待讨论。
- 已核对本机 Orca 的 worktree、普通会话、Bot、群组与退出托管源码。新增 docs/bot-conversation-worktree-requirements.md，覆盖三类 SSH、六阶段与验收；章节与空白检查通过，新增文件 diff 无空白诊断。
- SSH 历史草案指向已确认的新方案；相对链接目标与草案空白检查通过。下一步从本机 worktree 与既有对话回归做起。
- 总需求置顶待开发清单，首项补 ACP 斜杠指令的加载、续接、隔离、输入、Debug 和验收。合并 SSH 历史草案的传输和配置约束。章节和空白检查通过。
- 对话调度测试流程改为持续回归，调整总需求链接并保留首版双窗口、回执丢失和历史同步验收；定向 diff 检查通过。
- 插件需求改为引用当前开发总需求；定向 diff 检查通过。
- 删除 docs/conversation-dispatch-requirements-20261204.md。已落地调度规则并回归，总需求保留约束及独立测试流程；已验证 docs 内无引用。
- 删除 docs/ssh-execution-plugin-design.md。三场景与传输要求已合并到总需求，旧插件定位已被替代；已验证 docs 内无引用。
- 删除对话页首版需求。首版对话进入维护，关键回归用例并入持续测试；旧调度需求同步删除后已验证 docs 内无引用。
- 置顶下一步改为智能体斜杠指令，保留额度专项待验收。更新文档中 7 个本地 Markdown 链接、定向 diff 与新增文档空白检查通过。

### 智能体 `/` 指令（待开发清单第 1 项）

- ACP 层：transport.rs 在会话条目缓存 `available_commands_update` 原文；manager.rs 新增 `declared_commands`、`session_commands`、`wait_for_commands`，新建与续接先置 `None`，`register_session` 回填；map.rs 把指令映射为 `{ name, description, needsInput, inputHint }`，名字不带前导 `/`，`inputHint` 取自 `UnstructuredCommandInput.hint`。
- mock-acp-agent.rs 新增 `MOCK_ACP_COMMANDS`（`default`、`none`、`empty`、`replace`、`clear`），`default` 在 `session/new` 响应后 20 ms 推清单，`replace` 在 `session/prompt` 响应前推替换清单，用于复现通知晚于响应、整体替换与清空。
- 验证：在 `crates` 目录跑 `cargo test -p acp-core`，`running 37 tests` / `test result: ok. 37 passed`，`tests\integration.rs` `running 10 tests` / `test result: ok. 10 passed; 0 failed`（含超时、空清单、替换、A→B→A 隔离、迟到通知不覆盖新选择）。
- Tauri 层：Session/SessionDto 增 `commands`、`commands_loading`、`commands_error`；`Model.command_catalogs` 按 `engine_id|workspace` 复用预取；`apply_event` 的 `AcpSessionEvent::Commands` 整份替换；新增 `#[tauri::command] session_commands(engine_id, workspace, conversation_id, force_refresh)`；ACP 复用路径在 `submit_turn` 里按 `declared_commands` 回填。`cargo check` 输出 `Finished dev profile ... in 1.75s`。
- 前端：types.ts 增 `SlashCommand`、`CommandState` 与 5 种 `commandPreview`；api.ts 暴露 `sessionCommands`；新增 SlashCommands.tsx（`slashQuery` `/^\/([^\s/]*)$/`、三级排序过滤、`slashInsertion`、`listbox` 菜单）；Composer.tsx 接菜单与键鼠；ConversationPage.tsx 以会话快照优先、非陈旧请求号丢过期响应、300 ms 去抖读取；DebugPanel.tsx 增「斜杠指令清单 / 斜杠读取中 / 斜杠空清单 / 斜杠读取失败 / 斜杠未声明」五种预览。
- 验证：`& node_modules\.bin\tsc.cmd --noEmit` 退出 0；`& pnpm build` 输出 `✓ built in 3.43s`（`dist/assets/index-X_YRaRW5.js 1,440.15 kB │ gzip: 468.26 kB`）。
- 桌面实测（cua-driver，开发版 PID 10628、窗口 7475800，会话 `firstlight-slash`）：Claude Code 新会话清单 100 条，既有会话 96 条（`/compact`、`/code-review`、`/cua-driver`、`/cua-sandboxes` 等带参数提示）；输入 `/` 打开菜单，标题显示 `匹配「c」` 与 `已匹配 / 总数`，首项高亮可见；`/cu` 过滤为 `匹配「cu」`，Esc 关闭且草稿保留为 `/cu`，再输入一个字重新打开；`/cua` 命中 6/96，Enter 回填为 `/cua-driver` 并同时关闭菜单（避免下一次 Enter 二次选中）。
- 桌面实测非触发用例：`cd /usr/bin`、`/usr/bin`、`/照片/2026`、`你好世界`、空草稿均不打开菜单。手写未申报的 `/plugin` 仍经常规 prompt 发送一次并收到回复。读取失败态在 Claude 侧余额 403 期间出现，显示原因、「仍可直接输入并发送」与重试按钮。
- 视觉修正：表头增加下内边距并禁止收缩、页脚禁止收缩，`.composer-slash-list` 关闭横向滚动并改用细滚动条，页脚箭头字形改文字「方向键选择」。
- 本轮未验证，留待下一轮：↑↓ 在真机的连续高亮移动（cua-driver 后台 PostMessage 把单次 `down` 投成选中，属驱动投递问题，代码路径未复现异常）；真实中文输入法组合态（本轮只用文本注入验证 `你好世界` 不触发）；Codex 与 DeepSeek Harness 的实际清单（未取到）；Debug 五态预览逐个点击；快速 A↔B 引擎切换的隔离。以上除真实中文输入法组合态外已在下文补验。
- 验收期间发现 FirstLight 的 WebView2 渲染进程涨到 4.9 GB（整组 6.8 GB、CPU 7.1%），关闭开发实例后整机 WebView2 合计从 7837 MB 回落到 2057 MB。疑似 CUA 反复整树快照放大 Chromium 无障碍树，未定位到应用自身泄漏；后续桌面验收改为按需读取局部元素，不再连续整树快照。
- 复验智能体斜杠指令：ACP 单测 37/37、集成 10/10、Tauri cargo check、pnpm build 与 diff 检查通过。用真实适配器对默认开发工作区分别执行 initialize 和 session/new，未发送 prompt。Claude Code 0.114.0 下发 100 条，Codex ACP 2.13.0 下发 134 条，DeepSeek Harness 建会话成功、14 秒内未下发。CUA 后台定位并打开新建对话、进入输入区，消息文本投递被 Tauri 后台路由拒绝，完整桌面交互待验收。已结束 CUA 会话并关闭验收实例。静态审核未通过：预热未复用、冷恢复清单错用、早到通知丢弃、Debug 预览侵入真实草稿，另有键盘与状态问题。
- 静态审核的四条问题已逐条落地并真机复验（cua-driver 后台，开发版 PID 37732、窗口 2297134，会话 `firstlight-slash2`）：早到通知改由 `hold_early_notification` / `flush_early_notifications` 暂存后回放；冷恢复的清单只写前端、不写快照；每次读取按 `engine_id|workspace` 单独记请求号；Debug 预览跑在 `previewDraft` 沙盒里，Enter 与提交被拦，真实草稿不动。
- Debug 五态逐个点击通过：读取失败（`读取指令失败` + 原因 + 「仍可直接输入并发送。」+ 重试，点重试只有 `预览不重试` 提示、不发引擎请求）、未声明（`这个智能体没有声明 / 指令`）、空清单（`引擎当前没有可用指令`）、读取中（`正在读取这个智能体的指令…`）、清单（4 条示例，✕ 可关）。切换预览标识会重置示例草稿：在读取失败预览里注入 `hel`（标题 `匹配「hel」`）后切到清单预览，标题回到 `可用指令`、输入区回到 `/`。
- 修掉预览里 ✕ 关不掉菜单：`onDismiss` 原先写 `dismissed="/"`，而预览态不看 `dismissed`，改为 `onDismiss={closeMenu}`。
- 修掉错误态表头徽标错用：`state.commands` 为空时一律显示 `未声明`，DeepSeek 探测报错时会同时出现「未声明」和「读取指令失败」；改为 `state.error ? "读取失败"`。热更新后复验表头显示 `读取失败`。
- ↑↓ 高亮与自动滚动真机通过：清单 100 条时连按 8 次 `down`，高亮向下移动、列表自动跟随（截图里首行已滚到 `/cua-sandboxes`、活动项是 `/lark-base`）。上一轮记的「PostMessage 把单次 down 投成选中」不成立，批量投递即可复现连续移动。`hel` 过滤成 `匹配「hel」`、Esc 关闭并保留草稿、退格清空后菜单关闭。
- 引擎清单与切换隔离：Claude Code 显示 `可用指令 100 / 100`；Codex 显示 `98 / 98`（本轮 2.13.0 实测，与上一轮记的 134 条不一致，以本次观测的 98 为准）。Claude 还在 `读取中` 时立刻切到 Codex，Codex 当场出 `98 / 98`，十余秒后仍是 `98 / 98`（Claude 的迟到结果没有覆盖），再切回 Claude 恢复 `100 / 100`。
- DeepSeek Harness（本机 `codeArts-ds`）：首次探测 9 秒后报 `无效的引擎档案 dsh: 无法替换旧 DSH 模型 overlay: 系统找不到指定的文件。 (os error 2) (故障类别: invalid_profile)`；点重试重新读引擎，10 秒后落到 `未声明`。所以该智能体不是「迟迟不下发」，而是先报错、重试后确认不声明。
- 本轮检查：`npm run build` `✓ built in 4.63s`（仍有既有 >500 kB chunk 提示）、`npm test` 31/31、`cargo test --manifest-path src-tauri\Cargo.toml --lib` 46/46、`git diff --check` 退出 0。
- 仍未验证：真实中文输入法组合态（只做过文本注入，没有走 `compositionstart` / `compositionend`）；已登录的 Codex / Claude 订阅账号额度与真实第三方余额接口。
- Codex 额度根因已复现并修复：app-server initialize 后必须先发 initialized 通知，再请求 account/read 与 account/rateLimits/read；首发查询因缺少此握手超时，统一显示无法查询。实测当前登录账号返回 chatgpt、Plus、5 小时 1%、7 天 83%。agent_usage 定向测试 7/7 通过，新增 chatgptAuthTokens 识别测试后待复跑；cargo fmt 全仓检查仍报告其他既有文件格式差异。
- 首发复用预热会话真机通过：点「开始对话」预热出的 DSH 会话 `2fe0ae67-5c38-4b74-b1c4-61012eadc048`（`~\.dsh\storages\session_projcache` 里 cwd 为 `~\.fl\dev\workspaces\default`）就是会话「只回复 OK」的 `acp_session_id`；发出首条「只回复 OK」之后 `~\.dsh\sessions\--C-Users-95233-.fl-dev-workspaces-default--` 仍是空目录（没有第二条 ACP 会话），该 projcache 里出现「只回复 OK」原文。代码对应 `EngineManager::adopt_session` 与集成测试 `adopted_warm_session_is_reused_by_the_conversation`、`adopt_is_refused_after_the_engine_restarts`。
- 重启后续接原会话真机通过：整包重启（`npm run tauri dev`，进程 39008、窗口 1246852）后逐条打开旧对话，`~\.fl\dev\sessions\conversations.sqlite3` 里的 `acp_session_id` 全部保持原值——「只回复 OK」仍是 `2fe0ae67…`（打开时 projcache 被 `session/load` 重写）、`/cua-spaces` 仍是 `2a59500c…`、`/zzz-undeclared-probe` 仍是 `bf3de17d…`；`~\.dsh\sessions\…workspaces-default--` 与 `~\.claude\projects\C--Users-95233--fl-dev-workspaces-default` 都没有新增会话文件。
- 清单按会话隔离真机通过：`/cua-spaces` 与 `/zzz-undeclared-probe` 同为 Claude Code、同一目录，菜单分别显示 96 条与 100 条，各自等于存储里该会话自己的 `commands` 快照；没有再出现同一个 `engine_id|workspace` 缓存被两条对话共用。
- 等待超时语义真机通过：DSH 对话里输入 `/`，表头「可用指令」右侧徽标是 `等待超时`，正文为 `还没等到指令清单` / `引擎没在等待时间内推送清单，这不等于它没有 / 指令。` / `仍可直接输入并发送。` 并带「重试」；存储里该会话 `commands` 仍是 `None`，没有把超时写成空清单。
- Debug `斜杠等待超时` 预览通过：顶部 Debug →「斜杠等待超时」用同一套组件渲染 `等待超时` 徽标、`还没等到指令清单` 与「重试」，另加一行预览说明；预览态点「发送」不发引擎请求（存储里消息数仍为 1、`acp_session_id` 未变）。
- 本轮检查：`cargo test --manifest-path src-tauri\Cargo.toml --lib` 46/46、`cargo test -p acp-core` 13/13、`npm test` 31/31、`git diff --check` 退出 0。
- 本轮仍未验证：真实中文输入法组合态；DeepSeek Harness 与 Claude 账户余额不足（`Insufficient Balance` / `API Error: 403 insufficient balance`），没有拿到真实模型回复，「等待窗口内是否真的不下发清单」仍只有超时观测。
- ConversationPage.tsx 按对话 ID 隔离指令读取，打开已有缓存的会话仍刷新，移除同目录清单兜底。定向 diff 检查通过。
- lib.rs 为已有对话串行化恢复与发送，菜单恢复失败保留原会话 ID，空闲恢复后持续消费指令与断线事件。定向 diff 检查通过。
- ConversationPage.tsx 在收到该对话自己的清单后，清除前端旧读取错误的显示。定向 diff 检查通过。
- lib.rs 让后到的读取结果保留等待期间收到的指令推送。定向 diff 检查通过。
- lib.rs 添加较晚读取不能覆盖新推送、超时保留和空清单清除两项回归测试。定向 diff 检查通过。
- 四项指令问题修复检查：Tauri 48/48（含迟到读取和空清单）、ACP 集成 13/13、前端 31/31，修正旧 DTO 可缺省 commands 的类型后生产构建通过。PLAN.md 的下一步更新为新版桌面复验，尚未在三个真实引擎上重跑。
- 新版真机复验 PID 240 / 窗口 853886，CUA 后台局部控件：两条 Claude 同目录旧对话各显示 100 条，旧 ID 保留；Codex 新对话首发前 134 条，旧对话 session/load 返回 no rollout found，原 ID 保留，切回旧对话未显示新对话清单；DSH 旧对话等待超时，原 ID 保留。只读 SQLite 核对共 7 条对话，未发送消息。已结束 CUA 会话。空闲主动更新、能力明确不支持恢复、真实中文 IME 尚待对应场景复验。
