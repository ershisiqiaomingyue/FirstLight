//! FirstLight 桌面端后端。
//!
//! 对话全部走 ACP：`submit_turn` 打开引擎会话 → 发 prompt → 事件泵把流式增量、
//! 工具调用、权限请求翻译成会话快照推给前端。协议实现和引擎探测分别在
//! `crates/acp-core` 与 `crates/agent-catalog`，这里只做「协议事件 ↔ 界面状态」
//! 的翻译，不再自己记一份引擎清单。

mod agent;
mod session_store;
mod storage;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use acp_core::{AcpSessionEvent, PermissionPolicy, StopReasonKind};
use agent::{AgentBackend, Opened};
use agent_catalog::{AgentPresence, InstallMethod, Integration, OptionKind};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use session_store::SessionStore;
use storage::StoragePaths;
use tauri::{AppHandle, Emitter, Manager, State};
use tokio::sync::broadcast;

/// 事件泵最长等多久没动静就收工（引擎可能挂着不动，别让任务永久占着）。
const PUMP_IDLE: Duration = Duration::from_secs(1800);
const FIRST_PROGRESS: Duration = Duration::from_secs(90);
const SESSION_SETUP: Duration = Duration::from_secs(60);
const ENGINE_START: Duration = Duration::from_secs(210);

#[derive(Clone, Deserialize, Serialize)]
struct Message {
    id: String,
    kind: String,
    text: String,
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
    started_at: Option<u64>,
    #[serde(skip)]
    permission: Option<Permission>,
    notice: Option<String>,
    context_usage: Option<ContextUsage>,
    /// 这条会话能调的模型 / 思考强度 / 模式（来自 ACP `configOptions`）。
    options: Vec<OptionDto>,
    #[serde(default)]
    acp_session_id: Option<String>,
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
            started_at: None,
            permission: None,
            notice: None,
            context_usage: None,
            options: Vec::new(),
            acp_session_id: None,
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
        });
        id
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
}

struct Store {
    model: Mutex<Model>,
    journal: Mutex<SessionStore>,
    /// 本机探测结果。设置页和引擎选择器都读它，起进程太慢所以缓存在内存里，
    /// 只有用户点刷新或装完才重新跑。
    presences: Mutex<Vec<AgentPresence>>,
}

impl Model {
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
                        })
                        .collect(),
                    phase: session.phase.clone(),
                    orb: session.orb.clone(),
                    phase_label: session.phase_label.clone(),
                    turn_id: session.turn_id.clone(),
                    started_at: session.started_at,
                    permission: session.permission.as_ref().map(|permission| PermissionDto {
                        id: permission.id.clone(),
                        tool: permission.tool.clone(),
                        path: permission.path.clone(),
                        detail: permission.detail.clone(),
                    }),
                    notice: session.notice.clone(),
                    context_usage: session.context_usage,
                    connected: session.connected,
                    options: session.options.clone(),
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
        if force || session.last_checkpoint.is_none_or(|time| time.elapsed() >= Duration::from_millis(500)) {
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

#[derive(Deserialize, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct ChoiceDto {
    value: String,
    label: String,
    group: Option<String>,
    description: Option<String>,
}

#[derive(Deserialize, Serialize, Clone)]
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
    install_url: Option<String>,
    supports_chat: bool,
    cli_path: Option<String>,
    app_path: Option<String>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct MessageDto {
    id: String,
    kind: String,
    text: String,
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
    permission: Option<PermissionDto>,
    notice: Option<String>,
    context_usage: Option<ContextUsage>,
    connected: bool,
    options: Vec<OptionDto>,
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
            let ready = presence.map(AgentPresence::ready).unwrap_or(false);
            let status = if !entry.integration.supports_chat() {
                "unsupported"
            } else if ready {
                "ready"
            } else {
                "missing"
            };
            let detail = match status {
                "ready" => presence
                    .and_then(|presence| presence.cli.as_ref())
                    .map(|path| path.display().to_string())
                    .unwrap_or_else(|| "已就绪".into()),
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
                install_url: match entry.install {
                    InstallMethod::Manual { url } => Some(url.to_string()),
                    _ => None,
                },
                supports_chat: entry.integration.supports_chat(),
                cli_path: presence
                    .and_then(|presence| presence.cli.as_ref())
                    .map(|path| path.display().to_string()),
                app_path: presence
                    .and_then(|presence| presence.app.as_ref())
                    .map(|path| path.display().to_string()),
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
        InstallMethod::Manual { .. } => "manual",
    }
}

