# FirstLight 界面设计

## 组件来源

通用按钮、输入框、选择器、卡片、反馈和图标使用 Rain UI。实现前在 Rain UI 查找已有导出及变体。库缺少通用能力时，以 shadcn/ui 的组件、组合和可访问性约定作为上游参考，在 Rain UI 复用实现。会话列表、输入区和工具活动由 FirstLight 组合，绑定本地产品状态。[shadcn/ui 技能](https://ui.shadcn.com/docs/skills)

Border Beam 是叠加在输入区和操作按钮上的装饰层。发送、停止和禁用的键盘体验由内部控件提供，动效响应系统减少动态效果设置。[Border Beam](https://libraries.dev/beam)

## 颜色 token

Rain UI 是主题基础。页面和通用控件使用 `bg-background`、`bg-card`、`text-foreground`、`text-muted-foreground`、`border-border` 等语义类。已有 token 能表达用途时直接复用。FirstLight 专属派生变量集中在 [src/styles/rain.css](src/styles/rain.css)，以组件作用和状态命名，组合 Rain UI 的颜色来跟随主题。[shadcn/ui 主题说明](https://ui.shadcn.com/docs/theming)

危险菜单和失败状态共用 `--destructive-ink`。深色主题使用柔和的红字，浅色主题用更深的红字。确认删除使用 Rain UI 的 `destructive` 实心按钮，红底配白字。

| 用途 | 变量 | 来源 |
|---|---|---|
| 内容卡底色 | `--desktop-content-surface` | 深色主题混入次级表面，主内容卡比导航和窗口菜单更亮 |
| 输入区背景 | `--composer-surface`、`--composer-sheen` | 深色主题降低 `secondary` 配比和表面反光 |
| 输入区加号和选择器 | `--composer-action-surface`、`--composer-control-highlight` | 次级表面搭配柔和内高光，键盘焦点使用独立描边 |
| 圆形操作按钮默认状态 | `--composer-action-surface`、`--composer-action-foreground`、`--composer-action-border` | Rain UI 的次级表面、文字和边框 |
| 可发送 | `--composer-action-ready-surface`、`--composer-action-ready-border` | 默认颜色向次级文字色混合，增强对比 |
| Hover | `--composer-action-hover-surface` | 可发送表面进一步向次级文字色混合 |
| 禁用 | `--composer-action-disabled-foreground` | `muted-foreground` |
| 键盘焦点 | `--composer-action-focus` | `ring` |

## 桌面框架

顶部使用 FirstLight 自绘菜单栏与窗口控件，中间的留白支持拖动窗口。最左侧是 48 px 宽的纯图标栏，主页和产物在顶部，设置齿轮在左下角。相邻侧栏按 Bot、项目分组，会话归入对应项目。产物和学习先提供可切换的页面入口。

桌面以深色中性表面为底。顶部菜单和最左侧 48 px 图标导航位于内容卡片外。主页、产物和学习共用一张内容卡片，左上和左下使用面板圆角。主页内部使用 Bot／项目侧栏和对话区两列，产物和学习使用卡片全宽。

对话侧栏顶部提供搜索，Bots 和项目分组可折叠。顶部菜单右侧的 Debug 只显示图标，浮窗里分两块：「组件调试」勾选「对话导航内容」后预览模拟 Bot 和项目树；「引擎自检」跑本机智能体探测和 ACP 握手，把引擎通道、检测结果和失败原因逐行写进等宽日志区。搜索同时匹配模拟内容与真实项目会话。

项目区的加号打开本地目录，并将该目录用作新对话的工作区。项目下直接列出对话，相邻对话之间用居中的短分隔线隔开。每条对话下一行显示其 Agent 名称和图标。已知品牌走 Rain UI 的 ProviderLogo，通用引擎走 Rain UI 的 Bot 图标。

对话侧栏和右侧主区共用同一底色。Bots 的选项和新增菜单由 Rain UI 菜单组件实现，从图标右侧展开。排序与新建 Bot 使用二级菜单，暂停和休眠筛选在浮窗内即时生效。

Orca 参考检出位于项目根目录的 `tmp/orca`。侧栏参考提交 `857de27285587cb03e5187aa38560ddc086ebc9e` 中的 `src/renderer/src/components/bots/BotSidebarRow.tsx` 和 `SidebarBotsSection.tsx`。侧栏 Bot 头像用 FirstLight 自己的一套，放在 `src/assets/bots`。[Orca 参考提交](https://github.com/stablyai/orca/tree/857de27285587cb03e5187aa38560ddc086ebc9e)

对话页在侧栏与主区之间用一条上下留白的细线区分区域。新建对话入口放在顶部的「文件」菜单。对话空状态的 Bot Avatar 放在主标题上方，作为主区的视觉焦点。输入框悬浮在对话滚动区上方，用半透明底色、背景模糊和柔和边缘形成磨砂效果。

设置从主导航底部齿轮或「视图」菜单进入，使用桌面共享内容卡。布局参考 AndroidToolkit 的 SettingsModal。左侧容纳设置标题、搜索和分组导航，宽度在 180–240 CSS px 之间。右侧采用居中限宽内容栏并独立滚动，窄窗时分类排在内容上方。默认打开「外观」，分类导航使用 Rain UI 控件和主题。外观卡片和智能体分组共用内容区底色和细描边。每个可对话智能体的标题行可点击或键盘聚焦展开配置，安装、更新和启用开关各自独立操作，展开箭头在最右侧，从主页入口返回原对话。「智能体」分类自动检测本机安装的 CLI 与应用，按目录分档列出，收起时显示品牌图标和名称；缺的按目录里的 WinGet 或 npm 包提供一键安装。右侧启用开关决定智能体是否出现在新对话选择器里，偏好保存在本机。未接入对话的智能体开关保持禁用，鼠标悬停和键盘聚焦时通过 Rain UI Tooltip 说明检测到的安装入口及当前接入状态。主题、默认模型和交互档位 Select 共用同一底色与尺寸。展开后可以刷新该智能体通过 ACP 提供的模型与档位，并设置新会话默认模型、思考强度和交互模式。刷新必须在隔离的新 ACP 进程中重新建立会话，避免读取仍运行的旧进程缓存，也不能中断已有对话；刷新结果由后端统一发布，设置、已有对话和新会话共用最新模型目录。空列表清空候选，刷新不修改已有对话的模型选择和思考强度。刷新时仅在按钮内显示 Layro `Spokes` 转圈，空闲态不显示旋转箭头，完成或失败通过 Sonner 反馈；跟随系统减少动态效果设置。[Layro Spokes](https://layro.dev/@turbostarter/spokes)（MIT，来源：[Loading UI](https://github.com/turbostarter/loading-ui/blob/main/src/registry/components/loading-ui/spokes.tsx)）。这些默认值复用本机的会话偏好。运行入口只读展示本机 CLI / 应用路径。启动参数、环境变量和权限开关由各家适配器以不同方式定义，当前没有统一的 per-agent 覆盖能力，因此不展示不可生效的编辑框。

每次打开「智能体」分类时检测本机安装和发行版本。本地版本带「本地」标签，靠左排在智能体名称旁。远程与本机不同时在本地版本右侧显示「远程：版本号」，远程较新时在启用开关左侧提供更新。安装与更新期间使用按钮内的 Layro Spokes 圆形加载指示，完毕后重新检测。ZCode 的桌面安装使用 WinGet，探测默认桌面安装目录。

「网络」分类接入 `core-libs/os-core` 的共享 HTTP 代理。设置保存在各发行通道的 `config/network.json`，用于 npm 与新启动的 ACP 引擎。未启用时 npm 版本查询使用环境变量和系统代理，WinGet 继续使用 Windows 的网络配置。保存左侧的「自动检测」复用 os-core 的本机代理探测，在页面中列出候选程序和地址。选择候选填入并开启自定义代理，保存后生效。

Rain UI `Select` 使用隐藏探针测量所有选项中最宽内容，并预留箭头、内边距和 8px 的内容余量。默认让触发器按该内容宽度收缩；设置页的默认模型选择器不得用 `w-full` 强制铺满，而应遵守“内容最大宽度 + 少量余量”，同时以父级可用宽度限制最大宽度，避免窄窗口溢出。

对话和设置里的模型菜单按 ACP 回传的 provider ID 与分组名分类，provider ID 作为稳定分组键；前端将同组模型连续排列，避免分组标题重复。同一品牌下不同 provider 保持独立分组。无分组的模型才从模型名或真实模型 ID 推断品牌。服务商品牌使用 Rain UI `ProviderLogo`，未知服务商使用智能体图标，当前选择仅把 radio 点染成成功绿，不改变模型品牌色。

DeepSeek ACP 模型按 desktop profile 精确筛除过期自定义 provider/model；登录状态下 ACP 动态提供的 `DeepSeek` 与 `DeepSeek Account` 官方分组按当前回包保留，未登录且无官方模型回包时不显示空分组。

### 基础按钮与操作反馈

| 操作 | Rain UI 按钮 |
| --- | --- |
| 设置内的保存、检测、刷新、安装、更新、重试 | 显式使用 `Button variant="secondary" size="sm"`，统一中性填充、细描边和悬停亮度。同一操作行的同类按钮使用同一尺寸。 |
| 流程中的重点提交 | 使用 `primary`，同一操作组最多一个。 |
| 取消和低强调操作 | 使用 `ghost`，保留键盘焦点样式。 |
| 确认删除等破坏性操作 | 使用 `destructive`。 |

尺寸、圆角、默认色、悬停色、焦点和禁用样式由 Rain UI 按钮变体提供。使用显式变体，省略 `variant` 会回到卡片底色的描边按钮。设置内的次级按钮共用 `.settings-action`，由主题色混合提供清晰的悬停状态。普通设置按钮不引用输入区的光效 token。等待中的按钮保留原位，禁用重复触发并使用按钮内的转圈和 `aria-busy`。

操作成功、失败和短暂通知统一使用应用级 Sonner，位置为右下角。失败保留简短原因。与后续交互直接相关的内容，如代理候选、空结果与可重试区域，保留在操作所在页面。控件不可用的原因使用 Tooltip，覆盖悬停和键盘聚焦。危险确认继续使用对话框。

## 输入区状态

| 状态 | 表现 |
|---|---|
| 空白或纯空格 | 发送按钮禁用，图标灰显 |
| 有正文可提交 | 按钮采用可发送底色和描边，两个位置的 Border Beam 同时开启 |
| 悬停于可用按钮 | 底色较可发送态再亮一档。发送和停止共享该 hover 颜色 |
| 运行中 | 右侧圆形按钮显示实心方块，保留停止操作 |
| 正在停止 | 操作按钮禁用，光效淡出 |
| 键盘聚焦 | 可用按钮显示内侧焦点描边 |

输入区加号、模型配置、发送与停止使用 Rain UI 的 32 × 32 px 图标按钮尺寸。进入主页后后台预热当前智能体的档位。新建对话和设置共用选项目录及在途查询，探测未完成时可先按引擎默认档位开始。禁用系统动态效果时，仍可通过按钮底色、边框和图标辨识状态。
