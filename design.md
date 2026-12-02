# FirstLight 界面设计

## 组件来源

通用按钮、输入框、选择器、卡片、反馈和图标使用 Rain UI。实现前在 Rain UI 查找已有导出及变体。库缺少通用能力时，以 shadcn/ui 的组件、组合和可访问性约定作为上游参考，在 Rain UI 复用实现。会话列表、输入区和工具活动由 FirstLight 组合，绑定本地产品状态。[shadcn/ui 技能](https://ui.shadcn.com/docs/skills)

Border Beam 是叠加在输入区和操作按钮上的装饰层。发送、停止和禁用的键盘体验由内部控件提供，动效响应系统减少动态效果设置。[Border Beam](https://libraries.dev/beam)

## 颜色 token

Rain UI 是主题基础。页面和通用控件使用 `bg-background`、`bg-card`、`text-foreground`、`text-muted-foreground`、`border-border` 等语义类。已有 token 能表达用途时直接复用。FirstLight 专属派生变量集中在 [src/styles/rain.css](src/styles/rain.css)，以组件作用和状态命名，组合 Rain UI 的颜色来跟随主题。[shadcn/ui 主题说明](https://ui.shadcn.com/docs/theming)

| 用途 | 变量 | 来源 |
|---|---|---|
| 输入区背景 | `--composer-surface` | `secondary` 混合页面背景 |
| 圆形操作按钮默认状态 | `--composer-action-surface`、`--composer-action-foreground`、`--composer-action-border` | Rain UI 的次级表面、文字和边框 |
| 可发送 | `--composer-action-ready-surface`、`--composer-action-ready-border` | 默认颜色向次级文字色混合，增强对比 |
| Hover | `--composer-action-hover-surface` | 可发送表面进一步向次级文字色混合 |
| 禁用 | `--composer-action-disabled-foreground` | `muted-foreground` |
| 键盘焦点 | `--composer-action-focus` | `ring` |

## 桌面框架

顶部使用 FirstLight 自绘菜单栏与窗口控件，中间的留白支持拖动窗口。最左侧是 48 px 宽的纯图标栏，主页和产物在顶部，本机用户头像在左下角，学习在头像上方。相邻侧栏按 Bot、项目分组，会话归入对应项目。产物和学习先提供可切换的页面入口。

桌面以深色中性表面为底。顶部菜单和最左侧 48 px 图标导航位于内容卡片外。主页、产物和学习共用一张内容卡片，左上和左下使用面板圆角。主页内部使用 Bot／项目侧栏和对话区两列，产物和学习使用卡片全宽。

对话侧栏顶部提供搜索，Bots 和项目分组可折叠。顶部菜单右侧的 Debug 只显示图标，浮窗里分两块：「组件调试」勾选「对话导航内容」后预览模拟 Bot 和项目树；「引擎自检」跑本机智能体探测和 ACP 握手，把引擎通道、检测结果和失败原因逐行写进等宽日志区。搜索同时匹配模拟内容与真实项目会话。

项目区的加号打开本地目录，并将该目录用作新对话的工作区。项目下直接列出对话，下一行显示其 Agent 名称和图标。已知品牌走 Rain UI 的 ProviderLogo，通用引擎走 Rain UI 的 Bot 图标。

对话侧栏和右侧主区共用同一底色。Bots 的选项和新增菜单由 Rain UI 菜单组件实现，从图标右侧展开。排序与新建 Bot 使用二级菜单，暂停和休眠筛选在浮窗内即时生效。

Orca 参考检出位于项目根目录的 `tmp/orca`。侧栏参考提交 `857de27285587cb03e5187aa38560ddc086ebc9e` 中的 `src/renderer/src/components/bots/BotSidebarRow.tsx` 和 `SidebarBotsSection.tsx`。侧栏 Bot 头像用 FirstLight 自己的一套，放在 `src/assets/bots`。[Orca 参考提交](https://github.com/stablyai/orca/tree/857de27285587cb03e5187aa38560ddc086ebc9e)

对话页在侧栏与主区之间用一条上下留白的细线区分区域。新建对话入口放在顶部的「文件」菜单。对话空状态的 Bot Avatar 放在主标题上方，作为主区的视觉焦点。输入框悬浮在对话滚动区上方，用半透明底色、背景模糊和柔和边缘形成磨砂效果。

头像菜单里的「设置」打开居中的 Rain UI Dialog。大卡片左侧放分类，右侧放可滚动的设置内容，关闭后回到原页面。边框光效开关保存在本机，系统的减少动态效果设置仍然生效。「智能体」分类自动检测本机安装的 CLI 与应用，按目录分档列出，每行显示两条通道的实际路径；缺的按目录里的安装方式给一键安装按钮（npm 全局 / npx 临时 / 仅给说明）。每行右侧的「对话 / CLI」选择框决定它是否出现在对话页的智能体选择器里：选「CLI」只保留终端用法，该偏好同样存在本机。不能结构化对话的引擎固定为「仅 CLI」。

## 输入区状态

| 状态 | 表现 |
|---|---|
| 空白或纯空格 | 发送按钮禁用，图标灰显 |
| 有正文可提交 | 按钮采用可发送底色和描边，两个位置的 Border Beam 同时开启 |
| 悬停于可用按钮 | 底色较可发送态再亮一档。发送和停止共享该 hover 颜色 |
| 运行中 | 右侧圆形按钮显示实心方块，保留停止操作 |
| 正在停止 | 操作按钮禁用，光效淡出 |
| 键盘聚焦 | 可用按钮显示内侧焦点描边 |

输入区加号和右侧操作按钮都使用 Rain UI 的 32 × 32 px 图标按钮尺寸。禁用系统动态效果时，仍可通过按钮底色、边框和图标辨识状态。