fn install_label(install: InstallMethod) -> String {
    match install {
        InstallMethod::Npm { packages } => format!("npm i -g {}", packages.join(" ")),
        InstallMethod::Manual { url } => format!("去 {url} 安装"),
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
fn chat_engine(presences: &[AgentPresence], engine_id: &str) -> Result<(), String> {
    let entry = agent_catalog::find(engine_id).ok_or_else(|| "未知引擎".to_string())?;
    if !entry.integration.supports_chat() {
        return Err(format!("{}：{}，还接不了对话", entry.label, entry.notes));
    }
    let presence = presences.iter().find(|presence| presence.id == engine_id);
    match presence {
        Some(presence) if presence.ready() => Ok(()),
        Some(presence) if !presence.missing.is_empty() => {
            Err(format!("{}：缺 {}", entry.label, presence.missing.join("、")))
        }
        _ => Err(format!(
            "{}：未安装（{}）",
            entry.label,
            install_label(entry.install)
        )),
    }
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
                    description: choice.description,
                })
                .collect(),
        });
    }
    out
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

/// 从引擎给的候选里挑一个来回。允许时优先「只这一次」，拒绝时优先「只拒这一次」。
fn pick_option(options: &[Value], allow: bool) -> Option<String> {
    let entries: Vec<(String, String)> = options
        .iter()
        .filter_map(|option| {
            let id = option.get("optionId").and_then(Value::as_str)?;
            let kind = option.get("kind").and_then(Value::as_str).unwrap_or("");
            Some((id.to_string(), kind.to_string()))
        })
        .collect();
    if entries.is_empty() {
        return None;
    }
    let wanted: [&str; 2] = if allow {
        ["allow_once", "allow_always"]
    } else {
        ["reject_once", "reject_always"]
    };
    for want in wanted {
        if let Some((id, _)) = entries.iter().find(|(_, kind)| kind == want) {
            return Some(id.clone());
        }
    }
    // 引擎没按规范报 kind：退回位置约定（第一个是允许，最后一个是否决）。
    Some(if allow {
        entries[0].0.clone()
    } else {
        entries[entries.len() - 1].0.clone()
    })
}

fn tool_summary(input: Option<&Value>) -> String {
    let Some(value) = input else {
        return String::new();
    };
    for key in [
        "path",
        "file_path",
        "filePath",
        "command",
        "pattern",
        "query",
        "url",
        "title",
    ] {
        if let Some(text) = value.get(key).and_then(Value::as_str) {
            let text = text.trim();
            if !text.is_empty() {
                return format!(" {}", clip(text, 80));
            }
        }
    }
    String::new()
}

