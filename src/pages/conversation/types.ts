export interface Engine {
  id: string;
  name: string;
  status: string;
  detail: string;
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
}

export interface Snapshot {
  engines: Engine[];
  sessions: Session[];
}
