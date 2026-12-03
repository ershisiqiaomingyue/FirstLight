export interface Engine {
  id: string;
  name: string;
  vendor: string;
  tier: string;
  status: string;
  detail: string;
  installKind: string;
  installHint: string;
  installUrl: string | null;
  supportsChat: boolean;
  cliPath: string | null;
  appPath: string | null;
}

export interface ChatMessage {
  id: string;
  kind: string;
  text: string;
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
  permission: Permission | null;
  notice: string | null;
  contextUsage: { used: number; capacity: number | null } | null;
  /** 引擎进程已经连着（`session/new` 走完了），选项才可信。 */
  connected: boolean;
  options: Option[];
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
