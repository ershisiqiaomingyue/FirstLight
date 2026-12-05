//! FirstLight 桌面端后端。
//!
//! 对话全部走 ACP：`submit_turn` 打开引擎会话 → 发 prompt → 事件泵把流式增量、
//! 工具调用、权限请求翻译成会话快照推给前端。协议实现和引擎探测分别在
//! `crates/acp-core` 与 `crates/agent-catalog`，这里只做「协议事件 ↔ 界面状态」
//! 的翻译，不再自己记一份引擎清单。

mod agent;
mod agent_packages;
mod agent_usage;
mod app_updates;
mod claude_transcript;
mod dsh_models;
mod dsh_observer;
mod file_preview;
mod journal;
mod network_settings;
mod ssh_settings;
mod session_store;
mod storage;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use acp_core::{AcpSessionEvent, PermissionPolicy, StopReasonKind};
use agent::{AgentBackend, Opened};
use agent_catalog::{AgentPresence, InstallMethod, Integration, OptionKind};
use file_preview::{
    list_file_openers, list_workspace_entries, open_workspace_file, preview_workspace_file,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use session_store::SessionStore;
use storage::StoragePaths;
use tauri::{AppHandle, Emitter, Manager, State};
use tokio::sync::broadcast;

/// 事件泵最长等多久没动静就收工（引擎可能挂着不动，别让任务永久占着）。
const PUMP_IDLE: Duration = Duration::from_secs(1800);
const FIRST_PROGRESS: Duration = Duration::from_secs(90);
const CANCEL_GRACE: Duration = Duration::from_secs(5);
/// 等引擎把 `/` 指令清单推过来的上限。适配器是在 `session/new` 响应之后才推的，
/// 通常几十毫秒就到；等不到就当「引擎没申报指令」，不长时间卡住输入区。
const COMMAND_WAIT: Duration = Duration::from_secs(3);
const SESSION_SETUP: Duration = Duration::from_secs(60);
const ENGINE_START: Duration = Duration::from_secs(210);

#[derive(Clone, Deserialize, Serialize)]
struct Message {
    id: String,
    kind: String,
    text: String,
    /// 工具行的 journal。正文和思考没有这一项。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    tool: Option<journal::ToolCall>,
    /// 思考块的开始时刻。工具自己的时刻记在 `tool` 里。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    started_at: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    completed_at: Option<u64>,
    /// 请求标识用于命令重试时做持久化去重。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    request_id: Option<String>,
    /// sending / sent / failed / uncertain。旧会话没有此字段。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    delivery_state: Option<String>,
}

#[derive(Clone)]
struct Permission {
    id: String,
    tool: String,
    path: String,
    detail: String,
    /// 引擎给的候选（`optionId` / `kind`），回答时必须回带其中一个。
    options: Vec<Value>,
}

#[derive(Clone)]
struct Inquiry {
    id: String,
    message: String,
    fields: Vec<Value>,
}

#[derive(Clone, Deserialize, Serialize)]
struct Session {
    id: String,
    title: String,
    workspace: String,
    engine_id: String,
    draft: String,
    messages: Vec<Message>,
    phase: String,
    #[serde(skip)]
    orb: String,
    #[serde(skip)]
    phase_label: String,
    #[serde(skip)]
    turn_id: Option<String>,
    /// 当前 ACP 接收任务的所有者，回合结束后保留，直到下一轮接管。
    #[serde(skip)]
    pump_turn_id: Option<String>,
    started_at: Option<u64>,
    #[serde(default)]
    turn_completed_at: Option<u64>,
    /// 当前提交中的原文，prompt 明确完成前保留，以便失败时恢复草稿。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pending_prompt_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pending_prompt_text: Option<String>,
    #[serde(default)]
    pending_prompt_submitted: bool,
    #[serde(skip)]
    permission: Option<Permission>,
    #[serde(skip)]
    inquiry: Option<Inquiry>,
    notice: Option<String>,
    context_usage: Option<ContextUsage>,
    /// 这条会话能调的模型 / 思考强度 / 模式（来自 ACP `configOptions`）。
    options: Vec<OptionDto>,
    /// 引擎申报的 `/` 指令清单（来自 ACP `available_commands_update`）。
    ///
    /// `None` = 还没问到、或这个引擎压根不申报；`Some(vec![])` = 申报了但当前没有
    /// 可用指令。两种「没有」在界面上是不同的话术，不能合并成空数组。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    commands: Option<Vec<Value>>,
    /// 正在读指令清单（新对话预热、切回一个还没有活会话的对话）。
    #[serde(skip)]
    commands_loading: bool,
    /// 上一次读清单失败的原因（没装适配器、连不上、超时）。
    #[serde(skip)]
    commands_error: Option<String>,
    #[serde(skip)]
    commands_revision: u64,
    /// 指令读取和消息发送共用的会话连接锁。
    #[serde(skip)]
    connection_gate: Arc<tokio::sync::Mutex<()>>,
    #[serde(default)]
    acp_session_id: Option<String>,
    /// DeepSeek 的权限不在 ACP 回包里。官方进程只在启动时读 `DSH_PERMISSION_MODE`。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    dsh_permission: Option<String>,
    #[serde(skip)]
    connected: bool,
    /// 正在追加的正文与思考块，避免每个增量都新建一条消息。
    #[serde(skip)]
    stream_id: Option<String>,
    #[serde(skip)]
    thought_id: Option<String>,
    /// ACP `toolCallId` → 工具消息 id。
    #[serde(skip)]
    tools: HashMap<String, String>,
    #[serde(skip)]
    last_checkpoint: Option<Instant>,
}

impl Session {
    fn new(id: String, workspace: String, engine_id: String) -> Self {
        Self {
            id,
            title: "新会话".into(),
            workspace,
            engine_id,
            draft: String::new(),
            messages: Vec::new(),
            phase: "idle".into(),
            orb: "breathing".into(),
            phase_label: String::new(),
            turn_id: None,
            pump_turn_id: None,
            started_at: None,
            turn_completed_at: None,
            pending_prompt_id: None,
            pending_prompt_text: None,
            pending_prompt_submitted: false,
            permission: None,
            inquiry: None,
            notice: None,
            context_usage: None,
            options: Vec::new(),
            commands: None,
            commands_loading: false,
            commands_error: None,
            commands_revision: 0,
            connection_gate: Default::default(),
            acp_session_id: None,
            dsh_permission: None,
            connected: false,
            stream_id: None,
            thought_id: None,
            tools: HashMap::new(),
            last_checkpoint: None,
        }
    }

    fn push_message(&mut self, kind: &str, text: impl Into<String>) -> String {
        let id = format!("{}-m{}", self.id, self.messages.len() + 1);
        self.messages.push(Message {
            id: id.clone(),
            kind: kind.into(),
            text: text.into(),
            tool: None,
            started_at: None,
            completed_at: (kind == "user").then(now_ms),
            request_id: None,
            delivery_state: None,
        });
        id
    }

    fn close_text(&mut self) {
        if let Some(id) = self.stream_id.take() {
            if let Some(message) = self.message_mut(&id) {
                message.completed_at = Some(now_ms());
            }
        }
    }

    fn end_turn_clock(&mut self) {
        if self.turn_id.take().is_some() {
            self.turn_completed_at = Some(now_ms());
        }
        self.close_text();
        self.close_thought();
    }

    /// 思考流结束时记下完成时刻，下一段思考另起一条。
    fn close_thought(&mut self) {
        let at = now_ms();
        if let Some(id) = self.thought_id.take() {
            if let Some(message) = self.message_mut(&id) {
                if message.completed_at.is_none() {
                    message.completed_at = Some(at);
                }
            }
        }
    }

    /// 打开已保存的会话时，把 ACP 没带上的命令和输出从 Claude transcript 补回来。
    pub(crate) fn enrich_tools(&mut self) {
        let workspace = self.workspace.clone();
        for message in &mut self.messages {
            if let Some(tool) = message.tool.as_mut() {
                if apply_transcript(&workspace, tool) {
                    message.text = journal::row_text(tool, now_ms());
                }
            }
        }
        if self.engine_id == "claude" {
            if let Some(id) = &self.acp_session_id {
                let agents = claude_transcript::background_agents(&self.workspace, id);
                apply_claude_background(self, &agents, false);
            }
        }
    }

    fn message_mut(&mut self, id: &str) -> Option<&mut Message> {
        self.messages.iter_mut().find(|message| message.id == id)
    }

    /// 正文增量落到同一条消息里；没有就先开一条。
    fn push_text(&mut self, slot: Slot, chunk: &str) {
        if chunk.is_empty() {
            return;
        }
        let existing = match slot {
            Slot::Text => self.stream_id.clone(),
            Slot::Thought => self.thought_id.clone(),
        };
        let id = match existing {
            Some(id) if self.message_mut(&id).is_some() => id,
            _ => {
                let kind = match slot {
                    Slot::Text => "assistant",
                    Slot::Thought => "thought",
                };
                let id = self.push_message(kind, String::new());
                match slot {
                    Slot::Text => self.stream_id = Some(id.clone()),
                    Slot::Thought => self.thought_id = Some(id.clone()),
                }
                id
            }
        };
        if let Some(message) = self.message_mut(&id) {
            message.text.push_str(chunk);
            if matches!(slot, Slot::Thought) && message.started_at.is_none() {
                message.started_at = Some(now_ms());
            }
        }
    }
}

#[derive(Clone, Copy)]
enum Slot {
    Text,
    Thought,
}

struct Model {
    requests: HashMap<String, (String, String)>,
    sessions: Vec<Session>,
    engine_catalogs: HashMap<String, Vec<OptionDto>>,
}

struct Store {
    model: Mutex<Model>,
    journal: Mutex<SessionStore>,
    /// 本机探测结果。设置页和引擎选择器都读它，起进程太慢所以缓存在内存里，
    /// 只有用户点刷新或装完才重新跑。
    presences: Mutex<Vec<AgentPresence>>,
}

impl Model {
    fn session_options(&self, session: &Session) -> Vec<OptionDto> {
        let mut options = session.options.clone();
        if let Some(catalog) = self.engine_catalogs.get(&session.engine_id) {
            let fresh = catalog.iter().find(|option| option.kind == "model");
            if let Some(model) = options.iter_mut().find(|option| option.kind == "model") {
                model.choices = fresh.map_or_else(Vec::new, |option| option.choices.clone());
            } else if let Some(fresh) = fresh {
                options.push(fresh.clone());
            }
        }
        attach_dsh_permission(
            &session.engine_id,
            &mut options,
            session.dsh_permission.as_deref(),
        );
        options
    }

    fn snapshot(&self, presences: &[AgentPresence]) -> Snapshot {
        Snapshot {
            engines: engines(presences),
            sessions: self
                .sessions
                .iter()
                .map(|session| SessionDto {
                    id: session.id.clone(),
                    title: session.title.clone(),
                    workspace: session.workspace.clone(),
                    engine_id: session.engine_id.clone(),
                    engine_name: find_label(&session.engine_id),
                    draft: session.draft.clone(),
                    messages: session
                        .messages
                        .iter()
                        .map(|message| MessageDto {
                            id: message.id.clone(),
                            kind: message.kind.clone(),
                            text: message.text.clone(),
                            tool: message
                                .tool
                                .as_ref()
                                .map(|tool| journal::view(tool, now_ms())),
                            started_at: message.started_at,
                            completed_at: message.completed_at,
                        })
                        .collect(),
                    phase: session.phase.clone(),
                    orb: session.orb.clone(),
                    phase_label: session.phase_label.clone(),
                    turn_id: session.turn_id.clone(),
                    started_at: session.started_at,
                    turn_completed_at: session.turn_completed_at,
                    permission: session.permission.as_ref().map(|permission| PermissionDto {
                        id: permission.id.clone(),
                        tool: permission.tool.clone(),
                        path: permission.path.clone(),
                        detail: permission.detail.clone(),
                    }),
                    inquiry: session.inquiry.as_ref().map(|inquiry| InquiryDto {
                        id: inquiry.id.clone(),
                        message: inquiry.message.clone(),
                        fields: inquiry.fields.clone(),
                    }),
                    notice: session.notice.clone(),
                    context_usage: session.context_usage,
                    connected: session.connected,
                    dsh_session_id: (session.engine_id == "dsh")
                        .then(|| session.acp_session_id.clone())
                        .flatten(),
                    background_tool_message_ids: dsh_running_tools(session)
                        .filter(|(_, in_current_turn)| {
                            session.turn_id.is_none() || !in_current_turn
                        })
                        .map(|(id, _)| id.to_string())
                        .chain(session.messages.iter().filter_map(|message| {
                            let tool = message.tool.as_ref()?;
                            (session.engine_id == "claude" && session.connected
                                && tool.background_agent_title.is_some() && tool.state == "running")
                                .then(|| message.id.clone())
                        }))
                        .collect(),
                    options: self.session_options(session),
                    commands: session.commands.clone(),
                    commands_loading: session.commands_loading,
                    commands_error: session.commands_error.clone(),
                })
                .collect(),
        }
    }
}

impl Store {
    fn persist(&self, session: &mut Session) -> Result<(), String> {
        self.journal.lock().expect("journal").save(session)?;
        session.last_checkpoint = Some(Instant::now());
        Ok(())
    }

    fn checkpoint(&self, session: &mut Session, force: bool) {
        if force
            || session
                .last_checkpoint
                .is_none_or(|time| time.elapsed() >= Duration::from_millis(500))
        {
            if let Err(error) = self.persist(session) {
                eprintln!("{error}");
                session.notice = Some(error);
            }
        }
    }

    /// 快照的锁序固定为「先 presences 再 model」，别反过来，否则会和
    /// `install_agent` 撞锁。
    fn snapshot(&self) -> Snapshot {
        let presences = self.presences.lock().expect("presences").clone();
        self.model.lock().expect("model").snapshot(&presences)
    }
}

#[derive(Deserialize, Serialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
struct ChoiceDto {
    value: String,
    label: String,
    group: Option<String>,
    group_id: Option<String>,
    description: Option<String>,
}

#[derive(Deserialize, Serialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
struct OptionDto {
    id: String,
    name: String,
    kind: String,
    current: String,
    choices: Vec<ChoiceDto>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct EngineDto {
    id: String,
    name: String,
    vendor: String,
    tier: String,
    status: String,
    detail: String,
    install_kind: String,
    install_hint: String,
    supports_chat: bool,
    cli_path: Option<String>,
    /// 对话实际启动的 ACP 程序；和厂商命令行不是一回事。
    acp_path: Option<String>,
    app_path: Option<String>,
    /// 命中的命令行就在桌面应用目录里：它是应用自带的运行时，不单独给「命令行」选项。
    bundled_cli: bool,
    /// 目录里这家有单独的命令行可装：设置页据此给出「命令行」这一项。
    cli_installable: bool,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct MessageDto {
    id: String,
    kind: String,
    text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    tool: Option<journal::ToolView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    started_at: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    completed_at: Option<u64>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct PermissionDto {
    id: String,
    tool: String,
    path: String,
    detail: String,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct InquiryDto {
    id: String,
    message: String,
    fields: Vec<Value>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct SessionDto {
    id: String,
    title: String,
    workspace: String,
    engine_id: String,
    engine_name: String,
    draft: String,
    messages: Vec<MessageDto>,
    phase: String,
    orb: String,
    phase_label: String,
    turn_id: Option<String>,
    started_at: Option<u64>,
    turn_completed_at: Option<u64>,
    permission: Option<PermissionDto>,
    inquiry: Option<InquiryDto>,
    notice: Option<String>,
    context_usage: Option<ContextUsage>,
    connected: bool,
    dsh_session_id: Option<String>,
    background_tool_message_ids: Vec<String>,
    options: Vec<OptionDto>,
    /// 引擎申报的 `/` 指令清单。`null` = 引擎没申报（或还没问到），`[]` = 申报了但为空。
    commands: Option<Vec<Value>>,
    commands_loading: bool,
    commands_error: Option<String>,
}

#[derive(Deserialize, Serialize, Clone, Copy)]
struct ContextUsage {
    used: u64,
    capacity: Option<u64>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Snapshot {
    engines: Vec<EngineDto>,
    sessions: Vec<SessionDto>,
}

/// 引擎列表就是智能体目录 + 本机探测，不再单独维护一份。
fn engines(presences: &[AgentPresence]) -> Vec<EngineDto> {
    agent_catalog::catalog()
        .iter()
        .map(|entry| {
            let presence = presences.iter().find(|presence| presence.id == entry.id);
            let ready = presence.is_some_and(AgentPresence::ready);
            let status = if !entry.integration.supports_chat() {
                "unsupported"
            } else if ready {
                "ready"
            } else {
                "missing"
            };
            let detail = match status {
                "ready" => presence
                    .and_then(|presence| chat_launch_detail(entry, presence))
                    .unwrap_or_else(|| "ACP 对话已就绪".into()),
                "missing" => match presence {
                    Some(presence) if !presence.missing.is_empty() => {
                        format!("缺 {}", presence.missing.join("、"))
                    }
                    _ => format!("未安装 · {}", install_label(entry.install)),
                },
                _ => entry.notes.to_string(),
            };
            EngineDto {
                id: entry.id.to_string(),
                name: entry.label.to_string(),
                vendor: entry.vendor.to_string(),
                tier: entry.tier.label().to_string(),
                status: status.into(),
                detail,
                install_kind: install_kind(entry.install).into(),
                install_hint: install_label(entry.install),
                supports_chat: entry.integration.supports_chat(),
                cli_path: presence
                    .and_then(|presence| presence.cli.as_ref())
                    .map(|path| path.display().to_string()),
                acp_path: presence
                    .and_then(|presence| presence.acp.as_ref())
                    .map(|path| path.display().to_string()),
                app_path: presence
                    .and_then(|presence| presence.app.as_ref())
                    .map(|path| path.display().to_string()),
                bundled_cli: presence.is_some_and(|presence| presence.bundled),
                cli_installable: agent_catalog::offers_cli(entry),
            }
        })
        .collect()
}

fn find_label(engine_id: &str) -> String {
    agent_catalog::find(engine_id)
        .map(|entry| entry.label.to_string())
        .unwrap_or_else(|| engine_id.to_string())
}

fn install_kind(install: InstallMethod) -> &'static str {
    match install {
        InstallMethod::Npm { .. } => "npm",
        InstallMethod::Winget { .. } => "winget",
    }
}

fn install_label(install: InstallMethod) -> String {
    match install {
        InstallMethod::Npm { packages } => format!("npm i -g {}", packages.join(" ")),
        InstallMethod::Winget { id } => format!("WinGet · {id}"),
    }
}

fn integration_label(integration: Integration) -> String {
    match integration {
        Integration::Acp { preset } => format!("ACP（预设 {preset}）"),
        Integration::CliOnly => "只有 CLI".into(),
        Integration::AppOnly => "只有桌面应用".into(),
    }
}

/// 发消息前确认这条引擎现在真能跑，否则给出「为什么不能」。
fn chat_engine(
    presences: &[AgentPresence],
    engine_id: &str,
    surface: agent_catalog::Surface,
) -> Result<(), String> {
    let entry = agent_catalog::find(engine_id).ok_or_else(|| "未知引擎".to_string())?;
    if !entry.integration.supports_chat() {
        return Err(format!("{}：{}，还接不了对话", entry.label, entry.notes));
    }
    let presence = presences.iter().find(|presence| presence.id == engine_id);
    // 分支先判：选了命令行但本机没装，要说的是「装上命令行」，不是「未安装整个智能体」。
    if let Some(presence) = presence {
        if let Err(refusal) = agent_catalog::route(entry, presence, surface) {
            return Err(refusal.message(entry.label));
        }
    }
    match presence {
        Some(presence) if presence.ready() => Ok(()),
        Some(presence) if !presence.missing.is_empty() => Err(format!(
            "{}：缺 {}",
            entry.label,
            presence.missing.join("、")
        )),
        _ => Err(format!(
            "{}：未安装（{}）",
            entry.label,
            install_label(entry.install)
        )),
    }
}

fn chat_launch_detail(
    entry: &agent_catalog::AgentEntry,
    presence: &AgentPresence,
) -> Option<String> {
    if let Some(path) = &presence.acp {
        return Some(format!("ACP · {}", path.display()));
    }
    let preset = entry
        .integration
        .preset()
        .and_then(acp_core::preset_by_id)?;
    let fallback = acp_core::launch_fallback(&preset.profile)?;
    Some(format!("ACP · npx 回退 · {}", fallback.program))
}

fn options_dto(options: &[Value]) -> Vec<OptionDto> {
    let controls = agent_catalog::controls_from_options(options);
    let mut out = Vec::new();
    // 展示顺序跟着写入顺序：先模型，再思考强度，最后交互模式。
    for option in [controls.model, controls.effort, controls.mode] {
        let Some(option) = option else { continue };
        out.push(OptionDto {
            id: option.id,
            name: option.name,
            kind: option_kind(option.kind).into(),
            current: option.current,
            choices: option
                .choices
                .into_iter()
                .map(|choice| ChoiceDto {
                    value: choice.value,
                    label: choice.label,
                    group: choice.group,
                    group_id: choice.group_id,
                    description: choice.description,
                })
                .collect(),
        });
    }
    for option in controls.other {
        out.push(OptionDto {
            id: option.id,
            name: option.name,
            kind: option_kind(option.kind).into(),
            current: option.current,
            choices: option
                .choices
                .into_iter()
                .map(|choice| ChoiceDto {
                    value: choice.value,
                    label: choice.label,
                    group: choice.group,
                    group_id: choice.group_id,
                    description: choice.description,
                })
                .collect(),
        });
    }
    out
}

/// DeepSeek Harness 的已保存会话也要跟随桌面 profile 更新模型目录，不能让旧缓存留在对话选择器。
fn filter_session_options(engine_id: &str, options: &mut [OptionDto]) -> bool {
    if engine_id != "dsh" {
        return false;
    }
    let previous = options.to_vec();
    for option in options.iter_mut().filter(|option| option.kind == "model") {
        let mut raw = vec![serde_json::json!({
            "category": "model",
            "currentValue": option.current,
            "options": option.choices,
        })];
        crate::dsh_models::filter_options(&mut raw);
        if let Some(filtered) = raw.first() {
            option.current = filtered
                .get("currentValue")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            option.choices = filtered
                .get("options")
                .cloned()
                .and_then(|choices| serde_json::from_value(choices).ok())
                .unwrap_or_default();
        }
    }
    options != previous
}

fn present_engine_options(engine_id: &str, mut options: Vec<OptionDto>) -> Vec<OptionDto> {
    filter_session_options(engine_id, &mut options);
    attach_dsh_permission(engine_id, &mut options, None);
    options
}

const DSH_PERMISSION_ID: &str = "permission";
const DSH_PERMISSION_DEFAULT: &str = "workspace-write";

/// 官方 `dsh-base` 用启动环境变量选权限，ACP 的 `set_config_option` 不接受这一项。
fn canonical_dsh_permission(value: &str) -> Option<&'static str> {
    match value {
        "read-only" => Some("read-only"),
        "workspace-write" => Some("workspace-write"),
        "danger-full-access" => Some("danger-full-access"),
        _ => None,
    }
}

fn dsh_permission_choices() -> Vec<ChoiceDto> {
    [
        ("read-only", "只读", "不能改文件，执行前询问"),
        ("workspace-write", "工作区可写", "可以改工作区，执行前询问"),
        ("danger-full-access", "完全访问", "不限制沙箱，也不再询问"),
    ]
    .into_iter()
    .map(|(value, label, description)| ChoiceDto {
        value: value.into(),
        label: label.into(),
        group: None,
        group_id: None,
        description: Some(description.into()),
    })
    .collect()
}

/// 引擎没报 mode 时，给 DeepSeek 补上它启动参数里实际存在的三档权限。
fn attach_dsh_permission(engine_id: &str, options: &mut Vec<OptionDto>, saved: Option<&str>) {
    if engine_id != "dsh" {
        return;
    }
    let current = saved
        .and_then(canonical_dsh_permission)
        .unwrap_or(DSH_PERMISSION_DEFAULT)
        .to_string();
    if let Some(option) = options
        .iter_mut()
        .find(|option| option.id == DSH_PERMISSION_ID)
    {
        option.kind = "mode".into();
        option.current = current;
        option.choices = dsh_permission_choices();
        return;
    }
    if options.iter().any(|option| option.kind == "mode") {
        return;
    }
    options.push(OptionDto {
        id: DSH_PERMISSION_ID.into(),
        name: "权限".into(),
        kind: "mode".into(),
        current,
        choices: dsh_permission_choices(),
    });
}

fn option_kind(kind: OptionKind) -> &'static str {
    match kind {
        OptionKind::Model => "model",
        OptionKind::Effort => "effort",
        OptionKind::Mode => "mode",
        OptionKind::Other => "other",
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

/// 会话的工作区要变成引擎能用的 cwd。
///
/// ACP 要求绝对路径（`cwd must be an absolute path`），而新会话默认没选工作区，
/// 空值会直接被引擎拒绝。空值落到当前通道的默认工作区，相对路径补成绝对路径，并确认目录
/// 真的存在 —— 否则错误会以「RPC 调用失败」的形式冒出来，看不出是路径的问题。
fn resolve_workspace(paths: &StoragePaths, workspace: &str) -> Result<PathBuf, String> {
    let trimmed = workspace.trim();
    let base = if trimmed.is_empty() {
        paths.default_workspace()
    } else {
        PathBuf::from(trimmed)
    };
    let absolute = if base.is_absolute() {
        base
    } else {
        std::env::current_dir()
            .map_err(|error| format!("拿不到当前目录：{error}"))?
            .join(base)
    };
    if !absolute.is_dir() {
        return Err(format!("工作区不存在：{}", absolute.display()));
    }
    Ok(absolute)
}

fn title_from(text: &str) -> String {
    let line = text
        .lines()
        .find(|line| !line.trim().is_empty())
        .unwrap_or("新会话")
        .trim();
    let mut title = String::new();
    for character in line.chars().take(24) {
        title.push(character);
    }
    if line.chars().count() > 24 {
        title.push('…');
    }
    if title.is_empty() {
        "新会话".into()
    } else {
        title
    }
}

fn clip(text: &str, limit: usize) -> String {
    let trimmed = text.trim();
    if trimmed.chars().count() <= limit {
        return trimmed.to_string();
    }
    format!("{}…", trimmed.chars().take(limit).collect::<String>())
}

fn apply_transcript(workspace: &str, tool: &mut journal::ToolCall) -> bool {
    let Some(hit) = claude_transcript::find(workspace, &tool.call_id) else {
        return false;
    };
    let before = (tool.input.clone(), tool.output.clone());
    journal::merge_transcript(tool, &hit.name, hit.input, hit.output, hit.failed);
    before != (tool.input.clone(), tool.output.clone())
}

fn session_mut<'a>(model: &'a mut Model, id: &str) -> Result<&'a mut Session, String> {
    model
        .sessions
        .iter_mut()
        .find(|session| session.id == id)
        .ok_or_else(|| "会话不存在".into())
}

fn busy(phase: &str) -> bool {
    matches!(
        phase,
        "starting" | "composing" | "tool" | "waiting_permission" | "cancelling"
    )
}

fn dsh_running_tools(session: &Session) -> impl Iterator<Item = (&str, bool)> {
    let last_user = session
        .messages
        .iter()
        .rposition(|message| message.kind == "user");
    session
        .messages
        .iter()
        .enumerate()
        .filter_map(move |(index, message)| {
            let tool = message.tool.as_ref()?;
            (session.engine_id == "dsh"
                && session.connected
                && tool.state == "running"
                && session.tools.get(&tool.call_id) == Some(&message.id))
            .then_some((
                message.id.as_str(),
                last_user.is_some_and(|user| index > user),
            ))
        })
}

fn dsh_has_running_tools(session: &Session) -> bool {
    dsh_running_tools(session).next().is_some()
}

/// 从引擎给的候选里挑一个来回。允许时优先「只这一次」，拒绝时优先「只拒这一次」。
fn pick_option(options: &[Value], allow: bool) -> Option<String> {
    let wanted = if allow { "allow_once" } else { "reject_once" };
    options.iter().find_map(|option| {
        let kind = option.get("kind").and_then(Value::as_str)?;
        let id = option.get("optionId").and_then(Value::as_str)?;
        (kind == wanted && !id.is_empty()).then(|| id.to_string())
    })
}

fn tool_summary(input: Option<&Value>) -> String {
    let Some(value) = input else {
        return String::new();
    };
    if let Some(text) = value.as_str() {
        return text.trim().to_string();
    }
    for key in [
        "command",
        "path",
        "file_path",
        "filePath",
        "pattern",
        "query",
        "url",
        "title",
    ] {
        if let Some(text) = value.get(key).and_then(Value::as_str) {
            let text = text.trim();
            if !text.is_empty() {
                return text.to_string();
            }
        }
    }
    String::new()
}

fn stop_text(stop: &StopReasonKind) -> String {
    match stop {
        StopReasonKind::EndTurn => "已完成".into(),
        StopReasonKind::MaxTokens => "输出达到上限".into(),
        StopReasonKind::Refusal => "引擎拒绝了这次请求".into(),
        StopReasonKind::Cancelled => String::new(),
        StopReasonKind::MaxTurnRequests => "达到最大回合数".into(),
        StopReasonKind::Unknown(other) => format!("结束原因：{other}"),
    }
}

#[tauri::command]
fn snapshot(store: State<Store>) -> Snapshot {
    store.snapshot()
}

#[tauri::command]
fn default_workspace(paths: State<StoragePaths>) -> String {
    paths.default_workspace().to_string_lossy().into_owned()
}

fn dsh_event_root(store: &Store, conversation_id: &str, live: bool) -> Result<String, String> {
    let model = store.model.lock().expect("model");
    let session = model
        .sessions
        .iter()
        .find(|session| session.id == conversation_id && session.engine_id == "dsh")
        .ok_or("没有找到 DeepSeek 对话")?;
    if live && !session.connected {
        return Err("DeepSeek 会话已断开".into());
    }
    session
        .acp_session_id
        .clone()
        .ok_or_else(|| "DeepSeek 会话尚未建立".into())
}

#[tauri::command]
async fn claude_child_messages(
    store: State<'_, Store>,
    conversation_id: String,
    call_id: String,
) -> Result<Vec<MessageDto>, String> {
    let (workspace, engine_session) = {
        let mut model = store.model.lock().expect("model");
        let session = session_mut(&mut model, &conversation_id)?;
        if session.engine_id != "claude" || !session.messages.iter().any(|message| {
            message.tool.as_ref().is_some_and(|tool| {
                tool.call_id == call_id && tool.background_task_kind.as_deref() == Some("subagent")
            })
        }) {
            return Err("当前对话里没有这个子智能体".into());
        }
        (session.workspace.clone(), session.acp_session_id.clone().ok_or("无原生会话记录")?)
    };
    tokio::task::spawn_blocking(move || claude_transcript::child_messages(&workspace, &engine_session, &call_id))
        .await
        .map_err(|error| format!("读取子智能体记录失败：{error}"))
}

#[tauri::command]
fn dsh_events(
    store: State<Store>,
    paths: State<StoragePaths>,
    conversation_id: String,
    child_id: Option<String>,
    offset: u64,
) -> Result<dsh_observer::Page, String> {
    let engine_store = paths.engine_store();
    let root = dsh_event_root(&store, &conversation_id, false)?;
    let owner = child_id.as_deref().unwrap_or(&root);
    dsh_observer::verify_owner(&engine_store, &root, owner)?;
    dsh_observer::read(&engine_store, owner, offset)
}

#[tauri::command]
fn stop_dsh_job(
    store: State<Store>,
    paths: State<StoragePaths>,
    conversation_id: String,
    child_id: Option<String>,
    job_id: String,
) -> Result<(), String> {
    let engine_store = paths.engine_store();
    let root = dsh_event_root(&store, &conversation_id, true)?;
    let owner = child_id.as_deref().unwrap_or(&root);
    dsh_observer::verify_owner(&engine_store, &root, owner)?;
    dsh_observer::request_stop(&engine_store, owner, &job_id)
}

#[tauri::command]
fn stop_dsh_child(
    store: State<Store>,
    paths: State<StoragePaths>,
    conversation_id: String,
    child_id: String,
) -> Result<(), String> {
    let root = dsh_event_root(&store, &conversation_id, true)?;
    dsh_observer::request_stop_child(&paths.engine_store(), &root, &child_id)
}

#[tauri::command]
async fn delete_conversation(
    app: AppHandle,
    store: State<'_, Store>,
    backend: State<'_, AgentBackend>,
    conversation_id: String,
) -> Result<Snapshot, String> {
    let engine_id = {
        let mut model = store.model.lock().expect("model");
        let session = session_mut(&mut model, &conversation_id)?;
        if busy(&session.phase) {
            return Err("请先停止当前回复，再删除对话。".into());
        }
        let engine_id = session.engine_id.clone();
        store
            .journal
            .lock()
            .expect("journal")
            .delete(&conversation_id)?;
        model.sessions.retain(|item| item.id != conversation_id);
        model.requests.retain(|_, (id, _)| id != &conversation_id);
        engine_id
    };
    backend.close(&engine_id, &conversation_id).await;
    let snapshot = store.snapshot();
    let _ = app.emit("conversation://snapshot", &snapshot);
    Ok(snapshot)
}

/// 重新探测本机装了哪些智能体（设置页的「刷新」）。
#[tauri::command]
fn refresh_agents(store: State<Store>) -> Snapshot {
    let presences = agent_catalog::probe_all();
    *store.presences.lock().expect("presences") = presences;
    store.snapshot()
}

/// 安装或更新目录中已核实的智能体。操作完成后重新检测本机。
#[tauri::command]
async fn install_agent(
    app: AppHandle,
    store: State<'_, Store>,
    paths: State<'_, StoragePaths>,
    engine_id: String,
    update: Option<bool>,
) -> Result<Snapshot, String> {
    let entry = agent_catalog::find(&engine_id).ok_or("未知引擎")?;
    let presence = store.presence(&engine_id);
    agent_packages::install(entry, presence.as_ref(), &paths, update.unwrap_or(false)).await?;
    let presences = agent_catalog::probe_all();
    let installed = presences
        .iter()
        .any(|item| item.id == entry.id && (item.cli.is_some() || item.app.is_some()));
    *store.presences.lock().expect("presences") = presences;
    let snapshot = store.snapshot();
    let _ = app.emit("conversation://snapshot", &snapshot);
    if !installed {
        return Err(format!(
            "{} 的安装程序已结束，但还未找到可执行文件。",
            entry.label
        ));
    }
    Ok(snapshot)
}

#[tauri::command]
async fn agent_versions(
    store: State<'_, Store>,
    paths: State<'_, StoragePaths>,
    engine_id: String,
) -> Result<agent_packages::AgentVersions, String> {
    let entry = agent_catalog::find(&engine_id).ok_or("未知引擎")?;
    let presence = store.presence(&engine_id);
    Ok(agent_packages::versions(entry, presence.as_ref(), &paths).await)
}

impl Store {
    /// 只读地拿一条本机探测结果。
    fn presence(&self, engine_id: &str) -> Option<AgentPresence> {
        self.presences
            .lock()
            .expect("presences")
            .iter()
            .find(|presence| presence.id == engine_id)
            .cloned()
    }
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct HandshakeDto {
    engine_id: String,
    ok: bool,
    protocol_version: Option<u32>,
    agent_name: Option<String>,
    steps: Vec<String>,
    error: Option<String>,
}

/// Debug 浮窗的「握手自检」：把 connect → initialize → session/new 走一遍，
/// 每一步的结果都写成人话返回，不用看后端日志也能判断卡在哪。
#[tauri::command]
async fn debug_handshake(
    store: State<'_, Store>,
    backend: State<'_, AgentBackend>,
    paths: State<'_, StoragePaths>,
    engine_id: String,
) -> Result<HandshakeDto, String> {
    let entry = agent_catalog::find(&engine_id).ok_or_else(|| "未知引擎".to_string())?;
    let presence = store.presence(&engine_id);
    let mut steps = vec![
        format!(
            "目录：{}（{} · {}）",
            entry.label,
            entry.vendor,
            entry.tier.label()
        ),
        format!("通道：{}", integration_label(entry.integration)),
        format!("安装方式：{}", install_label(entry.install)),
    ];
    match &presence {
        Some(presence) => {
            if let Some(acp) = &presence.acp {
                steps.push(format!("已找到对话程序：{}", acp.display()));
            }
            if let Some(cli) = &presence.cli {
                steps.push(format!("已找到 CLI：{}", cli.display()));
            }
            if let Some(app) = &presence.app {
                steps.push(format!("已找到应用：{}", app.display()));
            }
            if !presence.missing.is_empty() {
                steps.push(format!("缺命令：{}", presence.missing.join("、")));
            }
        }
        None => steps.push("没有这条目录记录".into()),
    }
    if let Some(preset) = entry.integration.preset() {
        match agent::launch_diagnostic(&engine_id, preset) {
            Ok(launch) => {
                let arguments = if launch.args.is_empty() {
                    String::new()
                } else {
                    format!(" {}", launch.args.join(" "))
                };
                steps.push(format!(
                    "实际 ACP 启动：{} · {}{}",
                    launch.source, launch.program, arguments
                ));
                steps.push(format!(
                    "适配器版本：{}",
                    launch.version.as_deref().unwrap_or("未知")
                ));
            }
            Err(error) => steps.push(format!("启动解析失败 [{}]：{}", error.category(), error)),
        }
    }
    if !entry.integration.supports_chat() {
        return Ok(HandshakeDto {
            engine_id,
            ok: false,
            protocol_version: None,
            agent_name: None,
            steps,
            error: Some("这条通道还没接对话，只登记安装状态".into()),
        });
    }
    let key = format!("debug-{}", now_ms());
    let cwd = paths.probe_workspace();
    match backend
        .open(
            &engine_id,
            &key,
            &cwd,
            PermissionPolicy::DenyAll,
            agent_catalog::Surface::Chat,
        )
        .await
    {
        Ok(opened) => {
            steps.push(format!(
                "initialize 通过：协议 v{}",
                opened.info.protocol_version
            ));
            steps.push(format!("session/new 建好：{}", opened.view.acp_session_id));
            steps.push(format!(
                "可恢复：load={} resume={}",
                opened.view.supports_load_session, opened.view.supports_resume_session
            ));
            steps.push(format!(
                "configOptions：{} 项",
                opened.view.config_options.len()
            ));
            Ok(HandshakeDto {
                engine_id,
                ok: true,
                protocol_version: Some(opened.info.protocol_version),
                agent_name: opened.info.agent_name.clone(),
                steps,
                error: None,
            })
        }
        Err(error) => Ok(HandshakeDto {
            steps: {
                steps.push(format!("故障类别：{}", error.category()));
                steps
            },
            engine_id,
            ok: false,
            protocol_version: None,
            agent_name: None,
            error: Some(error.to_string()),
        }),
    }
}

/// 新建会话前先问清「用哪个模型、多大思考强度」，可这些档位只有会话建好之后才由引擎报出来。
///
/// 这里开一个用完就关的临时会话，把 `configOptions` 读成人话返回：不发 prompt、不留对话。
/// 弹窗打开时调一次，按引擎缓存，所以一个引擎只会为此多起一轮 session/new。
#[tauri::command]
async fn engine_options(
    app: AppHandle,
    store: State<'_, Store>,
    backend: State<'_, AgentBackend>,
    paths: State<'_, StoragePaths>,
    engine_id: String,
    force_refresh: Option<bool>,
) -> Result<Vec<OptionDto>, String> {
    if force_refresh.unwrap_or(false) {
        let options = backend
            .refresh_options(&engine_id, &paths.probe_workspace())
            .await
            .map_err(|error| error.to_string())?;
        let catalog = present_engine_options(&engine_id, options_dto(&options));
        store
            .model
            .lock()
            .expect("model")
            .engine_catalogs
            .insert(engine_id, catalog.clone());
        let _ = app.emit("conversation://snapshot", store.snapshot());
        return Ok(catalog);
    }
    if let Some(catalog) = store
        .model
        .lock()
        .expect("model")
        .engine_catalogs
        .get(&engine_id)
    {
        return Ok(present_engine_options(&engine_id, catalog.clone()));
    }
    let options = backend
        .refresh_options(&engine_id, &paths.probe_workspace())
        .await
        .map_err(|error| error.to_string())?;
    let catalog = present_engine_options(&engine_id, options_dto(&options));
    let mut model = store.model.lock().expect("model");
    if catalog.is_empty() {
        return Ok(catalog);
    }
    Ok(model
        .engine_catalogs
        .entry(engine_id)
        .or_insert(catalog)
        .clone())
}

/// `/` 菜单要的指令清单结果。
///
/// 「引擎没申报」和「等到点了引擎也没回话」是两件事：前者能说「这个智能体没有 `/` 指令」，
/// 后者只能说「还没回话」。合并成 `null` 就是把没回话当成没指令，界面会替引擎下错结论。
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct CommandRead {
    /// `Some([..])` = 引擎申报了（空数组是「申报了但此刻没有可用指令」）。
    commands: Option<Vec<Value>>,
    /// 等到点了还没开口：这一轮的 `commands: None` 不代表引擎没有指令。
    timed_out: bool,
}

impl CommandRead {
    fn declared(commands: Vec<Value>) -> Self {
        Self {
            commands: Some(commands),
            timed_out: false,
        }
    }

    fn silent() -> Self {
        Self {
            commands: None,
            timed_out: true,
        }
    }
}

fn finish_command_read(session: &mut Session, revision: u64, outcome: &Result<CommandRead, String>) {
    session.commands_loading = false;
    if revision != session.commands_revision {
        return;
    }
    match outcome {
        Ok(read) => {
            if let Some(commands) = &read.commands {
                session.commands = Some(commands.clone());
            }
            session.commands_error = None;
        }
        Err(error) => session.commands_error = Some(error.clone()),
    }
}

/// 给这条对话接上它自己的 ACP 会话：有原生 id 就恢复，没有就新建。
///
/// 重启后打开的历史对话走「恢复」这条：它自己那条会话里才有引擎当年申报的清单，
/// 拿别的会话的清单顶替，界面上就会挂着一条不属于这条对话的指令。
async fn attach(
    backend: &AgentBackend,
    engine_id: &str,
    conversation_key: &str,
    acp_session_id: Option<&str>,
    cwd: &std::path::Path,
) -> Result<Opened, String> {
    let opened = match acp_session_id {
        Some(acp_session_id) => {
            backend
                .resume(
                    engine_id,
                    conversation_key,
                    acp_session_id,
                    cwd,
                    agent_catalog::Surface::Chat,
                )
                .await
        }
        None => {
            backend
                .open(
                    engine_id,
                    conversation_key,
                    cwd,
                    PermissionPolicy::Ask,
                    agent_catalog::Surface::Chat,
                )
                .await
        }
    };
    opened.map_err(|error| format!("无法连接引擎：{}", format_acp_error(&error)))
}

/// 读清单。三条路，按「这条对话有没有自己的 ACP 会话」分：
///
/// - 会话活着：直接读它自己那份（先看缓存，再等一次晚到的推送）。
/// - 重启后打开的历史对话：把它自己那条会话恢复回来再读。恢复不了就明确报错，
///   不借别的会话的清单顶替 —— 那会让界面挂着不属于这条对话的指令。
/// - 新建对话：预热一条候选会话，清单从这条会话读。第一条消息会把它认领过去接着用，
///   所以预热不是白做，引擎那边也不会多出一条空会话。
///
/// 等不到推送时返回 `timed_out`，绝不退回去读某个缓存清单。
async fn read_commands(
    app: &AppHandle,
    store: &Store,
    backend: &AgentBackend,
    paths: &StoragePaths,
    engine_id: &str,
    workspace: &str,
    conversation_id: Option<&str>,
    live: bool,
    force: bool,
) -> Result<CommandRead, String> {
    let cwd = resolve_workspace(paths, workspace)?;
    let saved_id = match (conversation_id, live) {
        (Some(id), false) => store
            .model
            .lock()
            .expect("model")
            .sessions
            .iter()
            .find(|session| session.id == id)
            .and_then(|session| session.acp_session_id.clone()),
        _ => None,
    };
    let key = match (conversation_id, live) {
        (Some(id), true) => id.to_string(),
        (Some(id), false) => {
            let opened = tokio::time::timeout(
                ENGINE_START,
                attach(backend, engine_id, id, saved_id.as_deref(), &cwd),
            )
            .await
            .map_err(|_| "恢复引擎会话超时，请重试。".to_string())??;
            attach_opened(app, id, engine_id, opened)?;
            id.to_string()
        }
        (None, _) => {
            // 这条对话还没有记录，事件流没人接；清单读的是会话缓存，直接放掉。
            drop(
                backend
                    .warm(engine_id, &cwd, agent_catalog::Surface::Chat)
                    .await
                    .map_err(|error| format!("无法连接引擎：{}", format_acp_error(&error)))?,
            );
            AgentBackend::warm_key(engine_id, &cwd)
        }
    };
    if !force {
        if let Some(commands) = backend
            .declared_commands(engine_id, &key)
            .await
            .map_err(|error| format_acp_error(&error))?
        {
            return Ok(CommandRead::declared(commands));
        }
    }
    match backend.wait_for_commands(engine_id, &key, COMMAND_WAIT).await {
        Ok(Some(commands)) => Ok(CommandRead::declared(commands)),
        Ok(None) => Ok(CommandRead::silent()),
        Err(error) => Err(format_acp_error(&error)),
    }
}

/// 输入区 `/` 菜单要的指令清单。
///
/// 清单只认这条对话自己的会话和它自己那份快照：新对话预热一条候选会话，重启打开的
/// 历史对话恢复它自己那条会话。同一智能体同一目录下别的会话的清单也不借来顶替。
#[tauri::command]
async fn session_commands(
    app: AppHandle,
    store: State<'_, Store>,
    backend: State<'_, AgentBackend>,
    paths: State<'_, StoragePaths>,
    engine_id: String,
    workspace: Option<String>,
    conversation_id: Option<String>,
    force_refresh: Option<bool>,
) -> Result<CommandRead, String> {
    let force = force_refresh.unwrap_or(false);
    // 这条对话自己的智能体与目录优先：菜单读的是它自己的会话。
    let gate = conversation_id
        .as_deref()
        .map(|id| connection_gate(&store, id))
        .transpose()?;
    let _connection = match &gate {
        Some(gate) => Some(gate.lock().await),
        None => None,
    };
    let (engine_id, workspace, live, revision) = {
        let mut model = store.model.lock().expect("model");
        match conversation_id
            .as_deref()
            .and_then(|id| model.sessions.iter_mut().find(|session| session.id == id))
        {
            Some(session) => {
                session.commands_loading = true;
                session.commands_error = None;
                (
                    session.engine_id.clone(),
                    session.workspace.clone(),
                    session.connected,
                    session.commands_revision,
                )
            }
            None if conversation_id.is_none() => (engine_id, workspace.unwrap_or_default(), false, 0),
            None => return Err("对话不存在".into()),
        }
    };
    if conversation_id.is_some() {
        // 先把「读取中」发出去，菜单不会停在上一轮的空态上。
        let _ = app.emit("conversation://snapshot", store.snapshot());
    }
    let outcome = read_commands(
        &app,
        store.inner(),
        backend.inner(),
        paths.inner(),
        &engine_id,
        &workspace,
        conversation_id.as_deref(),
        live,
        force,
    )
    .await;
    if let Some(id) = &conversation_id {
        let presences = store.presences.lock().expect("presences").clone();
        let mut model = store.model.lock().expect("model");
        if let Some(session) = model.sessions.iter_mut().find(|session| session.id == *id) {
            finish_command_read(session, revision, &outcome);
            store.checkpoint(session, true);
        }
        let snapshot = model.snapshot(&presences);
        drop(model);
        let _ = app.emit("conversation://snapshot", snapshot);
    }
    outcome
}

fn connection_gate(store: &Store, conversation_id: &str) -> Result<Arc<tokio::sync::Mutex<()>>, String> {
    let mut model = store.model.lock().expect("model");
    Ok(session_mut(&mut model, conversation_id)?.connection_gate.clone())
}

/// 为已有对话重新读取当前 ACP 会话选项，修复历史会话中缺失或过期的模型目录。
/// 探测在独立 ACP 进程中进行，不打断当前会话；只有拿到有效模型候选后才写回。
#[tauri::command]
async fn refresh_session_options(
    app: AppHandle,
    store: State<'_, Store>,
    backend: State<'_, AgentBackend>,
    paths: State<'_, StoragePaths>,
    conversation_id: String,
) -> Result<Vec<OptionDto>, String> {
    let (engine_id, previous) = {
        let model = store.model.lock().expect("model");
        let session = model
            .sessions
            .iter()
            .find(|session| session.id == conversation_id)
            .ok_or_else(|| "会话不存在".to_string())?;
        if model.engine_catalogs.contains_key(&session.engine_id) {
            return Ok(model.session_options(session));
        }
        (session.engine_id.clone(), session.options.clone())
    };
    let raw = backend
        .refresh_options(&engine_id, &paths.probe_workspace())
        .await
        .map_err(|error| format!("刷新会话模型失败：{error}"))?;
    let mut refreshed = options_dto(&raw);
    filter_session_options(&engine_id, &mut refreshed);
    let Some(fresh_model) = refreshed
        .iter()
        .find(|option| option.kind == "model" && !option.choices.is_empty())
    else {
        return Err("智能体没有返回可用模型，原对话设置已保留".into());
    };
    let presences = store.presences.lock().expect("presences").clone();
    let mut model = store.model.lock().expect("model");
    if model.engine_catalogs.contains_key(&engine_id) {
        let session = model
            .sessions
            .iter()
            .find(|session| session.id == conversation_id)
            .ok_or("会话已不存在")?;
        return Ok(model.session_options(session));
    }
    let session = model
        .sessions
        .iter_mut()
        .find(|session| session.id == conversation_id)
        .ok_or_else(|| "会话已不存在".to_string())?;
    if busy(&session.phase) || session.options != previous {
        return Ok(session.options.clone());
    }
    if let Some(existing) = session
        .options
        .iter_mut()
        .find(|option| option.kind == "model")
    {
        let current = existing.current.clone();
        *existing = fresh_model.clone();
        if existing
            .choices
            .iter()
            .any(|choice| choice.value == current)
        {
            existing.current = current;
        }
    } else {
        session.options.push(fresh_model.clone());
    }
    store.checkpoint(session, true);
    let refreshed = session.options.clone();
    let snapshot = model.snapshot(&presences);
    drop(model);
    let _ = app.emit("conversation://snapshot", snapshot);
    Ok(refreshed)
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct SubmitInput {
    request_id: String,
    text: String,
    conversation_id: Option<String>,
    workspace: Option<String>,
    engine_id: Option<String>,
    /// 用户给他选的启动方式（`chat` | `cli`）。缺省按内置对话，老前端不发也能跑。
    surface: Option<String>,
    /// 新会话一连上就先套用的档位（选项 id → 取值）。
    ///
    /// 引擎默认档不一定可用（本机 claude 默认 `balanced[1m]` 在代理侧不存在），
    /// 等第一条消息报错再让用户手点一次太折腾，所以新建会话时先按上次的选择切好。
    option_prefs: Option<std::collections::HashMap<String, String>>,
}

#[tauri::command]
async fn submit_turn(
    app: AppHandle,
    store: State<'_, Store>,
    backend: State<'_, AgentBackend>,
    paths: State<'_, StoragePaths>,
    input: SubmitInput,
) -> Result<Snapshot, String> {
    let text = input.text.trim().to_string();
    if text.is_empty() {
        return Err("输入为空".into());
    }
    let gate = input
        .conversation_id
        .as_deref()
        .map(|id| connection_gate(&store, id))
        .transpose()?;
    let _connection = match &gate {
        Some(gate) => Some(gate.lock().await),
        None => None,
    };
    let surface = input
        .surface
        .as_deref()
        .and_then(agent_catalog::Surface::parse)
        .unwrap_or(agent_catalog::Surface::Chat);
    if let Some(mode) = input
        .option_prefs
        .as_ref()
        .and_then(|prefs| prefs.get(DSH_PERMISSION_ID))
        .cloned()
    {
        // 在记下用户消息之前重连，这样恢复编号仍按断开后的状态计算。
        stage_dsh_permission_for_send(&store, &backend, &mode).await?;
    }
    let presences = store.presences.lock().expect("presences").clone();
    let (conversation_id, engine_id, workspace, turn_id, resume_id, _new_connection) = {
        let mut model = store.model.lock().expect("model");
        if model.sessions.iter().any(|session| {
            session.messages.iter().any(|message| {
                message.request_id.as_deref() == Some(&input.request_id)
                    && message.delivery_state.as_deref() != Some("failed")
            })
        }) {
            let snapshot = model.snapshot(&presences);
            drop(model);
            return Ok(snapshot);
        }
        if model.requests.contains_key(&input.request_id) {
            let failed_before = model.sessions.iter().any(|session| {
                session.messages.iter().any(|message| {
                    message.request_id.as_deref() == Some(input.request_id.as_str())
                        && message.delivery_state.as_deref() == Some("failed")
                })
            });
            if failed_before {
                model.requests.remove(&input.request_id);
            } else {
                let snapshot = model.snapshot(&presences);
                drop(model);
                return Ok(snapshot);
            }
        }
        let mut session = match &input.conversation_id {
            Some(id) => {
                let session = session_mut(&mut model, id)?;
                if busy(&session.phase) || claude_has_running_tasks(session) {
                    return Err("这一会话还在运行".into());
                }
                session.clone()
            }
            None => {
                // 没选目录就使用默认工作区：系统目录选择框不在发送时弹出，
                // 取消一次还会把刚写的消息闷掉。会话里直接记真实路径，标题下面看得见。
                let workspace =
                    resolve_workspace(&paths, input.workspace.as_deref().unwrap_or(""))?;
                let engine_id = input.engine_id.clone().unwrap_or_default();
                chat_engine(&presences, &engine_id, surface)?;
                let id = format!("c{}-{}", now_ms(), input.request_id);
                Session::new(id, workspace.display().to_string(), engine_id)
            }
        };
        let turn_id = format!("t{}-{}", now_ms(), model.requests.len() + 1);
        let (conversation_id, engine_id, workspace, resume_id) = {
            chat_engine(&presences, &session.engine_id, surface)?;
            if session.title == "新会话" {
                session.title = title_from(&text);
            }
            session.draft.clear();
            session.permission = None;
            session.notice = None;
            session.stream_id = None;
            session.thought_id = None;
            if !session.connected {
                session.tools.clear();
                session.pump_turn_id = None;
            }
            session.phase = "starting".into();
            if session.connected {
                session.orb = "breathing".into();
                session.phase_label = "正在发送".into();
            } else {
                session.orb = "connecting".into();
                session.phase_label = "正在连接引擎".into();
            }
            session.turn_id = Some(turn_id.clone());
            session.started_at = Some(now_ms());
            session.turn_completed_at = None;
            let user_message_id = session.push_message("user", text.clone());
            if let Some(message) = session.message_mut(&user_message_id) {
                message.request_id = Some(input.request_id.clone());
                message.delivery_state = Some("sending".into());
            }
            session.pending_prompt_id = Some(input.request_id.clone());
            session.pending_prompt_text = Some(text.clone());
            session.pending_prompt_submitted = false;
            // A live session is reused by resume_session too. Keeping the saved
            // ID here avoids session/new if the engine lost its live mapping.
            let resume_id = session.acp_session_id.clone();
            (
                session.id.clone(),
                session.engine_id.clone(),
                session.workspace.clone(),
                resume_id,
            )
        };
        // 确认用户消息已保存，再向引擎发送。
        let new_connection = if let Some(existing) = &input.conversation_id {
            store.persist(&mut session)?;
            *session_mut(&mut model, existing)? = session;
            None
        } else {
            let guard = session
                .connection_gate
                .clone()
                .try_lock_owned()
                .expect("a new conversation has no other connection owner");
            store.journal.lock().expect("journal").insert(&session)?;
            session.last_checkpoint = Some(Instant::now());
            model.sessions.insert(0, session);
            Some(guard)
        };
        model.requests.insert(
            input.request_id.clone(),
            (conversation_id.clone(), turn_id.clone()),
        );
        let snapshot = model.snapshot(&presences);
        drop(model);
        let _ = app.emit("conversation://snapshot", snapshot);
        (conversation_id, engine_id, workspace, turn_id, resume_id, new_connection)
    };

    // 会话里的工作区是上一轮存下的字符串，这一轮发之前重新确认一次：目录可能在这期间
    // 被删掉或被换掉，早一步拦住能给出「工作区不存在」，而不是让引擎抛 RPC 错误。
    let cwd = match resolve_workspace(&paths, &workspace) {
        Ok(path) => path,
        Err(error) => return Err(fail_turn(&app, &conversation_id, error)),
    };
    // 恢复不成、只能开新会话时给用户一句交代：先前消息还在，但引擎侧上下文是从本轮开始的。
    let mut context_reset: Option<&str> = None;
    // `/` 菜单读清单时已经按「智能体 + 目录」预热过一条会话，这条对话的第一条消息要接着
    // 用它：再新建一条等于预热白做，引擎那边还会多出一条空会话。
    let adopted = match resume_id.as_deref() {
        Some(_) => None,
        None => backend.adopt(&engine_id, &cwd, &conversation_id).await,
    };
    let resume_id = resume_id.or(adopted);
    let opened = match tokio::time::timeout(ENGINE_START, async {
        match resume_id.as_deref() {
            Some(id) => {
                let result = backend
                    .resume(&engine_id, &conversation_id, id, &cwd, surface)
                    .await;
                // 发送时允许显式开启新上下文，并在下方向用户说明。
                let unsupported =
                    matches!(&result, Err(acp_core::AcpError::UnsupportedCapability(_)));
                if unsupported
                    || (engine_id == "dsh"
                        && matches!(&result,
                            Err(acp_core::AcpError::Rpc { method, message })
                            if method == "session/resume" && message.contains("has no configured model")
                        ))
                {
                    // DSH resolves its recorded model during resume, before it accepts set_config_option.
                    let opened = backend
                        .open(
                            &engine_id,
                            &conversation_id,
                            &cwd,
                            PermissionPolicy::Ask,
                            surface,
                        )
                        .await?;
                    context_reset = Some(if unsupported {
                        "这个智能体不支持恢复会话，已用一条新会话继续。先前消息仍可查看，模型上下文从本轮开始。"
                    } else {
                        "当前配置中找不到旧会话使用的模型，已用当前模型继续。先前消息仍可查看，模型上下文从本轮开始。"
                    });
                    Ok(opened)
                } else {
                    result
                }
            }
            None => {
                backend
                    .open(
                        &engine_id,
                        &conversation_id,
                        &cwd,
                        PermissionPolicy::Ask,
                        surface,
                    )
                    .await
            }
        }
    })
    .await
    {
        Ok(Ok(opened)) => opened,
        Ok(Err(error)) => {
            let message = if resume_id.is_some() {
                format!(
                    "无法恢复引擎会话：{}（故障类别：{}）",
                    error,
                    error.category()
                )
            } else {
                format_acp_error(&error)
            };
            return Err(fail_turn(&app, &conversation_id, message));
        }
        Err(_) => {
            backend.close(&engine_id, &conversation_id).await;
            return Err(fail_turn(
                &app,
                &conversation_id,
                "连接引擎或建立会话超时，请重试。".into(),
            ));
        }
    };
    let mut prefs = input.option_prefs.unwrap_or_default();
    let dsh_model = if engine_id == "dsh" {
        options_dto(&opened.view.config_options)
            .into_iter()
            .find(|option| option.kind == "model" && !option.choices.is_empty())
    } else {
        None
    };
    if engine_id == "dsh" && dsh_model.is_none() {
        backend.close(&engine_id, &conversation_id).await;
        return Err(fail_turn(
            &app,
            &conversation_id,
            "DeepSeek 未返回可用模型".into(),
        ));
    }
    if let Some(model) = &dsh_model {
        let selected = prefs
            .entry(model.id.clone())
            .or_insert_with(|| model.current.clone());
        if !model.choices.iter().any(|choice| choice.value == *selected) {
            *selected = model.current.clone();
        }
    }
    let mut latest = None;
    for (option_id, value) in crate::agent::ordered_prefs(&opened.view.config_options, &prefs) {
        match tokio::time::timeout(
            SESSION_SETUP,
            backend.set_option(&engine_id, &conversation_id, &option_id, &value),
        )
        .await
        {
            Ok(Ok(options)) => latest = Some(options),
            Ok(Err(error))
                if dsh_model
                    .as_ref()
                    .is_some_and(|model| model.id == option_id) =>
            {
                backend.close(&engine_id, &conversation_id).await;
                return Err(fail_turn(
                    &app,
                    &conversation_id,
                    format!(
                        "无法切换 DeepSeek 模型：{}（故障类别：{}）",
                        error,
                        error.category()
                    ),
                ));
            }
            Ok(Err(error)) => eprintln!(
                "套用 {option_id} = {value} 没成功（故障类别：{}）：{error}",
                error.category()
            ),
            Err(_) => {
                backend.close(&engine_id, &conversation_id).await;
                return Err(fail_turn(
                    &app,
                    &conversation_id,
                    "同步模型或交互模式超时，请重试。".into(),
                ));
            }
        }
    }
    apply_opened(&app, &conversation_id, &opened);
    if let Some(options) = latest {
        set_session_options(&app, &conversation_id, &engine_id, &options);
    }
    // 复用同一个 ACP 会话时引擎不会再推一遍指令清单，缓存里那份得补进快照；
    // 头一次建会话时缓存还是空的，交给下面事件流里的推送。
    if let Ok(Some(commands)) = backend.declared_commands(&engine_id, &conversation_id).await {
        let mut model = store.model.lock().expect("model");
        if let Ok(session) = session_mut(&mut model, &conversation_id) {
            session.commands = Some(commands);
            session.commands_loading = false;
            session.commands_error = None;
        }
    }
    if let Some(note) = context_reset {
        let mut model = store.model.lock().expect("model");
        if let Ok(session) = session_mut(&mut model, &conversation_id) {
            session.push_message("system", note);
            session.context_usage = None;
            store.checkpoint(session, true);
        }
    }
    set_turn_stage(&app, &conversation_id, "正在提交消息");
    let events = {
        let mut model = store.model.lock().expect("model");
        let session = session_mut(&mut model, &conversation_id)?;
        let events = if session.pump_turn_id.is_some() {
            opened.events.resubscribe()
        } else {
            opened.events
        };
        session.pump_turn_id = Some(turn_id.clone());
        events
    };
    if let Err(error) = backend.prompt(&engine_id, &conversation_id, text).await {
        return Err(fail_turn(&app, &conversation_id, format_acp_error(&error)));
    }
    mark_prompt_submitted(&app, &conversation_id, &input.request_id);
    set_turn_stage(&app, &conversation_id, "已发送，等待引擎响应");
    spawn_pump(
        app.clone(),
        conversation_id.clone(),
        engine_id,
        turn_id,
        events,
        true,
    );
    Ok(store.snapshot())
}

fn format_acp_error(error: &acp_core::AcpError) -> String {
    format!("{}（故障类别：{}）", error, error.category())
}

/// 把一条已经接上的会话记进对话。
///
/// 选项是引擎回带的，跟着一起写进快照。清单不在这里抄：它由会话自己的事件流
/// 落到传输层缓存里，调用方随后按同一个 key 去读，抄一份反而会盖住更新的推送。
/// 阶段文案也不改：这次接上是为了读清单或续写，不是正在跑一轮。
fn attach_opened(
    app: &AppHandle,
    conversation_id: &str,
    engine_id: &str,
    opened: Opened,
) -> Result<(), String> {
    let store = app.state::<Store>();
    let presences = store.presences.lock().expect("presences").clone();
    let mut model = store.model.lock().expect("model");
    let session = session_mut(&mut model, conversation_id)?;
    let owner = format!("commands-{}", now_ms());
    session.pump_turn_id = Some(owner.clone());
    session.connected = true;
    session.acp_session_id = Some(opened.view.acp_session_id.clone());
    session.options = options_dto(&opened.view.config_options);
    store.checkpoint(session, true);
    let snapshot = model.snapshot(&presences);
    drop(model);
    let _ = app.emit("conversation://snapshot", snapshot);
    spawn_pump(
        app.clone(),
        conversation_id.into(),
        engine_id.into(),
        owner,
        opened.events,
        false,
    );
    Ok(())
}

fn apply_opened(app: &AppHandle, conversation_id: &str, opened: &Opened) {
    let store = app.state::<Store>();
    let presences = store.presences.lock().expect("presences").clone();
    let mut model = store.model.lock().expect("model");
    if let Some(session) = model
        .sessions
        .iter_mut()
        .find(|session| session.id == conversation_id)
    {
        if session.acp_session_id.as_deref() != Some(opened.view.acp_session_id.as_str()) {
            session.commands = None;
        }
        session.connected = true;
        session.acp_session_id = Some(opened.view.acp_session_id.clone());
        session.options = options_dto(&opened.view.config_options);
        session.phase = "starting".into();
        session.orb = "breathing".into();
        session.phase_label = "正在准备模型和交互模式".into();
        store.checkpoint(session, true);
    }
    let snapshot = model.snapshot(&presences);
    drop(model);
    let _ = app.emit("conversation://snapshot", snapshot);
}

fn set_turn_stage(app: &AppHandle, conversation_id: &str, label: &str) {
    let store = app.state::<Store>();
    if let Ok(session) = session_mut(&mut store.model.lock().expect("model"), conversation_id) {
        session.phase_label = label.into();
    }
    let _ = app.emit("conversation://snapshot", store.snapshot());
}

/// 把换档后引擎回带的选项刷进会话，并广播新快照。
fn set_session_options(
    app: &AppHandle,
    conversation_id: &str,
    engine_id: &str,
    options: &[serde_json::Value],
) {
    let store = app.state::<Store>();
    let presences = store.presences.lock().expect("presences").clone();
    let mut model = store.model.lock().expect("model");
    if let Some(session) = model
        .sessions
        .iter_mut()
        .find(|session| session.id == conversation_id)
    {
        let mut options = options.to_vec();
        if engine_id == "dsh" {
            crate::dsh_models::filter_options(&mut options);
        }
        session.options = options_dto(&options);
        store.checkpoint(session, true);
    }
    let snapshot = model.snapshot(&presences);
    drop(model);
    let _ = app.emit("conversation://snapshot", snapshot);
}

fn fail_turn(app: &AppHandle, conversation_id: &str, message: String) -> String {
    let store = app.state::<Store>();
    let presences = store.presences.lock().expect("presences").clone();
    let mut model = store.model.lock().expect("model");
    if let Some(session) = model
        .sessions
        .iter_mut()
        .find(|session| session.id == conversation_id)
    {
        let pending_id = session.pending_prompt_id.take();
        if let Some(text) = session.pending_prompt_text.take() {
            session.draft = text;
        }
        let uncertain = session.pending_prompt_submitted;
        session.pending_prompt_submitted = false;
        if let Some(request_id) = pending_id {
            if let Some(user_message) = session
                .messages
                .iter_mut()
                .find(|message| message.request_id.as_deref() == Some(request_id.as_str()))
            {
                user_message.delivery_state =
                    Some(if uncertain { "uncertain" } else { "failed" }.into());
            }
        }
        session.phase = "failed".into();
        session.connected = false;
        session.pump_turn_id = None;
        session.orb = "breathing".into();
        session.phase_label = String::new();
        session.end_turn_clock();
        session.permission = None;
        session.inquiry = None;
        session.notice = Some(if uncertain {
            format!(
                "{message} 本轮消息可能已被引擎接收；草稿已恢复，请确认后再发送，避免重复执行。"
            )
        } else {
            message.clone()
        });
        store.checkpoint(session, true);
    }
    let snapshot = model.snapshot(&presences);
    drop(model);
    let _ = app.emit("conversation://snapshot", snapshot);
    message
}

fn mark_prompt_submitted(app: &AppHandle, conversation_id: &str, request_id: &str) {
    let store = app.state::<Store>();
    let presences = store.presences.lock().expect("presences").clone();
    let mut model = store.model.lock().expect("model");
    if let Some(session) = model
        .sessions
        .iter_mut()
        .find(|session| session.id == conversation_id)
    {
        session.pending_prompt_submitted = true;
        if let Some(message) = session
            .messages
            .iter_mut()
            .find(|message| message.request_id.as_deref() == Some(request_id))
        {
            message.delivery_state = Some("sent".into());
        }
        store.checkpoint(session, true);
    }
    let snapshot = model.snapshot(&presences);
    drop(model);
    let _ = app.emit("conversation://snapshot", snapshot);
}

/// 应用退出时无法确认 prompt 终态。启动后恢复原文，并用持久化提交标记区分安全重试与结果不明。
fn recover_pending_prompt(session: &mut Session) -> bool {
    let Some(text) = session.pending_prompt_text.take() else {
        session.pending_prompt_id = None;
        session.pending_prompt_submitted = false;
        return false;
    };
    let request_id = session.pending_prompt_id.take();
    let uncertain = session.pending_prompt_submitted;
    if let Some(request_id) = request_id {
        if let Some(message) = session
            .messages
            .iter_mut()
            .find(|message| message.request_id.as_deref() == Some(request_id.as_str()))
        {
            message.delivery_state = Some(if uncertain { "uncertain" } else { "failed" }.into());
        }
    }
    session.pending_prompt_submitted = false;
    session.draft = text;
    session.phase = "failed".into();
    session.phase_label.clear();
    session.orb = "breathing".into();
    session.notice = Some(if uncertain {
        "应用上次关闭前，引擎可能已接收本轮消息。草稿已恢复，请确认执行结果后再发送，避免重复执行。"
            .into()
    } else {
        "应用上次关闭前未能提交本轮消息。草稿已恢复，可以重新发送。".into()
    });
    true
}

fn spawn_pump(
    app: AppHandle,
    conversation_id: String,
    engine_id: String,
    turn_id: String,
    mut events: broadcast::Receiver<AcpSessionEvent>,
    observe_turn: bool,
) {
    if observe_turn && engine_id == "claude" {
        watch_claude_background(app.clone(), conversation_id.clone(), turn_id.clone());
    }
    tauri::async_runtime::spawn(async move {
        let first_deadline = tokio::time::Instant::now() + FIRST_PROGRESS;
        let mut waiting_for_progress = true;
        let mut prompt_running = observe_turn;
        loop {
            let deadline = if waiting_for_progress {
                first_deadline
            } else {
                tokio::time::Instant::now() + PUMP_IDLE
            };
            let received = if prompt_running {
                tokio::time::timeout_at(deadline, events.recv()).await
            } else {
                Ok(events.recv().await)
            };
            match received {
                Ok(Ok(event)) => {
                    if !observe_turn
                        && !matches!(&event, AcpSessionEvent::Commands(_) | AcpSessionEvent::Closed { .. })
                    {
                        continue;
                    }
                    waiting_for_progress &= !matches!(
                        &event,
                        AcpSessionEvent::Agent(_) | AcpSessionEvent::PermissionAsked { .. }
                    );
                    let permission_id = match &event {
                        AcpSessionEvent::PermissionAsked { request_id, .. } => {
                            Some(request_id.clone())
                        }
                        _ => None,
                    };
                    let inquiry_id = match &event {
                        AcpSessionEvent::InquiryAsked { request_id, .. } => {
                            Some(request_id.clone())
                        }
                        _ => None,
                    };
                    let closed = matches!(&event, AcpSessionEvent::Closed { .. });
                    let finished = matches!(&event, AcpSessionEvent::PromptFinished(_));
                    let Some(terminal) =
                        apply_event(&app, &conversation_id, &engine_id, &turn_id, event)
                    else {
                        break;
                    };
                    if closed {
                        break;
                    }
                    if finished {
                        prompt_running = false;
                    }
                    if let Some(id) = permission_id {
                        let cancelling = app
                            .state::<Store>()
                            .model
                            .lock()
                            .expect("model")
                            .sessions
                            .iter()
                            .any(|session| {
                                session.id == conversation_id
                                    && session.turn_id.as_deref() == Some(&turn_id)
                                    && session.phase == "cancelling"
                            });
                        if cancelling || terminal {
                            let _ = app
                                .state::<AgentBackend>()
                                .answer(&engine_id, &id, "")
                                .await;
                        }
                    }
                    if terminal {
                        if let Some(id) = inquiry_id {
                            let _ = app
                                .state::<AgentBackend>()
                                .answer_inquiry(&engine_id, &id, None)
                                .await;
                        }
                    }
                }
                // 落后了只丢几条增量，不该把整轮对话掐掉。
                Ok(Err(broadcast::error::RecvError::Lagged(_))) => continue,
                Ok(Err(broadcast::error::RecvError::Closed)) if !observe_turn => {
                    apply_event(
                        &app,
                        &conversation_id,
                        &engine_id,
                        &turn_id,
                        AcpSessionEvent::Closed { reason: "引擎事件通道已关闭".into() },
                    );
                    break;
                }
                failure => {
                    let active = {
                        let store = app.state::<Store>();
                        let model = store.model.lock().expect("model");
                        model.sessions.iter().any(|session| {
                            session.id == conversation_id
                                && session.turn_id.as_deref() == Some(&turn_id)
                        })
                    };
                    if active {
                        let backend = app.state::<AgentBackend>();
                        let _ = backend.cancel(&engine_id, &conversation_id).await;
                        backend.close(&engine_id, &conversation_id).await;
                        let message = match failure {
                            Err(_) if waiting_for_progress => {
                                "引擎在 90 秒内没有返回进度。重试会重新建立引擎会话。"
                            }
                            Err(_) => "引擎长时间没有返回进度。重试会重新建立引擎会话。",
                            _ => "引擎连接中断，请重试。",
                        };
                        fail_turn(&app, &conversation_id, message.into());
                    }
                    break;
                }
            }
        }
    });
}

fn apply_claude_background(
    session: &mut Session,
    agents: &HashMap<String, claude_transcript::BackgroundAgent>,
    live: bool,
) -> bool {
    let mut changed = false;
    for message in &mut session.messages {
        let Some(tool) = message.tool.as_mut() else { continue };
        let Some(agent) = agents.get(&tool.call_id) else { continue };
        let kind = if agent.is_command { "command" } else { "subagent" };
        if tool.background_task_kind.as_deref() != Some(kind) {
            tool.background_task_kind = Some(kind.into());
            changed = true;
        }
        let title = tool.input.get("description").and_then(Value::as_str)
            .filter(|title| !title.trim().is_empty()).unwrap_or(&agent.title);
        if tool.background_agent_title.as_deref() != Some(title) {
            tool.background_agent_title = Some(title.to_string());
            changed = true;
        }
        if let Some((status, output)) = &agent.result {
            let status = match status.as_str() {
                "completed" => "completed",
                "failed" => "failed",
                _ => "cancelled",
            };
            if agent.is_command && tool.exit_code != agent.exit_code {
                tool.exit_code = agent.exit_code;
                changed = true;
            }
            if tool.state == status && &tool.output == output {
                continue;
            }
            if tool.state == "running" || tool.completed_at.is_none() {
                let now = now_ms();
                tool.completed_at = Some(now);
                tool.duration_ms = tool.started_at.map(|start| now.saturating_sub(start));
            }
            tool.state = status.into();
            tool.output = output.clone();
        } else if tool.state == "completed"
            || (live && tool.state == "interrupted")
            || (!live && tool.state == "running")
        {
            // The ACP tool returned a launch receipt. The child is still working.
            tool.state = if live { "running" } else { "interrupted" }.into();
            tool.completed_at = None;
            tool.duration_ms = None;
            if agent.is_command {
                tool.output = agent.progress.clone();
            }
        } else if live && agent.is_command && tool.state == "running" && tool.output != agent.progress {
            tool.output = agent.progress.clone();
        } else {
            continue;
        }
        message.text = journal::row_text(tool, now_ms());
        changed = true;
    }
    changed
}

fn watch_claude_background(app: AppHandle, conversation_id: String, turn_id: String) {
    tauri::async_runtime::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(2));
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            interval.tick().await;
            let store = app.state::<Store>();
            let (workspace, acp_id) = {
                let mut model = store.model.lock().expect("model");
                let Ok(session) = session_mut(&mut model, &conversation_id) else { break };
                if session.pump_turn_id.as_deref() != Some(&turn_id) {
                    break;
                }
                let Some(id) = &session.acp_session_id else { break };
                (session.workspace.clone(), id.clone())
            };
            let agents = tokio::task::spawn_blocking(move || {
                claude_transcript::background_agents(&workspace, &acp_id)
            }).await.unwrap_or_default();
            let (changed, keep_watching) = {
                let mut model = store.model.lock().expect("model");
                let Ok(session) = session_mut(&mut model, &conversation_id) else { break };
                if session.pump_turn_id.as_deref() != Some(&turn_id) {
                    break;
                }
                let changed = apply_claude_background(session, &agents, session.connected);
                if changed {
                    store.checkpoint(session, true);
                }
                let open_background = agents.values().any(|agent| agent.result.is_none());
                (changed, session.connected && (session.turn_id.is_some() || open_background))
            };
            if changed {
                let _ = app.emit("conversation://snapshot", store.snapshot());
            }
            if !keep_watching {
                break;
            }
        }
    });
}

fn claude_has_running_tasks(session: &Session) -> bool {
    session.engine_id == "claude" && session.connected && session.messages.iter().any(|message| {
        message.tool.as_ref().is_some_and(|tool| tool.background_agent_title.is_some() && tool.state == "running")
    })
}

/// 把一条 ACP 事件落到会话上。None 表示已由另一接收任务接管。
fn apply_event(
    app: &AppHandle,
    conversation_id: &str,
    engine_id: &str,
    turn_id: &str,
    event: AcpSessionEvent,
) -> Option<bool> {
    let store = app.state::<Store>();
    let presences = store.presences.lock().expect("presences").clone();
    let mut model = store.model.lock().expect("model");
    let session = model.sessions.iter_mut().find(|session| {
        session.id == conversation_id && session.pump_turn_id.as_deref() == Some(turn_id)
    })?;
    let active_turn = session.turn_id.as_deref() == Some(turn_id);
    if !active_turn
        && matches!(
            &event,
            AcpSessionEvent::PermissionAsked { .. } | AcpSessionEvent::InquiryAsked { .. }
        )
    {
        return Some(true);
    }
    let cancelling = session.phase == "cancelling";
    let terminal = match event {
        AcpSessionEvent::Agent(value) => {
            let previous_turn_tool = value
                .get("call_id")
                .and_then(Value::as_str)
                .and_then(|id| session.tools.get(id))
                .is_some_and(|id| {
                    session
                        .messages
                        .iter()
                        .rev()
                        .take_while(|message| message.kind != "user")
                        .all(|message| &message.id != id)
                });
            apply_agent_event(session, &value, active_turn && !previous_turn_tool);
            false
        }
        AcpSessionEvent::ConfigOptions(options) => {
            let mut options = options;
            if engine_id == "dsh" {
                crate::dsh_models::filter_options(&mut options);
            }
            session.options = options_dto(&options);
            false
        }
        AcpSessionEvent::CurrentMode { id } => {
            for option in &mut session.options {
                if option.kind == "mode" {
                    option.current = id.clone();
                }
            }
            false
        }
        // 引擎每次推的都是全量清单：整份替换，空数组就是「现在没有可用指令」。
        AcpSessionEvent::Commands(commands) => {
            session.commands_revision += 1;
            session.commands = Some(commands);
            session.commands_loading = false;
            session.commands_error = None;
            false
        }
        AcpSessionEvent::PermissionAsked {
            request_id,
            title,
            input,
            options,
        } => {
            if cancelling {
                return Some(true);
            }
            let tool = input
                .as_ref()
                .and_then(|input| input.get("toolName").or_else(|| input.get("tool_name")))
                .and_then(Value::as_str)
                .map(str::to_string)
                .unwrap_or_else(|| title.clone());
            let target = tool_summary(input.as_ref());
            session.permission = Some(Permission {
                id: request_id,
                tool,
                path: if target.is_empty() {
                    title.trim().to_string()
                } else {
                    target
                },
                detail: clip(&title, 200),
                options,
            });
            session.phase = "waiting_permission".into();
            session.orb = "listening".into();
            session.phase_label = "等待你的决定".into();
            false
        }
        AcpSessionEvent::InquiryAsked {
            request_id,
            message,
            fields,
        } => {
            if cancelling {
                return Some(true);
            }
            session.inquiry = Some(Inquiry {
                id: request_id,
                message,
                fields,
            });
            session.phase = "waiting_permission".into();
            session.orb = "listening".into();
            session.phase_label = "等待你的回答".into();
            false
        }
        AcpSessionEvent::InquiryFinished { request_id } => {
            if session
                .inquiry
                .as_ref()
                .is_some_and(|inquiry| inquiry.id == request_id)
            {
                session.inquiry = None;
                if session.phase == "waiting_permission" && session.permission.is_none() {
                    session.phase = "composing".into();
                    session.orb = "composing".into();
                    session.phase_label = "继续".into();
                }
            }
            false
        }
        AcpSessionEvent::PermissionDecided { allowed, .. } => {
            if cancelling || !active_turn {
                return Some(false);
            }
            session.permission = None;
            session.phase = "composing".into();
            session.orb = "composing".into();
            session.phase_label = if allowed {
                "已授权，继续"
            } else {
                "未授权，继续"
            }
            .into();
            false
        }
        AcpSessionEvent::PromptFinished(result) => {
            if !active_turn {
                return Some(false);
            }
            if cancelling {
                mark_interrupted_tools(session);
            }
            if engine_id == "claude" {
                if let Some(id) = &session.acp_session_id {
                    let tasks = claude_transcript::background_agents(&session.workspace, id);
                    apply_claude_background(session, &tasks, !cancelling);
                }
            }
            settle_turn(session, result);
            true
        }
        AcpSessionEvent::Usage(usage) => {
            // 转录提供回合末的估算。引擎上报的完整上下文读数优先。
            if session
                .context_usage
                .is_none_or(|reading| reading.capacity.is_none())
            {
                if let Some(used) = usage
                    .get("contextTokens")
                    .and_then(Value::as_u64)
                    .filter(|n| *n > 0)
                {
                    session.context_usage = Some(ContextUsage {
                        used,
                        capacity: usage
                            .get("contextWindow")
                            .and_then(Value::as_u64)
                            .filter(|n| *n > 0),
                    });
                }
            }
            false
        }
        AcpSessionEvent::Closed { reason } => {
            mark_interrupted_tools(session);
            session.connected = false;
            session.pump_turn_id = None;
            if session.turn_id.is_some() && !active_turn {
                return Some(true);
            }
            session.end_turn_clock();
            session.permission = None;
            session.inquiry = None;
            session.phase = "idle".into();
            session.orb = "breathing".into();
            session.phase_label = String::new();
            session.notice = Some(format!("引擎连接已关闭：{reason}"));
            true
        }
    };
    if cancelling && !terminal {
        session.phase = "cancelling".into();
        session.orb = "working".into();
        session.phase_label = "停止中".into();
    }
    store.checkpoint(session, terminal || !active_turn);
    let snapshot = model.snapshot(&presences);
    drop(model);
    let _ = app.emit("conversation://snapshot", snapshot);
    Some(terminal)
}

fn mark_interrupted_tools(session: &mut Session) {
    for tool in session
        .messages
        .iter_mut()
        .filter_map(|message| message.tool.as_mut())
    {
        if tool.state == "running" {
            tool.state = "interrupted".into();
        }
    }
}

fn settle_turn(session: &mut Session, result: Result<StopReasonKind, String>) {
    let delivery_failed = match &result {
        Err(_) => true,
        Ok(stop) => stop.is_error(),
    };
    let pending_id = session.pending_prompt_id.take();
    if delivery_failed {
        if let Some(text) = session.pending_prompt_text.take() {
            session.draft = text;
        }
    } else {
        session.pending_prompt_text = None;
    }
    session.pending_prompt_submitted = false;
    if let Some(request_id) = pending_id {
        if let Some(user_message) = session
            .messages
            .iter_mut()
            .find(|message| message.request_id.as_deref() == Some(request_id.as_str()))
        {
            user_message.delivery_state =
                Some(if delivery_failed { "uncertain" } else { "sent" }.into());
        }
    }
    session.end_turn_clock();
    session.permission = None;
    session.inquiry = None;
    session.orb = "breathing".into();
    session.phase_label = String::new();
    match result {
        Ok(stop) => {
            let text = stop_text(&stop);
            session.phase = if stop.is_error() {
                "failed".into()
            } else if stop == StopReasonKind::Cancelled {
                "cancelled".into()
            } else {
                "completed".into()
            };
            session.notice = if matches!(stop, StopReasonKind::EndTurn | StopReasonKind::Cancelled)
            {
                None
            } else {
                Some(text)
            };
        }
        Err(error) => {
            session.phase = "failed".into();
            session.notice = Some(format!(
                "{error} 草稿已恢复；引擎已受理本轮请求，重发前请确认是否已产生副作用。"
            ));
        }
    }
}

fn orb_for_tool(name: &str) -> (&'static str, &'static str) {
    let name = name.to_ascii_lowercase();
    if name.contains("search")
        || name.contains("grep")
        || name.contains("find")
        || name.contains("web")
    {
        ("searching", "正在搜索")
    } else if name.contains("plan") {
        ("weaving", "正在计划")
    } else if name.contains("connect") || name.contains("mcp") {
        ("connecting", "正在连接")
    } else if name.contains("shell")
        || name.contains("bash")
        || name.contains("code")
        || name.contains("test")
        || name.contains("exec")
    {
        ("solving", "正在执行")
    } else if name.contains("write")
        || name.contains("edit")
        || name.contains("patch")
        || name.contains("design")
    {
        ("shaping", "正在修改")
    } else if name.contains("read") || name.contains("list") || name.contains("glob") {
        ("working", "正在读取")
    } else {
        ("working", "正在调用")
    }
}

fn apply_agent_event(session: &mut Session, value: &Value, active_turn: bool) {
    let kind = value.get("type").and_then(Value::as_str).unwrap_or("");
    let text = value.get("text").and_then(Value::as_str).unwrap_or("");
    match kind {
        "context_usage" => {
            if let Some(used) = value.get("used").and_then(Value::as_u64) {
                session.context_usage = Some(ContextUsage {
                    used,
                    capacity: value
                        .get("capacity")
                        .and_then(Value::as_u64)
                        .filter(|n| *n > 0),
                });
            }
        }
        "text_delta" => {
            session.close_thought();
            session.push_text(Slot::Text, text);
            if active_turn {
                session.phase = "composing".into();
                session.orb = "composing".into();
                session.phase_label = "正在回复".into();
            }
        }
        "reasoning_delta" => {
            session.close_text();
            session.push_text(Slot::Thought, text);
            if active_turn && (!busy(&session.phase) || session.phase == "starting") {
                session.phase = "composing".into();
                session.orb = "breathing".into();
                session.phase_label = "正在思考".into();
            }
        }
        "tool_call_started" => {
            session.close_thought();
            session.close_text();
            let call_id = value
                .get("call_id")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            if !call_id.is_empty() {
                if let Some(existing_id) = session.messages.iter().find_map(|message| {
                    message
                        .tool
                        .as_ref()
                        .filter(|tool| tool.call_id == call_id)
                        .map(|_| message.id.clone())
                }) {
                    session.tools.insert(call_id, existing_id);
                    return;
                }
            }
            let name = value
                .get("tool_name")
                .and_then(Value::as_str)
                .unwrap_or("工具");
            let title = value.get("title").and_then(Value::as_str).unwrap_or("");
            let mut tool = journal::open_tool(name, title, &call_id, value.get("input"), now_ms());
            apply_transcript(&session.workspace, &mut tool);
            let label = journal::row_text(&tool, now_ms());
            let id = session.push_message("tool", label.clone());
            if let Some(message) = session.message_mut(&id) {
                message.tool = Some(tool);
            }
            if !call_id.is_empty() {
                session.tools.insert(call_id, id);
            }
            if active_turn {
                session.phase = "tool".into();
                let (orb, _) = orb_for_tool(name);
                session.orb = orb.into();
                session.phase_label = label;
            }
        }
        "tool_call_progress" => {
            let call_id = value.get("call_id").and_then(Value::as_str).unwrap_or("");
            let name = value
                .get("tool_name")
                .and_then(Value::as_str)
                .unwrap_or("工具")
                .to_string();
            if !call_id.is_empty() && !session.tools.contains_key(call_id) {
                if let Some(existing_id) = session.messages.iter().find_map(|message| {
                    message
                        .tool
                        .as_ref()
                        .filter(|tool| tool.call_id == call_id)
                        .map(|_| message.id.clone())
                }) {
                    session.tools.insert(call_id.to_string(), existing_id);
                }
            }
            if !call_id.is_empty() && !session.tools.contains_key(call_id) {
                let title = value.get("title").and_then(Value::as_str).unwrap_or("");
                let tool = journal::open_tool(&name, title, call_id, value.get("input"), now_ms());
                session.close_thought();
                session.close_text();
                let id = session.push_message("tool", journal::row_text(&tool, now_ms()));
                if let Some(message) = session.message_mut(&id) {
                    message.tool = Some(tool);
                }
                session.tools.insert(call_id.to_string(), id);
            }
            let id = session.tools.get(call_id).cloned();
            let workspace = session.workspace.clone();
            let mut label = None;
            if let Some(message_id) = id {
                if let Some(message) = session.message_mut(&message_id) {
                    if let Some(tool) = &mut message.tool {
                        journal::note_progress(tool, value.get("output"));
                        apply_transcript(&workspace, tool);
                        let text = journal::row_text(tool, now_ms());
                        message.text = text.clone();
                        label = Some(text);
                    }
                }
            }
            if active_turn {
                let (orb, _) = orb_for_tool(&name);
                session.phase = "tool".into();
                session.orb = orb.into();
                session.phase_label = label.unwrap_or(name);
            }
        }
        "tool_call_finished" => {
            let call_id = value.get("call_id").and_then(Value::as_str).unwrap_or("");
            let name = value.get("tool_name").and_then(Value::as_str).unwrap_or("");
            let title = value
                .get("input")
                .and_then(|input| input.get("title"))
                .and_then(Value::as_str)
                .or_else(|| value.get("title").and_then(Value::as_str))
                .unwrap_or("");
            let is_error = value
                .get("is_error")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let id = session.tools.get(call_id).cloned();
            let workspace = session.workspace.clone();
            match id {
                Some(message_id) => {
                    if let Some(message) = session.message_mut(&message_id) {
                        if message.tool.is_none() {
                            message.tool = Some(journal::open_tool(
                                name,
                                title,
                                call_id,
                                value.get("input"),
                                now_ms(),
                            ));
                        }
                        let label = message.tool.as_mut().map(|tool| {
                            journal::finish_tool(
                                tool,
                                name,
                                title,
                                value.get("input"),
                                value.get("output"),
                                is_error,
                                now_ms(),
                            );
                            apply_transcript(&workspace, tool);
                            journal::row_text(tool, now_ms())
                        });
                        if let Some(label) = label {
                            message.text = label;
                        }
                    }
                    session.tools.remove(call_id);
                }
                None => {
                    let mut tool =
                        journal::open_tool(name, title, call_id, value.get("input"), now_ms());
                    journal::finish_tool(
                        &mut tool,
                        name,
                        title,
                        value.get("input"),
                        value.get("output"),
                        is_error,
                        now_ms(),
                    );
                    apply_transcript(&workspace, &mut tool);
                    let label = journal::row_text(&tool, now_ms());
                    let id = session.push_message("tool", label);
                    if let Some(message) = session.message_mut(&id) {
                        message.tool = Some(tool);
                    }
                }
            }
            if active_turn {
                session.phase = "composing".into();
                session.orb = "composing".into();
                session.phase_label = "正在回复".into();
            }
        }
        // 计划、提示、未识别事件：先当通知展示，别丢。
        _ => {
            if let Some(message) = value.get("message").and_then(Value::as_str) {
                if active_turn {
                    session.notice = Some(message.to_string());
                } else {
                    session.close_thought();
                    session.close_text();
                    session.push_message("system", message);
                }
            }
        }
    }
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct CancelInput {
    conversation_id: String,
    turn_id: Option<String>,
}

#[tauri::command]
async fn cancel_turn(
    app: AppHandle,
    store: State<'_, Store>,
    backend: State<'_, AgentBackend>,
    input: CancelInput,
) -> Result<Snapshot, String> {
    if input.turn_id.is_none() {
        {
            let mut model = store.model.lock().expect("model");
            let session = session_mut(&mut model, &input.conversation_id)?;
            if session.turn_id.is_some() || !claude_has_running_tasks(session) {
                return Err("当前没有可停止的后台任务".into());
            }
        }
        backend.cancel("claude", &input.conversation_id).await
            .map_err(|error| format!("停止后台任务失败：{error}"))?;
        // Cancel is a notification. Keep the tasks running until their terminal updates arrive.
        return Ok(store.snapshot());
    }
    let presences = store.presences.lock().expect("presences").clone();
    let (engine_id, permission_id) = {
        let mut model = store.model.lock().expect("model");
        let session = session_mut(&mut model, &input.conversation_id)?;
        if session.turn_id != input.turn_id {
            return Err("这不是当前回合".into());
        }
        if !busy(&session.phase) || session.phase == "cancelling" {
            drop(model);
            return Ok(store.snapshot());
        }
        let engine_id = session.engine_id.clone();
        session.phase = "cancelling".into();
        session.orb = "working".into();
        session.phase_label = "停止中".into();
        let permission_id = session.permission.take().map(|permission| permission.id);
        let snapshot = model.snapshot(&presences);
        drop(model);
        let _ = app.emit("conversation://snapshot", snapshot);
        (engine_id, permission_id)
    };
    // 「停止」和「插话」在 ACP 里是同一件事：session/cancel。
    let result = backend.cancel(&engine_id, &input.conversation_id).await;
    if let Some(id) = permission_id {
        let _ = backend.answer(&engine_id, &id, "").await;
    }
    let failure = result.err().map(|error| format!("停止失败：{error}"));
    tauri::async_runtime::spawn(async move {
        if failure.is_none() {
            tokio::time::sleep(CANCEL_GRACE).await;
        }
        let store = app.state::<Store>();
        let presences = store.presences.lock().expect("presences").clone();
        let mut model = store.model.lock().expect("model");
        let Some(session) = model.sessions.iter_mut().find(|session| {
            session.id == input.conversation_id
                && session.turn_id == input.turn_id
                && session.phase == "cancelling"
        }) else {
            return;
        };
        let message =
            failure.unwrap_or_else(|| "引擎未在 5 秒内确认停止，后台命令可能仍在运行。".into());
        mark_interrupted_tools(session);
        settle_turn(session, Err(message));
        store.checkpoint(session, true);
        let snapshot = model.snapshot(&presences);
        drop(model);
        let _ = app.emit("conversation://snapshot", snapshot);
    });
    Ok(store.snapshot())
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct AnswerInput {
    conversation_id: String,
    turn_id: String,
    permission_id: String,
    choice: String,
}

#[tauri::command]
async fn answer_permission(
    store: State<'_, Store>,
    backend: State<'_, AgentBackend>,
    input: AnswerInput,
) -> Result<(), String> {
    let allow = match input.choice.as_str() {
        "allow" => true,
        "deny" => false,
        _ => return Err("无效的决定".into()),
    };
    let (engine_id, option_id) = {
        let model = store.model.lock().expect("model");
        let session = model
            .sessions
            .iter()
            .find(|session| session.id == input.conversation_id)
            .ok_or_else(|| "会话不存在".to_string())?;
        if session.turn_id.as_deref() != Some(input.turn_id.as_str()) {
            return Err("回合已经结束".into());
        }
        let permission = session
            .permission
            .as_ref()
            .ok_or_else(|| "没有待处理的授权".to_string())?;
        if permission.id != input.permission_id {
            return Err("授权请求已经过期".into());
        }
        // 必须回带引擎给过的 optionId，自己编一个会被对端拒。
        let option_id = if allow {
            pick_option(&permission.options, true)
                .ok_or_else(|| "引擎未提供单次授权选项".to_string())?
        } else {
            pick_option(&permission.options, false).unwrap_or_default()
        };
        (session.engine_id.clone(), option_id)
    };
    let answered = backend
        .answer(&engine_id, &input.permission_id, &option_id)
        .await
        .map_err(|error| format!("授权答复失败：{error}"))?;
    if !answered {
        return Err("这条授权请求已经结束".into());
    }
    Ok(())
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct InquiryInput {
    conversation_id: String,
    turn_id: String,
    inquiry_id: String,
    content: Option<Value>,
}

#[tauri::command]
async fn answer_inquiry(
    store: State<'_, Store>,
    backend: State<'_, AgentBackend>,
    input: InquiryInput,
) -> Result<(), String> {
    let engine_id = {
        let model = store.model.lock().expect("model");
        let session = model
            .sessions
            .iter()
            .find(|session| session.id == input.conversation_id)
            .ok_or_else(|| "会话不存在".to_string())?;
        if session.turn_id.as_deref() != Some(input.turn_id.as_str()) {
            return Err("回合已经结束".into());
        }
        let inquiry = session
            .inquiry
            .as_ref()
            .ok_or_else(|| "没有待回答的问题".to_string())?;
        if inquiry.id != input.inquiry_id {
            return Err("这个问题已经过期".into());
        }
        session.engine_id.clone()
    };
    let answered = backend
        .answer_inquiry(&engine_id, &input.inquiry_id, input.content)
        .await
        .map_err(|error| format!("回答失败：{error}"))?;
    if !answered {
        return Err("这个问题已经结束".into());
    }
    Ok(())
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct OptionInput {
    conversation_id: String,
    option_id: String,
    value: String,
}

/// 发送前把 DeepSeek 权限写进启动环境。正在跑的进程要换档时，先等其他会话结束再重连。
async fn stage_dsh_permission_for_send(
    store: &Store,
    backend: &AgentBackend,
    mode: &str,
) -> Result<(), String> {
    let mode = canonical_dsh_permission(mode).ok_or("这个权限档不可用")?;
    let restart = backend.dsh_permission_restart_required(mode).await;
    if restart && backend.dsh_has_live_jobs() {
        return Err("DeepSeek 仍有后台任务在运行，请等任务结束后再切换权限".into());
    }
    if restart
        && store
            .model
            .lock()
            .expect("model")
            .sessions
            .iter()
            .any(|session| {
                session.engine_id == "dsh"
                    && (busy(&session.phase) || dsh_has_running_tools(session))
            })
    {
        return Err(
            "DeepSeek 的权限需要重新连接引擎，请等正在运行的回复和后台工具结束后再发送".into(),
        );
    }
    if backend.align_dsh_permission(mode, restart).await? {
        let mut model = store.model.lock().expect("model");
        for session in &mut model.sessions {
            if session.engine_id == "dsh" {
                session.connected = false;
            }
        }
    }
    Ok(())
}

async fn switch_dsh_permission(
    app: AppHandle,
    store: State<'_, Store>,
    backend: State<'_, AgentBackend>,
    input: OptionInput,
) -> Result<Vec<OptionDto>, String> {
    let mode = canonical_dsh_permission(&input.value).ok_or("这个权限档不可用")?;
    let restart = backend.dsh_permission_restart_required(mode).await;
    let deferred = restart
        && (backend.dsh_has_live_jobs()
            || store
                .model
                .lock()
                .expect("model")
                .sessions
                .iter()
                .any(|session| {
                    session.engine_id == "dsh"
                        && ((session.id != input.conversation_id && busy(&session.phase))
                            || dsh_has_running_tools(session))
                }));
    {
        let mut model = store.model.lock().expect("model");
        let session = session_mut(&mut model, &input.conversation_id)?;
        session.dsh_permission = Some(mode.to_string());
        if let Some(option) = session
            .options
            .iter_mut()
            .find(|option| option.id == DSH_PERMISSION_ID)
        {
            option.current = mode.to_string();
        }
        if deferred {
            session.notice =
                Some("DeepSeek 仍有回复或后台工具在运行，权限将在之后重新连接时生效".into());
        } else if session.notice.as_deref()
            == Some("DeepSeek 仍有回复或后台工具在运行，权限将在之后重新连接时生效")
        {
            session.notice = None;
        }
        store.persist(session)?;
    }
    if backend
        .align_dsh_permission(mode, restart && !deferred)
        .await?
    {
        let mut model = store.model.lock().expect("model");
        for session in &mut model.sessions {
            if session.engine_id == "dsh" {
                session.connected = false;
            }
        }
    }
    let options = {
        let model = store.model.lock().expect("model");
        model
            .sessions
            .iter()
            .find(|session| session.id == input.conversation_id)
            .map(|session| model.session_options(session))
            .ok_or("会话不存在")?
    };
    let _ = app.emit("conversation://snapshot", store.snapshot());
    Ok(options)
}

/// 换模型 / 思考强度 / 交互模式。返回回带后的全量选项，前端直接重渲染。
#[tauri::command]
async fn set_session_option(
    app: AppHandle,
    store: State<'_, Store>,
    backend: State<'_, AgentBackend>,
    input: OptionInput,
) -> Result<Vec<OptionDto>, String> {
    {
        let mut model = store.model.lock().expect("model");
        let current = model
            .sessions
            .iter()
            .find(|session| session.id == input.conversation_id)
            .ok_or("会话不存在")?;
        let effective_options = model.session_options(current);
        if let Some(option) = effective_options
            .iter()
            .find(|option| option.id == input.option_id && option.kind == "model")
        {
            if !option
                .choices
                .iter()
                .any(|choice| choice.value == input.value)
            {
                return Err("这个模型已不可用".into());
            }
        }
        let session = session_mut(&mut model, &input.conversation_id)?;
        if busy(&session.phase) {
            return Err("请等当前回复结束后再切换选项".into());
        }
        if input.option_id == DSH_PERMISSION_ID {
            if session.engine_id != "dsh" {
                return Err("这个会话没有该项设置".into());
            }
            // 锁在这个块结束时放下，再去改启动环境。跨 await 握着锁会让命令 future 不是 Send。
        } else if !session.connected {
            // 引擎进程还没起来时先把选择记在会话上，下一条消息连上后再下发。
            let mut updated = session.clone();
            updated.options = effective_options;
            let option = updated
                .options
                .iter_mut()
                .find(|option| option.id == input.option_id)
                .ok_or("这个会话没有该项设置")?;
            if !option
                .choices
                .iter()
                .any(|choice| choice.value == input.value)
            {
                return Err("这个选项已不可用".into());
            }
            let model_changed = option.kind == "model" && option.current != input.value;
            option.current = input.value.clone();
            if updated.engine_id == "dsh" && model_changed {
                updated.context_usage = None;
                updated.options.retain(|option| option.kind != "effort");
            }
            store.persist(&mut updated)?;
            let options = updated.options.clone();
            *session = updated;
            drop(model);
            let _ = app.emit("conversation://snapshot", store.snapshot());
            return Ok(options);
        }
    }
    if input.option_id == DSH_PERMISSION_ID {
        return switch_dsh_permission(app, store, backend, input).await;
    }
    let (engine_id, options) = {
        let model = store.model.lock().expect("model");
        let session = model
            .sessions
            .iter()
            .find(|session| session.id == input.conversation_id)
            .ok_or_else(|| "会话不存在".to_string())?;
        (session.engine_id.clone(), model.session_options(session))
    };
    let option = options
        .iter()
        .find(|option| option.id == input.option_id)
        .ok_or_else(|| "这个会话没有该项设置".to_string())?;
    let refreshed = backend
        .set_option(
            &engine_id,
            &input.conversation_id,
            &input.option_id,
            &input.value,
        )
        .await
        .map_err(|error| format!("切换失败：{error}"))?;
    let mut dto = options_dto(&refreshed);
    filter_session_options(&engine_id, &mut dto);
    let presences = store.presences.lock().expect("presences").clone();
    let response = {
        let mut model = store.model.lock().expect("model");
        let result = match model
            .sessions
            .iter_mut()
            .find(|session| session.id == input.conversation_id)
        {
            Some(session) => {
                if dto.is_empty() {
                    // 引擎没回全新列表时只改这一项，别把整组选项清空。
                    for option in &mut session.options {
                        if option.id == input.option_id {
                            option.current = input.value.clone();
                        }
                    }
                } else {
                    session.options = dto.clone();
                }
                if option.kind == "model"
                    && session
                        .options
                        .iter()
                        .any(|updated| updated.id == option.id && updated.current != option.current)
                {
                    session.context_usage = None;
                }
                store.checkpoint(session, true);
                session.options.clone()
            }
            None => dto,
        };
        let snapshot = model.snapshot(&presences);
        drop(model);
        let _ = app.emit("conversation://snapshot", snapshot);
        result
    };
    Ok(response)
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct DraftInput {
    conversation_id: String,
    text: String,
}

#[tauri::command]
fn save_draft(store: State<Store>, input: DraftInput) -> Result<(), String> {
    let mut model = store.model.lock().expect("model");
    let session = session_mut(&mut model, &input.conversation_id)?;
    let previous = std::mem::replace(&mut session.draft, input.text);
    if let Err(error) = store.persist(session) {
        session.draft = previous;
        return Err(error);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        apply_agent_event, canonical_dsh_permission, dsh_has_running_tools, finish_command_read,
        recover_pending_prompt, settle_turn, CommandRead, Session, StopReasonKind,
    };
    use serde_json::json;

    #[test]
    fn command_read_keeps_a_newer_push_even_when_the_read_finishes_with_an_error() {
        let mut session = Session::new("test".into(), String::new(), "codex".into());
        let revision_at_start = session.commands_revision;
        session.commands_revision += 1;
        session.commands = Some(vec![json!({"name": "new"})]);
        finish_command_read(
            &mut session,
            revision_at_start,
            &Ok(CommandRead::declared(vec![json!({"name": "old"})])),
        );
        finish_command_read(&mut session, revision_at_start, &Err("连接失败".into()));
        assert_eq!(session.commands, Some(vec![json!({"name": "new"})]));
        assert!(session.commands_error.is_none());
    }

    #[test]
    fn command_timeout_keeps_the_saved_list_but_an_empty_declaration_clears_it() {
        let mut session = Session::new("test".into(), String::new(), "codex".into());
        session.commands = Some(vec![json!({"name": "saved"})]);
        let revision = session.commands_revision;
        finish_command_read(&mut session, revision, &Ok(CommandRead::silent()));
        assert_eq!(session.commands, Some(vec![json!({"name": "saved"})]));

        finish_command_read(&mut session, revision, &Ok(CommandRead::declared(vec![])));
        assert_eq!(session.commands, Some(vec![]));
    }

    #[test]
    fn finishes_each_message_and_freezes_the_turn_clock() {
        let mut session = Session::new("test".into(), String::new(), "dsh".into());
        session.turn_id = Some("turn".into());
        session.push_message("user", "test");
        assert!(session.messages[0].completed_at.is_some());

        apply_agent_event(
            &mut session,
            &json!({ "type": "text_delta", "text": "first" }),
            true,
        );
        assert!(session.messages[1].completed_at.is_none());
        apply_agent_event(
            &mut session,
            &json!({ "type": "reasoning_delta", "text": "thinking" }),
            true,
        );
        assert!(session.messages[1].completed_at.is_some());
        apply_agent_event(
            &mut session,
            &json!({ "type": "text_delta", "text": "last" }),
            true,
        );
        settle_turn(&mut session, Ok(StopReasonKind::EndTurn));
        assert!(session.messages[3].completed_at.is_some());
        assert!(session.turn_id.is_none());
        let completed = session.turn_completed_at;
        assert!(completed.is_some());
        session.end_turn_clock();
        assert_eq!(session.turn_completed_at, completed);
    }

    #[test]
    fn background_tool_finishes_without_reopening_the_prompt() {
        let mut session = Session::new("test".into(), String::new(), "dsh".into());
        session.connected = true;
        apply_agent_event(
            &mut session,
            &json!({
                "type": "tool_call_started", "call_id": "child", "tool_name": "subagent"
            }),
            true,
        );
        settle_turn(&mut session, Ok(StopReasonKind::EndTurn));
        assert!(dsh_has_running_tools(&session));
        apply_agent_event(
            &mut session,
            &json!({
                "type": "tool_call_progress", "call_id": "child", "output": { "text": "working" }
            }),
            false,
        );
        apply_agent_event(
            &mut session,
            &json!({
                "type": "tool_call_finished", "call_id": "child", "output": { "text": "done" }
            }),
            false,
        );
        assert_eq!(session.phase, "completed");
        assert_eq!(session.messages.len(), 1);
        let tool = session.messages[0].tool.as_ref().unwrap();
        assert_eq!(tool.state, "completed");
        assert_eq!(tool.output.as_deref(), Some("done"));
        assert!(!dsh_has_running_tools(&session));
    }

    #[test]
    fn thought_and_reply_keep_their_received_order() {
        let mut session = Session::new("test".into(), String::new(), "dsh".into());
        for (kind, text) in [
            ("text_delta", "先说明"),
            ("reasoning_delta", "[Quick: ephemeral_react]"),
            ("text_delta", "再回复"),
        ] {
            apply_agent_event(&mut session, &json!({ "type": kind, "text": text }), true);
        }
        let blocks: Vec<_> = session
            .messages
            .iter()
            .map(|message| (message.kind.as_str(), message.text.as_str()))
            .collect();
        assert_eq!(
            blocks,
            vec![
                ("assistant", "先说明"),
                ("thought", "[Quick: ephemeral_react]"),
                ("assistant", "再回复"),
            ]
        );
    }

    #[test]
    fn replayed_tool_events_reuse_persisted_call_id_after_restore() {
        let mut session = Session::new("test".into(), String::new(), "dsh".into());
        apply_agent_event(
            &mut session,
            &json!({
                "type": "tool_call_started", "call_id": "stable-call", "tool_name": "read"
            }),
            true,
        );
        let restored: Session =
            serde_json::from_value(serde_json::to_value(&session).unwrap()).unwrap();
        let mut restored = restored;
        apply_agent_event(
            &mut restored,
            &json!({
                "type": "tool_call_progress", "call_id": "stable-call", "tool_name": "read",
                "output": { "text": "partial" }
            }),
            false,
        );
        apply_agent_event(
            &mut restored,
            &json!({
                "type": "tool_call_started", "call_id": "stable-call", "tool_name": "read"
            }),
            false,
        );
        assert_eq!(restored.messages.len(), 1);
        assert_eq!(
            restored.messages[0]
                .tool
                .as_ref()
                .unwrap()
                .output
                .as_deref(),
            Some("partial")
        );
    }

    #[test]
    fn failed_delivery_restores_draft_and_duplicate_request_is_identifiable() {
        let mut session = Session::new("test".into(), String::new(), "dsh".into());
        let message_id = session.push_message("user", "run this");
        let message = session.message_mut(&message_id).unwrap();
        message.request_id = Some("request-1".into());
        message.delivery_state = Some("sending".into());
        session.pending_prompt_id = Some("request-1".into());
        session.pending_prompt_text = Some("run this".into());
        session.pending_prompt_submitted = false;
        settle_turn(&mut session, Err("prompt failed".into()));
        assert_eq!(session.draft, "run this");
        assert_eq!(
            session.messages[0].delivery_state.as_deref(),
            Some("uncertain")
        );
        assert!(session.notice.as_deref().unwrap().contains("草稿已恢复"));
    }

    #[test]
    fn app_restart_recovers_pending_prompt_and_marks_uncertain_delivery() {
        let mut session = Session::new("test".into(), String::new(), "dsh".into());
        let message_id = session.push_message("user", "write a file");
        let message = session.message_mut(&message_id).unwrap();
        message.request_id = Some("request-2".into());
        message.delivery_state = Some("sent".into());
        session.pending_prompt_id = Some("request-2".into());
        session.pending_prompt_text = Some("write a file".into());
        session.pending_prompt_submitted = true;
        let mut restored: Session =
            serde_json::from_value(serde_json::to_value(session).unwrap()).unwrap();
        assert!(recover_pending_prompt(&mut restored));
        assert_eq!(restored.draft, "write a file");
        assert_eq!(restored.phase, "failed");
        assert_eq!(
            restored.messages[0].delivery_state.as_deref(),
            Some("uncertain")
        );
        assert!(restored.notice.as_deref().unwrap().contains("避免重复执行"));
    }

    #[test]
    fn dsh_permission_accepts_only_the_launch_presets() {
        assert_eq!(canonical_dsh_permission("read-only"), Some("read-only"));
        assert_eq!(
            canonical_dsh_permission("workspace-write"),
            Some("workspace-write")
        );
        assert_eq!(
            canonical_dsh_permission("danger-full-access"),
            Some("danger-full-access")
        );
        assert_eq!(canonical_dsh_permission("ask"), None);
    }
}

pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let paths = StoragePaths::initialize(&app.path().home_dir()?, tauri::is_dev())?;
            if let Err(error) = network_settings::initialize(&paths) {
                eprintln!("代理配置读取失败：{error}");
            }
            let journal =
                SessionStore::open(&paths.session_store()).map_err(std::io::Error::other)?;
            let mut sessions = journal.load().map_err(std::io::Error::other)?;
            for session in &mut sessions {
                let recovered_prompt = recover_pending_prompt(session);
                if recovered_prompt
                    || filter_session_options(&session.engine_id, &mut session.options)
                {
                    journal.save(session).map_err(std::io::Error::other)?;
                }
            }
            let config = app
                .config()
                .app
                .windows
                .iter()
                .find(|window| window.label == "main")
                .ok_or("缺少 FirstLight 主窗口配置")?;
            let window = tauri::WebviewWindowBuilder::from_config(app, config)?
                .data_directory(paths.webview_profile())
                .icon(tauri::image::Image::from_bytes(include_bytes!(
                    "../icons/icon.png"
                ))?)?;
            app.manage(Store {
                model: Mutex::new(Model {
                    requests: HashMap::new(),
                    sessions,
                    engine_catalogs: HashMap::new(),
                }),
                journal: Mutex::new(journal),
                presences: Mutex::new(agent_catalog::probe_all()),
            });
            app.manage(AgentBackend::new(paths.engine_store()).map_err(std::io::Error::other)?);
            app.manage(paths);
            window.build()?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            claude_child_messages,
            dsh_events,
            stop_dsh_job,
            stop_dsh_child,
            snapshot,
            default_workspace,
            delete_conversation,
            refresh_agents,
            install_agent,
            agent_versions,
            agent_usage::load_agent_usage,
            app_updates::check_app_update,
            app_updates::open_app_release_page,
            network_settings::load_network_settings,
            network_settings::detect_network_proxies,
            network_settings::save_network_settings,
            ssh_settings::load_ssh_connections,
            ssh_settings::save_ssh_connections,
            ssh_settings::test_ssh_connection,
            debug_handshake,
            engine_options,
            session_commands,
            refresh_session_options,
            submit_turn,
            cancel_turn,
            answer_permission,
            answer_inquiry,
            set_session_option,
            save_draft,
            preview_workspace_file,
            list_workspace_entries,
            list_file_openers,
            open_workspace_file
        ])
        .build(tauri::generate_context!())
        .expect("error while building FirstLight");

    // 引擎是 stdio 子进程（npm / dsh / gemini），退出时不收掉会在后台留孤儿。
    app.run(|handle, event| {
        if matches!(event, tauri::RunEvent::Exit) {
            let store = handle.state::<Store>();
            {
                let mut model = store.model.lock().expect("model");
                for session in model
                    .sessions
                    .iter_mut()
                    .filter(|session| session.turn_id.is_some())
                {
                    store.checkpoint(session, true);
                }
            }
            let backend = handle.state::<AgentBackend>();
            tauri::async_runtime::block_on(backend.shutdown());
        }
    });
}
