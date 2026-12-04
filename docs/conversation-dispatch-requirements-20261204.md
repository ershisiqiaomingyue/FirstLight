# FirstLight 对话调度与稳定性需求设计

日期：2026-12-04　状态：实施依据

关联：[现有对话页需求](conversation-page-requirements-20261202.md) · [测试流程](conversation-dispatch-test-plan-20261204.md)

## 复核结果

| 对象 | 已核对的事实 | 设计决定 |
|---|---|---|
| FirstLight | `agent-catalog/src/launch.rs` 的 `Surface::Cli` 校验 `presence.cli`，`src-tauri/src/agent.rs` 的同名分支通过 ACP preset 的 `resolve_entry()` 找入口。界面可用性与实际执行程序存在错位。结论来自源码。 | 让可用性、拒绝原因、Debug 和实际启动读取同一份解析结果。 |
| 当前依赖 | `acp-core` 锁定 Rust SDK `5.0.0`，Claude 和 Codex 的 npm 回退分别锁定 `0.114.0`、`2.13.0`。npm 检测也会查看缓存，因此发现的版本和实际启动版本需要独立核对。 | 记录实际启动来源与版本。把 npm 缓存、已安装适配器和声明的下载回退作为不同来源处理。 |
| ACP 与厂商 SDK | ACP 提供会话和事件协议。适配器可以把 Claude Agent SDK 或 Codex App Server 的能力转换成 ACP。ACP v2 仍处于草案阶段。 | 以 ACP v1 为验收基线，按协商能力启用可选功能。[ACP v1](https://github.com/agentclientprotocol/agent-client-protocol/blob/main/docs/protocol/v1/overview.mdx) · [ACP v2 草案](https://github.com/agentclientprotocol/agent-client-protocol/blob/main/docs/announcements/acp-v2-draft.mdx) · [Codex ACP 实现](https://github.com/agentclientprotocol/codex-acp) |
| 上游适配器修复 | Codex ACP 修过重复配置触发重启、恢复回放和关闭后的消息。Claude ACP 修过恢复时重新报告活动子智能体、恢复选项和认证状态。这些变更覆盖适配器及其 SDK 集成，适用范围由版本和协商能力决定。 | 将这些现象转成 FirstLight 的回归场景。逐项判断现有版本、协议和本地链路是否受益。[Codex ACP 更新记录](https://github.com/agentclientprotocol/codex-acp/blob/main/CHANGELOG.md) · [Claude ACP 更新记录](https://github.com/agentclientprotocol/claude-agent-acp/releases) |
| Orca | 本机 Orca 源码的 `agent-launch-mode.ts` 区分结构化对话与终端，并按运行环境能力决定启动路径。本地副本没有 Git 元数据。公开问题报告展示了恢复瞬时失败和进程退出后无法重新启动两类故障。 | 采用按能力调度和可恢复的状态设计，将公开问题当作故障用例。[恢复故障](https://github.com/stablyai/orca/issues/42701) · [进程退出故障](https://github.com/stablyai/orca/issues/55316) |
| DeepSeek Harness | FirstLight 已有 DSH 观察器。Harness 仓库讨论记录了原生 ACP 对进程内子智能体活动的透传缺口，讨论里的扩展属于提案。 | 保留观察器及当前事件路径。以实际安装版输出核对子会话和回合结束后的事件。[Harness 讨论](https://github.com/deepseek-ai/deepseek-harness/discussions/6635) |

## 功能需求

| 编号 | 要求 | 验收条件 |
|---|---|---|
| R1 | 用户只选智能体，FirstLight 自动选结构化对话入口。设置展示智能体与对话适配器状态。 | 移除对话设置中的「对话／命令行」选择。桌面应用与 CLI 的安装和更新仍按各自通道展示与操作。 |
| R2 | 共享启动解析。目录声明适配器与来源，解析器产出实际程序、参数、来源及可用性。前端消费后端状态。 | 只有厂商 CLI 或桌面应用时，除非目录声明该程序支持 ACP 并有对应入口，否则显示缺少对话接入。设置、Debug、首发与恢复使用同一规则。 |
| R3 | 优先匹配本机适配器。入口缺失时，只使用该适配器声明且版本固定的 npm 回退。DeepSeek Harness 使用预设的本地 `dsh` ACP 入口。 | 已知版本匹配的缓存可以复用。版本未知的本机程序需记录未知并按该预设的兼容策略判定。缺入口、缺 `npx`、下载失败、握手失败各有可操作提示。已选入口握手失败时留在同一通道。 |
| R4 | 保留现有会话处理和持久化。新入口复用 `AgentBackend`、`acp-core` 和 DSH 观察器。兼容持久化的 `chat`、`app`、`cli` 旧值与旧前端请求字段。 | 原会话 ID、工作区、账号、模型和历史保留。旧值进入同一对话解析。原引擎无法恢复时明确报错，原对话仍可查看，新会话由用户显式发起。 |
| R5 | 生命周期由会话持有。切设置页和重复刷新等效配置时复用连接。确认进程退出时清理旧状态。 | 同一会话的并发恢复只启动一次。只对已判定可安全重试的恢复故障做有限重试。提交是否已受理不明时保留草稿和状态提示，避免再次执行工具或重复扣费。 |
| R6 | 保留现有事件语义及顺序。恢复回放按已有稳定标识去重。主回合结束后仍接收当前会话所报告的后台事件。 | 正文、工具、权限与询问、模型和思考强度、文件变更、子智能体及后台任务没有回归。原样呈现引擎实际发出的可展示思考内容。仅收到 `[Quick: ephemeral_react]` 时按状态标记处理。 |
| R7 | Debug 提供脱敏诊断。 | 能查实际适配器和来源、版本或未知、协议版本、协商能力、启动阶段、错误类别、进程退出及恢复结果。诊断过滤凭据、请求正文和工具内容。 |
| R8 | 每种适配器单独管理升级与回滚。 | 版本变化带上游变更、目标平台、会话回归结果和可恢复的旧版本。升级使用独立变更，ACP v2 按后续兼容任务处理。 |

## 实施顺序

1. 按测试流程为当前基线留档。现有故障单独记录，并标明哪些是本次修复目标。
2. 实现 R1–R4。先让同一份解析结果贯通设置与实际启动，再移除界面选择器。实施时同步更新 `design.md` 与 `AGENTS.md` 中旧规则，保留安装和更新的既有定义。
3. 按 R5–R7 补上经回归确认的缺口，优先处理恢复失败、重复发送和错序。版本升级按 R8 单独验收。额度功能另行排期。
