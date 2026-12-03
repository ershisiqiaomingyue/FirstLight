# FirstLight 工作计划

下一步：协议层已实证「选智能体 → 发消息 → 收流 → 切模型」（claude 走 `model=opus`，见进度末尾），接下来在桌面端窗口里把同一条链路点一遍（`npm run dev:desktop`：选智能体、发消息、收流、切模型与思考强度、重开一个会话确认档位被记住），结果记进 PLAN.md；再按 acp 分支三选一的结论决定 terminal-core 是否拉进 CLI 通道。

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
