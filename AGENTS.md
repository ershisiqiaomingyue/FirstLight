# FirstLight 协作规则

- 使用简体中文沟通。代码、命令、路径、错误和专有名词保留原文。
- 修改前读取 [PLAN.md](PLAN.md) 的下一步及相关源码。每个文件改完后运行对应检查，将实际结果记入 PLAN.md。汇报时说明改动和验证。
- 前端改动先读 [design.md](design.md)。通用组件和图标优先从 `rain-ui` 导入，组件组合和产品交互放在 FirstLight。
- 页面代码放在 `src/pages/<页面名>/`。页面专属组件、样式、类型和调用接口就近放置。跨页面的菜单、导航和窗口框架放在 `src/shell/`，`src/App.tsx` 负责组装和页面切换。
- 对照 Orca 时，源码在本机 `D:\workspace\tmp\orca-main`（放在仓库外，避免 Vite 递归监听整棵树导致整页刷新）。参考提交、入口文件和素材许可记在 [design.md](design.md)。
- Rain UI 缺少通用组件时，优先查 shadcn/ui 对应的组件与组合方式，评估补入 Rain UI。有 shadcn 技能时结合 Rain UI 自己的 `components.json` 使用，按当前实际依赖和接口落地。[官方技能](https://ui.shadcn.com/docs/skills)
- 主题颜色优先使用 Rain UI 的语义 token。FirstLight 专属状态在 `src/styles/rain.css` 集中定义派生 token，组件通过变量或语义类消费。
- 改交互样式时检查默认、hover、键盘焦点和禁用状态。涉及发送或停止时也检查正文、运行以及系统减少动态效果设置。

## UI/UX 设计

### 项目基础

- FirstLight 的常规图标使用 Rain UI 的 `AppIcon`。按钮、文本框、对话框、菜单、选择器、悬浮层和通知先查 Rain UI 已导出的控件。通用能力缺口按前文的 shadcn/ui 上游流程处理。
- 页面布局、颜色与交互状态以 [design.md](design.md) 和项目主题 token 为准。设计技能用于解决任务中的设计问题，其建议通过现有组件和 token 落地。全局主题调整先写入设计规范。
- 操作成功、失败和普通提示统一走应用级 Sonner，在标题栏下方居中显示胶囊。版本更新发现统一进入右下角更新列表，FirstLight 在上，智能体按设置目录顺序排在下方。
- 弹窗、菜单、悬浮提示和更新面板使用由对话输入区派生的统一浮层底色 `--floating-surface`，避免另设深浅色值。
- 更新进度统一用圆形进度条 `AnimatedCircularProgressBar`（`src/components/ui/animated-circular-progress-bar.tsx`），不再使用横条进度条或与它并存的进度样式。右下角更新列表与设置页的更新共用这个组件，阶段百分比统一从 `src/shell/updatePhases.ts` 取，不要各写一套。
- 更新列表一行只排两行字：第一行名称（前面带厂商品牌标 `AgentIcon`），第二行「本地 x → 远程 y」。进度环和安装/暂停/继续按钮在右侧，不再额外加一行状态文案；需要播报的状态放进 `sr-only` 的 `role="status"`。远程不比本地新时不画箭头，只写「本地 x」。
- 只有 CLI 包在应用内更新，桌面应用一律不代为升级：探测到桌面目录的条目只提示「在应用内更新」，用户自己走它自己的升级流程。判定只写在 `src/shell/updateEligibility.ts`，设置页和右下角列表都用它；后端 `agent_packages::updating_cli_only` 用同一规则兜底。新增能更新的入口不要再写一遍判断。
- 结构化对话的调度由智能体目录统一决定，用户只选择智能体。优先使用目录声明的 ACP 适配器，本机入口缺失时仅按预设版本使用其 `npx -y` 回退。厂商 CLI 和桌面应用仍可独立安装、更新和展示状态，不作为结构化对话的隐式启动入口。旧会话中的 `chat`、`app`、`cli` 字段继续读取，并统一路由到 ACP 对话。入口可用性和拒绝原因由后端统一解析，设置、发送和 Debug 共用结果。
- 更新按安装通道并行：npm 一条队列、WinGet 一条队列，两条同时跑，同一条通道内串行。选择逻辑在 `src/shell/updateQueue.ts`，不要改成全局单队列，也不要在同一通道里同时起两条安装。
- 关闭或收起浮层后，只有键盘操作才把焦点送回触发入口（用 `:focus-visible` 判断）。Rain UI 的 `Tooltip` 在 `onFocus` 时也会弹出，鼠标关闭后程序化聚焦带气泡的图标按钮，会让气泡一直挂在画面上。
- 新增依赖事件才能出现的通知、弹窗、表单或临时状态时，同步在顶部 Debug 提供可重复触发的预览入口。预览复用正式组件与布局，使用本地示例数据，不发送引擎请求、不安装更新、不修改用户数据。

### 按设计问题选技能

| 设计任务 | 调用 |
|---|---|
| 当前对话页需要精修层级、密度、留白或控件一致性 | 使用本机 `unslop`。先看页面实际效果，再调整相关布局、样式或文案 |
| 新页面缺少布局或视觉方向 | 使用 `design-taste-frontend`（Taste Skill）探索版式、视觉层级和参考。把适合桌面应用的方案落实到 FirstLight 的控件与 token。[上游](https://github.com/Leonxlnx/taste-skill) |
| 需要专项审阅可读性、状态一致性或可访问性 | 使用 `impeccable`，围绕真实页面做设计审阅。日常小改按 design.md 验收。[上游](https://github.com/pbakaus/impeccable) |
| 调整对话页现有光效、思考指示或状态动效 | 使用本机 `libraries-dev`，先读对应参考，按会话状态和系统减少动态效果设置接入 |

每次选择能解决当前问题的技能，先读它的 `SKILL.md`。技能不可用时，按项目规范和现有工具完成设计。桌面界面改动按下文用 CUA 验收，纯网页改动用浏览器工具验收。重点验证改动涉及的交互状态、键盘操作和布局，并把结果记入 PLAN.md。

## CUA 后台调试 Windows 窗口

本机 FirstLight 桌面验收使用 `cua-driver`，在当前 Windows 登录会话中按窗口调试。先读本机 `cua-driver` 技能，遇到参数差异以 `cua-driver describe <工具名>` 的结果为准。

1. 运行 `cua-driver status`，再用 `list_windows` 按 `FirstLight` 过滤。打开了开发版和安装版时，用 `Get-Process firstlight | Select-Object Id,Path` 核对目标进程路径，再从窗口列表取同一条记录的 `pid` 和 `window_id`。每次应用重启或窗口重建后重新枚举。
2. 用 `get_window_state` 读取指定窗口。先按控件名查询，例如 `Debug`，画面验收时保存该窗口的截图。截图和元素都来自同一个窗口。窗口最小化时可先尝试只读无障碍树，截图缺失或读不到目标就如实记录。
3. 从最新快照取 `element_token`，用 `run_steps` 发送已确定的操作。显式指定 `delivery_mode: "background"` 和 `foreground_fallback: false`。找不到可操作元素时，才用同一窗口的新截图取局部坐标。收到 `background_unavailable` 时，先尝试该窗口内的无障碍操作，切前台、恢复最小化窗口或使用全桌面输入需要用户授权。
4. 用 `run_steps` 的 `observe` 或 `expect` 核对操作结果。例如打开 Debug 后应出现「对话导航内容」，检查设置卡片布局时记录操作前后的截图。需要继续操作时使用新返回的 token。结束时调用 `end_session`，并把目标窗口、验收项和结果记入 `PLAN.md`。

PowerShell 示例先读取窗口列表，再把选中窗口的实际数值填到 `$targetPid` 和 `$windowId`。

```powershell
$session = 'firstlight-ui-check'
@{ app = 'FirstLight'; session = $session } | ConvertTo-Json -Compress | cua-driver call list_windows

$target = @{ pid = $targetPid; window_id = $windowId; session = $session }
$snapshot = $target + @{ query = 'Debug'; max_elements = 80 }
$snapshot | ConvertTo-Json -Compress | cua-driver call get_window_state --screenshot-out-file "$env:TEMP\firstlight-before.png"

# 用上一步返回的 Debug 元素 token 填入 $elementToken。
$batch = $target + @{
  delivery_mode = 'background'
  foreground_fallback = $false
  steps = @(@{
    tool = 'click'
    args = @{ element_token = $elementToken }
    expect = @{ text = '对话导航内容' }
  })
  observe = @{ include_screenshot = $true }
}
$batch | ConvertTo-Json -Depth 8 -Compress | cua-driver call run_steps --screenshot-out-file "$env:TEMP\firstlight-debug.png"
@{ session = $session } | ConvertTo-Json -Compress | cua-driver call end_session
```
