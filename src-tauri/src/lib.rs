use serde::Serialize;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager, State};

struct Decision {
    value: Mutex<Option<String>>,
    cv: Condvar,
}

struct Live {
    cancel: Arc<AtomicBool>,
    decision: Arc<Decision>,
}

struct Message {
    id: String,
    kind: String,
    text: String,
}

struct Permission {
    id: String,
    tool: String,
    path: String,
    detail: String,
}

struct Session {
    id: String,
    title: String,
    workspace: String,
    engine_id: String,
    draft: String,
    messages: Vec<Message>,
    phase: String,
    orb: String,
    phase_label: String,
    turn_id: Option<String>,
    started_at: Option<u64>,
    permission: Option<Permission>,
    notice: Option<String>,
    live: Option<Live>,
}

struct Model {
    next: u64,
    requests: HashMap<String, (String, String)>,
    sessions: Vec<Session>,
}

struct Store {
    model: Mutex<Model>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct EngineDto {
    id: String,
    name: String,
    status: String,
    detail: String,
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
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Snapshot {
    engines: Vec<EngineDto>,
    sessions: Vec<SessionDto>,
}

fn engines() -> Vec<EngineDto> {
    vec![
        EngineDto {
            id: "mock".into(),
            name: "模拟引擎".into(),
            status: "ready".into(),
            detail: "本地演示，会走一段工具调用和授权".into(),
        },
        EngineDto {
            id: "claude-code".into(),
            name: "Claude Code".into(),
            status: "missing".into(),
            detail: "未安装".into(),
        },
    ]
}

fn engine_name(id: &str) -> String {
    engines()
        .into_iter()
        .find(|engine| engine.id == id)
        .map(|engine| engine.name)
        .unwrap_or_else(|| id.to_string())
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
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

impl Model {
    fn fresh() -> Self {
        Self {
            next: 1,
            requests: HashMap::new(),
            sessions: Vec::new(),
        }
    }

    fn id(&mut self, prefix: &str) -> String {
        let id = format!("{prefix}{}", self.next);
        self.next += 1;
        id
    }

    fn snapshot(&self) -> Snapshot {
        Snapshot {
            engines: engines(),
            sessions: self
                .sessions
                .iter()
                .map(|session| SessionDto {
                    id: session.id.clone(),
                    title: session.title.clone(),
                    workspace: session.workspace.clone(),
                    engine_id: session.engine_id.clone(),
                    engine_name: engine_name(&session.engine_id),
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
                })
                .collect(),
        }
    }
}

fn publish(app: &AppHandle) {
    let snapshot = app.state::<Store>().model.lock().expect("store").snapshot();
    let _ = app.emit("conversation://snapshot", snapshot);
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

#[tauri::command]
fn snapshot(store: State<Store>) -> Snapshot {
    store.model.lock().expect("store").snapshot()
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct SubmitInput {
    request_id: String,
    text: String,
    conversation_id: Option<String>,
    workspace: Option<String>,
    engine_id: Option<String>,
}

#[tauri::command]
fn submit_turn(app: AppHandle, store: State<Store>, input: SubmitInput) -> Result<Snapshot, String> {
    let text = input.text.trim().to_string();
    if text.is_empty() {
        return Err("输入为空".into());
    }

    let mut model = store.model.lock().expect("store");
    if let Some((conversation_id, _)) = model.requests.get(&input.request_id).cloned() {
        let _ = conversation_id;
        return Ok(model.snapshot());
    }

    let engine_id = if let Some(conversation_id) = input.conversation_id.clone() {
        let session = session_mut(&mut model, &conversation_id)?;
        if busy(&session.phase) {
            return Err("这一会话还在运行".into());
        }
        session.engine_id.clone()
    } else {
        let engine_id = input.engine_id.clone().unwrap_or_default();
        let workspace = input.workspace.clone().unwrap_or_default();
        if workspace.trim().is_empty() {
            return Err("先选择目录".into());
        }
        let engine = engines()
            .into_iter()
            .find(|engine| engine.id == engine_id)
            .ok_or_else(|| "未知引擎".to_string())?;
        if engine.status != "ready" {
            return Err(format!("{}：{}", engine.name, engine.detail));
        }
        let conversation_id = model.id("c");
        let title = title_from(&text);
        model.sessions.insert(
            0,
            Session {
                id: conversation_id,
                title,
                workspace,
                engine_id: engine.id,
                draft: String::new(),
                messages: Vec::new(),
                phase: "idle".into(),
                orb: "breathing".into(),
                phase_label: String::new(),
                turn_id: None,
                started_at: None,
                permission: None,
                notice: None,
                live: None,
            },
        );
        model.sessions[0].engine_id.clone()
    };

    let conversation_id = if let Some(conversation_id) = input.conversation_id.clone() {
        conversation_id
    } else {
        model.sessions[0].id.clone()
    };

    let session = session_mut(&mut model, &conversation_id)?;
    if session.engine_id != engine_id {
        return Err("会话已经绑定了另一个引擎".into());
    }
    if busy(&session.phase) {
        return Err("这一会话还在运行".into());
    }

    let turn_id = model.id("t");
    let message_id = model.id("m");
    let assistant_id = model.id("m");
    let tool_id = model.id("m");
    let permission_id = model.id("p");
    let cancel = Arc::new(AtomicBool::new(false));
    let decision = Arc::new(Decision {
        value: Mutex::new(None),
        cv: Condvar::new(),
    });

    let session = session_mut(&mut model, &conversation_id)?;
    if session.messages.is_empty() {
        session.title = title_from(&text);
    }
    session.draft.clear();
    session.notice = None;
    session.permission = None;
    session.phase = "starting".into();
    session.orb = "connecting".into();
    session.phase_label = "正在连接".into();
    session.turn_id = Some(turn_id.clone());
    session.started_at = Some(now_ms());
    session.messages.push(Message {
        id: message_id,
        kind: "user".into(),
        text: text.clone(),
    });
    session.messages.push(Message {
        id: assistant_id.clone(),
        kind: "assistant".into(),
        text: String::new(),
    });
    session.messages.push(Message {
        id: tool_id.clone(),
        kind: "tool".into(),
        text: String::new(),
    });
    session.live = Some(Live {
        cancel: cancel.clone(),
        decision: decision.clone(),
    });
    model.requests.insert(input.request_id, (conversation_id.clone(), turn_id.clone()));
    let snapshot = model.snapshot();
    drop(model);

    let _ = app.emit("conversation://snapshot", snapshot.clone());
    let app_handle = app.clone();
    thread::spawn(move || {
        drive(
            app_handle,
            conversation_id,
            turn_id,
            assistant_id,
            tool_id,
            permission_id,
            cancel,
            decision,
        );
    });
    Ok(snapshot)
}

fn drive(
    app: AppHandle,
    conversation_id: String,
    turn_id: String,
    assistant_id: String,
    tool_id: String,
    permission_id: String,
    cancel: Arc<AtomicBool>,
    decision: Arc<Decision>,
) {
    if !step(&app, &conversation_id, &turn_id, &cancel, "starting", "connecting", "正在连接", 700) {
        finish_cancel(&app, &conversation_id, &turn_id);
        return;
    }
    if !step(&app, &conversation_id, &turn_id, &cancel, "starting", "breathing", "准备中", 900) {
        finish_cancel(&app, &conversation_id, &turn_id);
        return;
    }
    if !step(&app, &conversation_id, &turn_id, &cancel, "composing", "composing", "正在答复", 400) {
        finish_cancel(&app, &conversation_id, &turn_id);
        return;
    }
    for chunk in ["入口在 `src-tauri`。", "这一轮是模拟引擎，用来把等待、工具和授权走完。"] {
        if !append(&app, &conversation_id, &turn_id, &assistant_id, &cancel, chunk) {
            finish_cancel(&app, &conversation_id, &turn_id);
            return;
        }
        thread::sleep(Duration::from_millis(700));
    }
    if !set_tool(
        &app,
        &conversation_id,
        &turn_id,
        &tool_id,
        &cancel,
        "读取 README.md",
    ) {
        finish_cancel(&app, &conversation_id, &turn_id);
        return;
    }
    if !step(&app, &conversation_id, &turn_id, &cancel, "tool", "searching", "读取 README.md", 1200) {
        finish_cancel(&app, &conversation_id, &turn_id);
        return;
    }
    if !ask_permission(
        &app,
        &conversation_id,
        &turn_id,
        &cancel,
        Permission {
            id: permission_id,
            tool: "read".into(),
            path: "README.md".into(),
            detail: "模拟引擎要读取工作区里的 README.md".into(),
        },
    ) {
        finish_cancel(&app, &conversation_id, &turn_id);
        return;
    }

    let choice = wait_decision(&decision, &cancel);
    if cancel.load(Ordering::SeqCst) || choice.is_none() {
        finish_cancel(&app, &conversation_id, &turn_id);
        return;
    }
    let allowed = choice.as_deref() == Some("allow");
    let tool_text = if allowed {
        "已允许读取 README.md"
    } else {
        "已拒绝读取 README.md"
    };
    if !set_tool(&app, &conversation_id, &turn_id, &tool_id, &cancel, tool_text) {
        finish_cancel(&app, &conversation_id, &turn_id);
        return;
    }
    clear_permission(&app, &conversation_id, &turn_id);
    if !step(&app, &conversation_id, &turn_id, &cancel, "composing", "composing", "正在答复", 300) {
        finish_cancel(&app, &conversation_id, &turn_id);
        return;
    }
    let ending = if allowed {
        " 读完了：这是 FirstLight 的对话壳。"
    } else {
        " 没有读文件，只保留你刚才的原话。"
    };
    if !append(&app, &conversation_id, &turn_id, &assistant_id, &cancel, ending) {
        finish_cancel(&app, &conversation_id, &turn_id);
        return;
    }
    thread::sleep(Duration::from_millis(500));
    settle(&app, &conversation_id, &turn_id, "completed", "已完成");
}

fn wait_decision(decision: &Decision, cancel: &AtomicBool) -> Option<String> {
    let guard = decision.value.lock().expect("decision");
    let (mut guard, _) = decision
        .cv
        .wait_timeout_while(guard, Duration::from_secs(90), |value| {
            value.is_none() && !cancel.load(Ordering::SeqCst)
        })
        .expect("decision wait");
    if cancel.load(Ordering::SeqCst) {
        return None;
    }
    guard.take()
}

fn turn_alive(session: &Session, turn_id: &str, cancel: &AtomicBool) -> bool {
    !cancel.load(Ordering::SeqCst)
        && session.turn_id.as_deref() == Some(turn_id)
        && session.phase != "cancelling"
        && !matches!(session.phase.as_str(), "completed" | "failed" | "cancelled" | "interrupted")
}

fn step(
    app: &AppHandle,
    conversation_id: &str,
    turn_id: &str,
    cancel: &AtomicBool,
    phase: &str,
    orb: &str,
    label: &str,
    pause_ms: u64,
) -> bool {
    {
        let store = app.state::<Store>();
        let mut model = store.model.lock().expect("store");
        let Some(session) = model.sessions.iter_mut().find(|session| session.id == conversation_id) else {
            return false;
        };
        if !turn_alive(session, turn_id, cancel) {
            return false;
        }
        session.phase = phase.into();
        session.orb = orb.into();
        session.phase_label = label.into();
    }
    publish(app);
    thread::sleep(Duration::from_millis(pause_ms));
    !cancel.load(Ordering::SeqCst)
}

fn append(
    app: &AppHandle,
    conversation_id: &str,
    turn_id: &str,
    message_id: &str,
    cancel: &AtomicBool,
    chunk: &str,
) -> bool {
    let store = app.state::<Store>();
    let mut model = store.model.lock().expect("store");
    let Some(session) = model.sessions.iter_mut().find(|session| session.id == conversation_id) else {
        return false;
    };
    if !turn_alive(session, turn_id, cancel) {
        return false;
    }
    if let Some(message) = session.messages.iter_mut().find(|message| message.id == message_id) {
        message.text.push_str(chunk);
    }
    drop(model);
    publish(app);
    true
}

fn set_tool(
    app: &AppHandle,
    conversation_id: &str,
    turn_id: &str,
    message_id: &str,
    cancel: &AtomicBool,
    text: &str,
) -> bool {
    let store = app.state::<Store>();
    let mut model = store.model.lock().expect("store");
    let Some(session) = model.sessions.iter_mut().find(|session| session.id == conversation_id) else {
        return false;
    };
    if !turn_alive(session, turn_id, cancel) {
        return false;
    }
    if let Some(message) = session.messages.iter_mut().find(|message| message.id == message_id) {
        message.text = text.into();
    }
    drop(model);
    publish(app);
    true
}

fn ask_permission(
    app: &AppHandle,
    conversation_id: &str,
    turn_id: &str,
    cancel: &AtomicBool,
    permission: Permission,
) -> bool {
    let store = app.state::<Store>();
    let mut model = store.model.lock().expect("store");
    let Some(session) = model.sessions.iter_mut().find(|session| session.id == conversation_id) else {
        return false;
    };
    if !turn_alive(session, turn_id, cancel) {
        return false;
    }
    session.phase = "waiting_permission".into();
    session.orb = "breathing".into();
    session.phase_label = "等待授权".into();
    session.permission = Some(permission);
    drop(model);
    publish(app);
    true
}

fn clear_permission(app: &AppHandle, conversation_id: &str, turn_id: &str) {
    let store = app.state::<Store>();
    let mut model = store.model.lock().expect("store");
    if let Some(session) = model.sessions.iter_mut().find(|session| session.id == conversation_id) {
        if session.turn_id.as_deref() == Some(turn_id) {
            session.permission = None;
        }
    }
    drop(model);
    publish(app);
}

fn settle(app: &AppHandle, conversation_id: &str, turn_id: &str, phase: &str, label: &str) {
    let store = app.state::<Store>();
    let mut model = store.model.lock().expect("store");
    if let Some(session) = model.sessions.iter_mut().find(|session| session.id == conversation_id) {
        if session.turn_id.as_deref() == Some(turn_id) {
            session.phase = phase.into();
            session.phase_label = label.into();
            session.permission = None;
            session.live = None;
            session.messages.retain(|message| !(message.kind == "tool" && message.text.is_empty()));
        }
    }
    drop(model);
    publish(app);
}

fn finish_cancel(app: &AppHandle, conversation_id: &str, turn_id: &str) {
    {
        let store = app.state::<Store>();
        let mut model = store.model.lock().expect("store");
        if let Some(session) = model.sessions.iter_mut().find(|session| session.id == conversation_id) {
            if session.turn_id.as_deref() == Some(turn_id) && session.phase != "cancelled" {
                session.phase = "cancelling".into();
                session.orb = "working".into();
                session.phase_label = "停止中".into();
                session.permission = None;
            }
        }
    }
    publish(app);
    thread::sleep(Duration::from_millis(700));
    settle(app, conversation_id, turn_id, "cancelled", "已停止");
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct CancelInput {
    conversation_id: String,
    turn_id: String,
}

#[tauri::command]
fn cancel_turn(app: AppHandle, store: State<Store>, input: CancelInput) -> Result<Snapshot, String> {
    let mut model = store.model.lock().expect("store");
    let session = session_mut(&mut model, &input.conversation_id)?;
    if session.turn_id.as_deref() != Some(input.turn_id.as_str()) {
        return Err("这不是当前回合".into());
    }
    if !busy(&session.phase) {
        return Ok(model.snapshot());
    }
    session.phase = "cancelling".into();
    session.orb = "working".into();
    session.phase_label = "停止中".into();
    session.permission = None;
    if let Some(live) = &session.live {
        live.cancel.store(true, Ordering::SeqCst);
        live.decision.cv.notify_all();
    }
    let snapshot = model.snapshot();
    drop(model);
    let _ = app.emit("conversation://snapshot", snapshot.clone());
    Ok(snapshot)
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
fn answer_permission(store: State<Store>, input: AnswerInput) -> Result<(), String> {
    if input.choice != "allow" && input.choice != "deny" {
        return Err("无效的决定".into());
    }
    let model = store.model.lock().expect("store");
    let session = model
        .sessions
        .iter()
        .find(|session| session.id == input.conversation_id)
        .ok_or_else(|| "会话不存在".to_string())?;
    if session.turn_id.as_deref() != Some(input.turn_id.as_str()) {
        return Err("回合已经结束".into());
    }
    let permission = session.permission.as_ref().ok_or_else(|| "没有待处理的授权".to_string())?;
    if permission.id != input.permission_id {
        return Err("授权请求已经过期".into());
    }
    let live = session.live.as_ref().ok_or_else(|| "回合已经结束".to_string())?;
    {
        let mut slot = live.decision.value.lock().expect("decision");
        if slot.is_some() {
            return Ok(());
        }
        *slot = Some(input.choice);
    }
    live.decision.cv.notify_all();
    Ok(())
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct DraftInput {
    conversation_id: String,
    text: String,
}

#[tauri::command]
fn save_draft(store: State<Store>, input: DraftInput) -> Result<(), String> {
    let mut model = store.model.lock().expect("store");
    let session = session_mut(&mut model, &input.conversation_id)?;
    session.draft = input.text;
    Ok(())
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Store {
            model: Mutex::new(Model::fresh()),
        })
        .invoke_handler(tauri::generate_handler![
            snapshot,
            submit_turn,
            cancel_turn,
            answer_permission,
            save_draft
        ])
        .run(tauri::generate_context!())
        .expect("error while running FirstLight");
}
