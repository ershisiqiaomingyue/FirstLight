export interface Engine {
  id: string;
  name: string;
  vendor: string;
  tier: string;
  status: string;
  detail: string;
  installKind: string;
  installHint: string;
  supportsChat: boolean;
  cliPath: string | null;
  /** 对话实际启动的 ACP 程序。 */
  acpPath: string | null;
  appPath: string | null;
  /** 命中的命令行就在桌面应用目录里：应用自带运行时，没有单独的命令行可选。 */
  bundledCli: boolean;
  /** 目录里这家有单独的命令行可装：设置页据此给出「命令行」这一项。 */
  cliInstallable: boolean;
}

/** Orca journal 的 tool-call 行。标题由后端按工具类别现算，命令和输出分开存。 */
export interface ToolCall {
  name: string;
  callId: string;
  state: "running" | "completed" | "failed" | string;
  backgroundAgentTitle?: string | null;
  backgroundTaskKind?: "command" | "subagent" | null;
  verb: string | null;
  label: string;
  target: string;
  title: string;
  command: boolean;
  icon: string;
  input: unknown;
  output: string | null;
  durationMs: number | null;
  exitCode: number | null;
  description: string | null;
  startedAt: number | null;
  completedAt: number | null;
}

export interface ChatMessage {
  id: string;
  kind: string;
  text: string;
  tool?: ToolCall | null;
  startedAt?: number | null;
  completedAt?: number | null;
}

export interface Permission {
  id: string;
  tool: string;
  path: string;
  detail: string;
}

/** 智能体自己在 `session/new` 里给的选项（模型 / 思考强度 / 交互模式）。 */
export interface Choice {
  value: string;
  label: string;
  group: string | null;
  groupId?: string | null;
  description: string | null;
}

export interface Option {
  id: string;
  name: string;
  /** `model` / `thought_level` / `mode` / `other`，按 ACP 的 category 分类，不看 id 名字。 */
  kind: string;
  current: string;
  choices: Choice[];
}

/** 引擎在 `available_commands_update` 里声明的 `/` 指令（协议里不带前导斜杠）。 */
export interface SlashCommand {
  name: string;
  description: string;
  /** 这条指令后面要跟参数，例如 `/review 分支名`。 */
  needsInput: boolean;
  /** 引擎给参数的提示文本；协议只提供这一句，没有就别编。 */
  inputHint: string | null;
}

export interface InquiryOption {
  value: string;
  label: string;
  detail?: string | null;
}

export interface InquiryField {
  id: string;
  label: string;
  detail?: string | null;
  mode: "single" | "multiple" | "boolean";
  min?: number;
  max?: number | null;
  options: InquiryOption[];
}

export interface Inquiry {
  id: string;
  message: string;
  fields: InquiryField[];
}

export type PromptPreview =
  | "permission"
  | "inquiry"
  | "commands-list"
  | "commands-loading"
  | "commands-empty"
  | "commands-error"
  | "commands-undeclared"
  | "commands-timeout"
  | null;

export interface Session {
  id: string;
  title: string;
  workspace: string;
  engineId: string;
  engineName: string;
  draft: string;
  messages: ChatMessage[];
  phase: string;
  orb: string;
  phaseLabel: string;
  turnId: string | null;
  startedAt: number | null;
  turnCompletedAt?: number | null;
  permission: Permission | null;
  inquiry: Inquiry | null;
  notice: string | null;
  contextUsage: { used: number; capacity: number | null } | null;
  /** 引擎进程已经连着（`session/new` 走完了），选项才可信。 */
  connected: boolean;
  dshSessionId?: string | null;
  backgroundToolMessageIds?: string[];
  options: Option[];
  /**
   * 本会话自己的 ACP session 申报的 `/` 指令。`null` = 引擎没申报，`[]` = 申报了
   * 但现在没有可用指令；两者在菜单里话术不同，不能合并。
   */
  commands?: SlashCommand[] | null;
  /** 正在等清单（预热探测或等引擎推送）。 */
  commandsLoading?: boolean;
  /** 读清单失败的原因，例如连不上引擎。 */
  commandsError?: string | null;
}

/**
 * 输入区 `/` 菜单的取数状态。`commands` 的 `null`（引擎没申报）与 `[]`（申报了但当前
 * 没有可用指令）是两种话术，不能合并。`timedOut` 是第三件事：等了一下没等到推送，
 * 这时不知道引擎申报了什么，话术不能写成「未申报」。
 */
export interface CommandState {
  commands: SlashCommand[] | null;
  loading: boolean;
  error: string | null;
  /** 等推送超时：清单不知道，不当作「引擎没申报」。 */
  timedOut?: boolean;
  /** Debug 预览的场景说明，正式路径不填。 */
  note?: string | null;
}

export interface Snapshot {
  engines: Engine[];
  sessions: Session[];
}

/** Debug 浮窗的握手自检结果，`steps` 是逐行人话。 */
export interface Handshake {
  engineId: string;
  ok: boolean;
  protocolVersion: number | null;
  agentName: string | null;
  steps: string[];
  error: string | null;
}