fn tool_output_text(output: Option<&Value>) -> String {
    let Some(value) = output else {
        return String::new();
    };
    if let Some(text) = value.get("text").and_then(Value::as_str) {
        return clip(text, 400);
    }
    if let Some(text) = value.as_str() {
        return clip(text, 400);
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
        store.journal.lock().expect("journal").delete(&conversation_id)?;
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

/// 安装一个智能体。
///
/// 一条 `npm i -g` 装齐（引擎本体 + 需要时的 ACP 适配器）；`Manual` 交回链接让
/// 用户自己装，不伪造「装好了」。npm 是阻塞进程，扔到阻塞线程池等它，别占住
/// 异步运行时里干活的那个线程 —— 装一次要几十秒，占着会让别的事件停摆。
#[tauri::command]
async fn install_agent(
    store: State<'_, Store>,
    paths: State<'_, StoragePaths>,
    engine_id: String,
) -> Result<Snapshot, String> {
    let entry = agent_catalog::find(&engine_id).ok_or_else(|| "未知引擎".to_string())?;
    let packages = entry.install.packages();
    if packages.is_empty() {
        let url = match entry.install {
            InstallMethod::Manual { url } => url,
            _ => "",
        };
        return Err(format!("{} 需要手动安装：{url}", entry.label));
    }
    let program = if cfg!(windows) { "npm.cmd" } else { "npm" };
    let mut args: Vec<String> = vec!["install".into(), "-g".into()];
    args.extend(packages.iter().map(|package| package.to_string()));
    let npm_cache = paths.npm_cache();
    let tmp = paths.tmp();
    let cwd = paths.probe_workspace();
    let output = tauri::async_runtime::spawn_blocking(move || {
        std::process::Command::new(program)
            .args(&args)
            .env("npm_config_cache", npm_cache)
            .env("TEMP", &tmp)
            .env("TMP", &tmp)
            .env("TMPDIR", &tmp)
            .current_dir(cwd)
            .output()
    })
    .await
    .map_err(|error| format!("安装任务没能跑起来：{error}"))?
    .map_err(|error| format!("启动 npm 失败：{error}（本机需要 Node.js 18 及以上）"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("安装失败：{}", clip(&stderr, 300)));
    }
    let presences = agent_catalog::probe_all();
    let installed = presences
        .iter()
        .any(|presence| presence.id == entry.id && presence.cli.is_some());
    *store.presences.lock().expect("presences") = presences;
    if !installed {
        // npm 说成功了、探测还是没有：多半是装完之后新命令的目录不在本进程的
        // PATH 里。含糊地返回「成功」会让用户以为已经能用了。
        return Err(format!(
            "{} 的 npm 包装完了，但 PATH 上还是找不到 {}。重开一次应用再检测。",
            entry.label,
            entry.cli.join(" / ")
        ));
    }
    Ok(store.snapshot())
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
        format!("目录：{}（{} · {}）", entry.label, entry.vendor, entry.tier.label()),
        format!("通道：{}", integration_label(entry.integration)),
        format!("安装方式：{}", install_label(entry.install)),
    ];
    match &presence {
        Some(presence) => {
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
        .open(&engine_id, &key, &cwd, PermissionPolicy::DenyAll)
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
            steps.push(format!("configOptions：{} 项", opened.view.config_options.len()));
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
            engine_id,
            ok: false,
            protocol_version: None,
            agent_name: None,
            steps,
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
    backend: State<'_, AgentBackend>,
    paths: State<'_, StoragePaths>,
    engine_id: String,
) -> Result<Vec<OptionDto>, String> {
    let key = format!("options-{}", now_ms());
    let cwd = paths.probe_workspace();
    match backend
        .open(&engine_id, &key, &cwd, PermissionPolicy::DenyAll)
        .await
    {
        Ok(opened) => {
            let options = options_dto(&opened.view.config_options);
            backend.close(&engine_id, &key).await;
            Ok(options)
        }
        Err(error) => Err(error.to_string()),
    }
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct SubmitInput {
    request_id: String,
    text: String,
    conversation_id: Option<String>,
    workspace: Option<String>,
    engine_id: Option<String>,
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
    let presences = store.presences.lock().expect("presences").clone();
    let (conversation_id, engine_id, workspace, turn_id, resume_id) = {
        let mut model = store.model.lock().expect("model");
        if model.requests.contains_key(&input.request_id) {
            drop(model);
            return Ok(store.snapshot());
        }
        let mut session = match &input.conversation_id {
            Some(id) => {
                let session = session_mut(&mut model, id)?;
                if busy(&session.phase) {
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
                chat_engine(&presences, &engine_id)?;
                let id = format!("c{}-{}", now_ms(), input.request_id);
                Session::new(id, workspace.display().to_string(), engine_id)
            }
        };
        let turn_id = format!("t{}-{}", now_ms(), model.requests.len() + 1);
        let (conversation_id, engine_id, workspace, resume_id) = {
            chat_engine(&presences, &session.engine_id)?;
            if session.title == "新会话" {
                session.title = title_from(&text);
            }
            session.draft.clear();
            session.permission = None;
            session.notice = None;
            session.stream_id = None;
            session.thought_id = None;
            session.tools.clear();
            session.phase = "starting".into();
            session.orb = "connecting".into();
            session.phase_label = "正在连接引擎".into();
            session.turn_id = Some(turn_id.clone());
            session.started_at = Some(now_ms());
            session.push_message("user", text.clone());
            let resume_id = if session.connected { None } else { session.acp_session_id.clone() };
            (session.id.clone(), session.engine_id.clone(), session.workspace.clone(), resume_id)
        };
        // 确认用户消息已保存，再向引擎发送。
        if let Some(existing) = &input.conversation_id {
            store.persist(&mut session)?;
            *session_mut(&mut model, existing)? = session;
        } else {
            store.journal.lock().expect("journal").insert(&session)?;
            session.last_checkpoint = Some(Instant::now());
            model.sessions.insert(0, session);
        }
        model.requests.insert(
            input.request_id.clone(),
            (conversation_id.clone(), turn_id.clone()),
        );
        let snapshot = model.snapshot(&presences);
        drop(model);
        let _ = app.emit("conversation://snapshot", snapshot);
        (conversation_id, engine_id, workspace, turn_id, resume_id)
    };

    // 会话里的工作区是上一轮存下的字符串，这一轮发之前重新确认一次：目录可能在这期间
    // 被删掉或被换掉，早一步拦住能给出「工作区不存在」，而不是让引擎抛 RPC 错误。
    let cwd = match resolve_workspace(&paths, &workspace) {
        Ok(path) => path,
        Err(error) => return Err(fail_turn(&app, &conversation_id, error)),
    };
    let opened = match tokio::time::timeout(ENGINE_START, async {
        match resume_id.as_deref() {
            Some(id) => backend.resume(&engine_id, &conversation_id, id, &cwd).await,
            None => backend.open(&engine_id, &conversation_id, &cwd, PermissionPolicy::Ask).await,
        }
    })
        .await
    {
        Ok(Ok(opened)) => opened,
        Ok(Err(error)) => {
            let message = if resume_id.is_some() {
                format!("无法恢复引擎会话：{error}")
            } else {
                error.to_string()
            };
            return Err(fail_turn(&app, &conversation_id, message));
        }
        Err(_) => {
            backend.close(&engine_id, &conversation_id).await;
            return Err(fail_turn(&app, &conversation_id, "连接引擎或建立会话超时，请重试。".into()));
        }
    };
    apply_opened(&app, &conversation_id, &opened);
    if let Some(prefs) = &input.option_prefs {
        if !prefs.is_empty() {
            let mut latest = None;
            for (option_id, value) in crate::agent::ordered_prefs(&opened.view.config_options, prefs) {
                match tokio::time::timeout(SESSION_SETUP, backend
                    .set_option(&engine_id, &conversation_id, &option_id, &value))
                    .await
                {
                    Ok(Ok(options)) => latest = Some(options),
                    // 引擎不认这个值不算致命：保持它自己的默认档，先把这轮消息发出去。
                    Ok(Err(error)) => eprintln!("套用 {option_id} = {value} 没成功：{error}"),
                    Err(_) => {
                        backend.close(&engine_id, &conversation_id).await;
                        return Err(fail_turn(&app, &conversation_id, "同步模型或交互模式超时，请重试。".into()));
                    }
                }
            }
            if let Some(options) = latest {
                set_session_options(&app, &conversation_id, &options);
            }
        }
    }
    set_turn_stage(&app, &conversation_id, "正在提交消息");
    if let Err(error) = backend
        .prompt(&engine_id, &conversation_id, text)
        .await
    {
        return Err(fail_turn(&app, &conversation_id, error.to_string()));
    }
    set_turn_stage(&app, &conversation_id, "已发送，等待引擎响应");
    spawn_pump(app.clone(), conversation_id.clone(), engine_id, turn_id, opened.events);
    Ok(store.snapshot())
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
fn set_session_options(app: &AppHandle, conversation_id: &str, options: &[serde_json::Value]) {
    let store = app.state::<Store>();
    let presences = store.presences.lock().expect("presences").clone();
    let mut model = store.model.lock().expect("model");
    if let Some(session) = model
        .sessions
        .iter_mut()
        .find(|session| session.id == conversation_id)
    {
        session.options = options_dto(options);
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
        session.phase = "failed".into();
        session.connected = false;
        session.orb = "breathing".into();
        session.phase_label = String::new();
        session.turn_id = None;
        session.permission = None;
        session.notice = Some(message.clone());
        store.checkpoint(session, true);
    }
    let snapshot = model.snapshot(&presences);
    drop(model);
    let _ = app.emit("conversation://snapshot", snapshot);
    message
}

fn spawn_pump(
    app: AppHandle,
    conversation_id: String,
    engine_id: String,
    turn_id: String,
    mut events: broadcast::Receiver<AcpSessionEvent>,
) {
    tauri::async_runtime::spawn(async move {
        let first_deadline = tokio::time::Instant::now() + FIRST_PROGRESS;
        let mut waiting_for_progress = true;
        loop {
            let deadline = if waiting_for_progress { first_deadline } else { tokio::time::Instant::now() + PUMP_IDLE };
            let terminal = match tokio::time::timeout_at(deadline, events.recv()).await {
                Ok(Ok(event)) => {
                    waiting_for_progress &= !matches!(&event, AcpSessionEvent::Agent(_) | AcpSessionEvent::PermissionAsked { .. });
                    apply_event(&app, &conversation_id, &turn_id, event)
                }
                // 落后了只丢几条增量，不该把整轮对话掐掉。
                Ok(Err(broadcast::error::RecvError::Lagged(_))) => false,
                failure => {
                    let active = {
                        let store = app.state::<Store>();
                        let model = store.model.lock().expect("model");
                        model.sessions.iter().any(|session| session.id == conversation_id && session.turn_id.as_deref() == Some(&turn_id))
                    };
                    if active {
                        let backend = app.state::<AgentBackend>();
                        let _ = backend.cancel(&engine_id, &conversation_id).await;
                        backend.close(&engine_id, &conversation_id).await;
                        let message = match failure {
                            Err(_) if waiting_for_progress => "引擎在 90 秒内没有返回进度。重试会重新建立引擎会话。",
                            Err(_) => "引擎长时间没有返回进度。重试会重新建立引擎会话。",
                            _ => "引擎连接中断，请重试。",
                        };
                        fail_turn(&app, &conversation_id, message.into());
                    }
                    break;
                }
            };
            if terminal {
                break;
            }
        }
    });
}

/// 把一条 ACP 事件落到会话上。返回 `true` 表示这一轮结束了，泵可以收工。
fn apply_event(app: &AppHandle, conversation_id: &str, turn_id: &str, event: AcpSessionEvent) -> bool {
    let store = app.state::<Store>();
    let presences = store.presences.lock().expect("presences").clone();
    let mut model = store.model.lock().expect("model");
    let Some(session) = model
        .sessions
        .iter_mut()
        .find(|session| session.id == conversation_id && session.turn_id.as_deref() == Some(turn_id))
    else {
        return true;
    };
    let terminal = match event {
        AcpSessionEvent::Agent(value) => {
            apply_agent_event(session, &value);
            false
        }
        AcpSessionEvent::ConfigOptions(options) => {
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
        // 斜杠命令等后面做下拉时再消费。
        AcpSessionEvent::Commands(_) => false,
        AcpSessionEvent::PermissionAsked {
            request_id,
            title,
            input,
            options,
        } => {
            let tool = input
                .as_ref()
                .and_then(|input| input.get("toolName").or_else(|| input.get("tool_name")))
                .and_then(Value::as_str)
                .map(str::to_string)
                .unwrap_or_else(|| title.clone());
            session.permission = Some(Permission {
                id: request_id,
                tool,
                path: tool_summary(input.as_ref()).trim().to_string(),
                detail: clip(&title, 200),
                options,
            });
            session.phase = "waiting_permission".into();
            session.orb = "breathing".into();
            session.phase_label = "等待授权".into();
            false
        }
        AcpSessionEvent::PermissionDecided { title, allowed } => {
            session.permission = None;
            session.notice = Some(format!(
                "{}授权：{title}",
                if allowed { "已" } else { "已拒绝" }
            ));
            session.phase = "composing".into();
            session.orb = "composing".into();
            session.phase_label = "已授权，继续".into();
            false
        }
        AcpSessionEvent::PromptFinished(result) => {
            settle_turn(session, result);
            true
        }
        AcpSessionEvent::Usage(usage) => {
            // 转录提供回合末的估算。引擎上报的完整上下文读数优先。
            if session.context_usage.is_none_or(|reading| reading.capacity.is_none()) {
                if let Some(used) = usage.get("contextTokens").and_then(Value::as_u64).filter(|n| *n > 0) {
                    session.context_usage = Some(ContextUsage {
                        used,
                        capacity: usage.get("contextWindow").and_then(Value::as_u64).filter(|n| *n > 0),
                    });
                }
            }
            false
        }
        AcpSessionEvent::Closed { reason } => {
            session.connected = false;
            session.turn_id = None;
            session.permission = None;
            session.phase = "idle".into();
            session.orb = "breathing".into();
            session.phase_label = String::new();
            session.notice = Some(format!("引擎连接已关闭：{reason}"));
            true
        }
    };
    store.checkpoint(session, terminal);
    let snapshot = model.snapshot(&presences);
    drop(model);
    let _ = app.emit("conversation://snapshot", snapshot);
    terminal
}

fn settle_turn(session: &mut Session, result: Result<StopReasonKind, String>) {
    session.turn_id = None;
    session.permission = None;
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
            session.notice = if matches!(stop, StopReasonKind::EndTurn | StopReasonKind::Cancelled) {
                None
            } else {
                Some(text)
            };
        }
        Err(error) => {
            session.phase = "failed".into();
            session.notice = Some(error);
        }
    }
}

fn apply_agent_event(session: &mut Session, value: &Value) {
    let kind = value.get("type").and_then(Value::as_str).unwrap_or("");
    let text = value.get("text").and_then(Value::as_str).unwrap_or("");
    match kind {
        "context_usage" => {
            if let Some(used) = value.get("used").and_then(Value::as_u64) {
                session.context_usage = Some(ContextUsage {
                    used,
                    capacity: value.get("capacity").and_then(Value::as_u64).filter(|n| *n > 0),
                });
            }
        }
        "text_delta" => {
            session.push_text(Slot::Text, text);
            session.phase = "composing".into();
            session.orb = "composing".into();
            session.phase_label = "正在回复".into();
        }
        "reasoning_delta" => {
            session.push_text(Slot::Thought, text);
            if !busy(&session.phase) || session.phase == "starting" {
                session.phase = "composing".into();
                session.orb = "solving".into();
                session.phase_label = "正在思考".into();
            }
        }
        "tool_call_started" => {
            let call_id = value
                .get("call_id")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let name = value
                .get("tool_name")
                .and_then(Value::as_str)
                .unwrap_or("工具")
                .to_string();
            let summary = tool_summary(value.get("input"));
            let id = session.push_message("tool", format!("{name}{summary}"));
            if !call_id.is_empty() {
                session.tools.insert(call_id, id);
            }
            session.phase = "tool".into();
            session.orb = "working".into();
            session.phase_label = format!("正在调用 {name}");
        }
        "tool_call_finished" => {
            let call_id = value.get("call_id").and_then(Value::as_str).unwrap_or("");
            let name = value
                .get("tool_name")
                .and_then(Value::as_str)
                .unwrap_or("工具");
            let is_error = value
                .get("is_error")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let output = tool_output_text(value.get("output"));
            let mut line = format!("{name} · {}", if is_error { "失败" } else { "完成" });
            if !output.is_empty() {
                line.push('\n');
                line.push_str(&output);
            }
            match session.tools.remove(call_id) {
                Some(id) => {
                    if let Some(message) = session.message_mut(&id) {
                        message.text = line;
                    }
                }
                None => {
                    session.push_message("tool", line);
                }
            }
            session.phase = "composing".into();
            session.orb = "composing".into();
            session.phase_label = "正在回复".into();
        }
        // 计划、提示、未识别事件：先当通知展示，别丢。
        _ => {
            if let Some(message) = value.get("message").and_then(Value::as_str) {
                session.notice = Some(message.to_string());
            }
        }
    }
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct CancelInput {
    conversation_id: String,
    turn_id: String,
}

#[tauri::command]
async fn cancel_turn(
    app: AppHandle,
    store: State<'_, Store>,
    backend: State<'_, AgentBackend>,
    input: CancelInput,
) -> Result<Snapshot, String> {
    let presences = store.presences.lock().expect("presences").clone();
    let engine_id = {
        let mut model = store.model.lock().expect("model");
        let session = session_mut(&mut model, &input.conversation_id)?;
        if session.turn_id.as_deref() != Some(input.turn_id.as_str()) {
            return Err("这不是当前回合".into());
        }
        if !busy(&session.phase) {
            drop(model);
            return Ok(store.snapshot());
        }
        let engine_id = session.engine_id.clone();
        session.phase = "cancelling".into();
        session.orb = "working".into();
        session.phase_label = "停止中".into();
        session.permission = None;
        let snapshot = model.snapshot(&presences);
        drop(model);
        let _ = app.emit("conversation://snapshot", snapshot);
        engine_id
    };
    // 「停止」和「插话」在 ACP 里是同一件事：session/cancel。
    if let Err(error) = backend.cancel(&engine_id, &input.conversation_id).await {
        return Err(format!("停止失败：{error}"));
    }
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
        let option_id = pick_option(&permission.options, allow).unwrap_or_default();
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

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct OptionInput {
    conversation_id: String,
    option_id: String,
    value: String,
}

/// 换模型 / 思考强度 / 交互模式。返回回带后的全量选项，前端直接重渲染。
#[tauri::command]
async fn set_session_option(
    app: AppHandle,
    store: State<'_, Store>,
    backend: State<'_, AgentBackend>,
    input: OptionInput,
) -> Result<Vec<OptionDto>, String> {
    let (engine_id, options) = {
        let model = store.model.lock().expect("model");
        let session = model
            .sessions
            .iter()
            .find(|session| session.id == input.conversation_id)
            .ok_or_else(|| "会话不存在".to_string())?;
        (session.engine_id.clone(), session.options.clone())
    };
    let option = options.iter().find(|option| option.id == input.option_id)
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
    let dto = options_dto(&refreshed);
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
                if option.kind == "model" && session.options.iter().any(|updated|
                    updated.id == option.id && updated.current != option.current
                ) {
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

pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let paths = StoragePaths::initialize(&app.path().home_dir()?, tauri::is_dev())?;
            let journal = SessionStore::open(&paths.session_store()).map_err(std::io::Error::other)?;
            let sessions = journal.load().map_err(std::io::Error::other)?;
            let config = app
                .config()
                .app
                .windows
                .iter()
                .find(|window| window.label == "main")
                .ok_or("缺少 FirstLight 主窗口配置")?;
            let window = tauri::WebviewWindowBuilder::from_config(app, config)?
                .data_directory(paths.webview_profile());
            app.manage(Store {
                model: Mutex::new(Model { requests: HashMap::new(), sessions }),
                journal: Mutex::new(journal),
                presences: Mutex::new(agent_catalog::probe_all()),
            });
            app.manage(AgentBackend::new(paths.engine_store()));
            app.manage(paths);
            window.build()?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            snapshot,
            default_workspace,
            delete_conversation,
            refresh_agents,
            install_agent,
            debug_handshake,
            engine_options,
            submit_turn,
            cancel_turn,
            answer_permission,
            set_session_option,
            save_draft
        ])
        .build(tauri::generate_context!())
        .expect("error while building FirstLight");

    // 引擎是 stdio 子进程（npm / dsh / gemini），退出时不收掉会在后台留孤儿。
    app.run(|handle, event| {
        if matches!(event, tauri::RunEvent::Exit) {
            let store = handle.state::<Store>();
            {
                let mut model = store.model.lock().expect("model");
                for session in model.sessions.iter_mut().filter(|session| session.turn_id.is_some()) {
                    store.checkpoint(session, true);
                }
            }
            let backend = handle.state::<AgentBackend>();
            tauri::async_runtime::block_on(backend.shutdown());
        }
    });
}
