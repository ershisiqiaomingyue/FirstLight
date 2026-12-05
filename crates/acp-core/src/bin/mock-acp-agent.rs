//! 集成测试用 mock ACP 引擎(automation-only 最小实现)。
//!
//! 行为脚本:
//! - `initialize`:返回 v1 能力(loadSession、sessionCapabilities.resume、
//!   auth.logout)+ 一条 agent 型 authMethod
//! - `authenticate` / `logout`:成功
//! - `session/new`:会话 id `sess-N`,configOptions 带一个 `model` 选择器;
//!   响应之后再推一条 `available_commands_update`(模拟真实适配器的时序)
//! - 指令清单形态由 `MOCK_ACP_COMMANDS` 控制:`default` 一条 `compact`、
//!   `none` 不推(引擎不支持)、`empty` 推空清单、`replace` 每轮结束换成另一份、
//!   `clear` 每轮结束推空清单、`early` 抢在 `session/new` 响应之前推(测暂存补投)
//! - `session/load`:回带 configOptions(模拟「回放历史」那一路)
//! - `session/resume`:回带 configOptions(模拟 DSH:只续上下文,不回放)
//! - `session/prompt`:流式发送 thought / message chunk / 工具卡,然后按
//!   文本内容决定 stop reason(`[[cancel]]` → cancelled,否则 end_turn)
//! - `session/cancel`:标记取消,正在进行的回合结算为 cancelled
//! - `session/set_config_option`:回发 ConfigOptionUpdate
//! - `fs/read_text_file` / `fs/write_text_file`:直接读写磁盘
//!
//! 仅用于 `cargo test -p acp-core`;不进入发布产物路径。

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use agent_client_protocol::v1::schema::{
    AgentCapabilities, AuthMethod, AuthMethodAgent, AvailableCommand, AvailableCommandInput,
    AvailableCommandsUpdate, CancelNotification, ContentBlock, ContentChunk, Implementation,
    InitializeRequest, InitializeResponse, NewSessionRequest, NewSessionResponse, PermissionOption,
    PermissionOptionKind, PromptRequest, PromptResponse, ReadTextFileRequest, ReadTextFileResponse,
    RequestPermissionOutcome, RequestPermissionRequest, ResumeSessionRequest, ResumeSessionResponse,
    SessionConfigOption, SessionConfigSelectOption, SessionConfigSelectOptions, SessionId,
    SessionNotification, SessionUpdate, SetSessionConfigOptionRequest,
    SetSessionConfigOptionResponse, StopReason, TextContent, ToolCall, ToolCallId, ToolCallStatus,
    ToolCallUpdate, ToolCallUpdateFields, ToolKind, UnstructuredCommandInput, WriteTextFileRequest,
    WriteTextFileResponse,
};
use agent_client_protocol::v1::ConnectionTo;
use agent_client_protocol::{Agent, Client, Stdio};
use tokio::sync::RwLock;

#[derive(Default)]
struct MockState {
    cancelled: HashMap<String, bool>,
}

static NEXT_SESSION: AtomicU64 = AtomicU64::new(1);

/// `MOCK_ACP_COMMANDS` 决定这台 mock 引擎怎么申报斜杠指令。
///
/// - 未设置 / `default`:建会话后推一条 `compact`(真实适配器的时序)
/// - `none`:一条都不推(引擎不支持斜杠指令)
/// - `empty`:推空清单(支持,但当前没有可用指令)
/// - `replace`:建会话后推 `compact`,之后每轮结束再推一份不同的全量清单
/// - `early`:抢在 `session/new` 响应之前就把清单推出去(协议允许,时序更坏)
fn command_mode() -> String {
    std::env::var("MOCK_ACP_COMMANDS").unwrap_or_else(|_| "default".into())
}

fn initial_commands() -> Vec<AvailableCommand> {
    match command_mode().as_str() {
        "none" => Vec::new(),
        "empty" => Vec::new(),
        _ => vec![AvailableCommand::new("compact", "压缩上下文")],
    }
}

fn replaced_commands() -> Vec<AvailableCommand> {
    vec![
        AvailableCommand::new("review", "审阅改动").input(
            AvailableCommandInput::Unstructured(UnstructuredCommandInput::new("要审阅的分支")),
        ),
        AvailableCommand::new("init", "初始化项目"),
    ]
}

fn model_options() -> SessionConfigOption {
    SessionConfigOption::select(
        "model",
        "Model",
        "mock-large",
        SessionConfigSelectOptions::Ungrouped(vec![
            SessionConfigSelectOption::new("mock-large", "Mock Large"),
            SessionConfigSelectOption::new("mock-small", "Mock Small"),
        ]),
    )
}

async fn emit(
    connection: &ConnectionTo<Client>,
    session_id: &str,
    update: SessionUpdate,
) -> Result<(), agent_client_protocol::Error> {
    connection.send_notification(SessionNotification::new(session_id.to_string(), update))
}

#[tokio::main]
async fn main() -> Result<(), agent_client_protocol::Error> {
    // 把 pid 写出来:验证「握手超时之后子进程会被收掉」的测试只能靠它认出进程。
    if let Ok(path) = std::env::var("MOCK_ACP_PID_FILE") {
        let _ = std::fs::write(path, std::process::id().to_string());
    }
    let state = Arc::new(RwLock::new(MockState::default()));
    let state_new_session = state.clone();
    let state_load_session = state.clone();
    let state_resume_session = state.clone();
    let state_prompt = state.clone();
    let state_cancel = state.clone();
    Agent
        .v1()
        .name("mock-acp-agent")
        .on_receive_request(
            async move |initialize: InitializeRequest,
                        responder,
                        _connection: ConnectionTo<Client>| {
                // `MOCK_ACP_HANG=1`:进程活着但永不回 initialize,复现「引擎起来了却
                // 卡在交互提示」那类超时,用来验证超时路径会不会漏下孤儿进程。
                if std::env::var("MOCK_ACP_HANG").as_deref() == Ok("1") {
                    std::future::pending::<()>().await;
                }
                let mut capabilities = AgentCapabilities::new()
                    // 两条恢复路径都申报:测试才能分别覆盖 load 与 resume。
                    // `MOCK_ACP_LOAD=0` 时只报 `session/resume`,复现 DSH 那种
                    // 「有 resume、没有 load」的引擎。
                    .load_session(std::env::var("MOCK_ACP_LOAD").as_deref() != Ok("0"))
                    .session_capabilities(
                        agent_client_protocol::v1::schema::SessionCapabilities::new()
                            .resume(agent_client_protocol::v1::schema::SessionResumeCapabilities::new()),
                    );
                capabilities.auth.logout = Some(agent_client_protocol::v1::schema::LogoutCapabilities::default());
                let response = InitializeResponse::new(initialize.protocol_version)
                    .agent_capabilities(capabilities)
                    .auth_methods(vec![AuthMethod::Agent(AuthMethodAgent::new("mock-login", "Mock Login"))])
                    .agent_info(Implementation::new("mock-acp-agent", "0.1.0"));
                responder.respond(response)
            },
            agent_client_protocol::on_receive_request!(),
        )
        .on_receive_request(
            async move |request: agent_client_protocol::v1::schema::AuthenticateRequest,
                        responder,
                        _connection: ConnectionTo<Client>| {
            let _ = request;
                responder.respond(agent_client_protocol::v1::schema::AuthenticateResponse::new())
            },
            agent_client_protocol::on_receive_request!(),
        )
        .on_receive_request(
            async move |request: agent_client_protocol::v1::schema::LogoutRequest,
                        responder,
                        _connection: ConnectionTo<Client>| {
                let _ = request;
                responder.respond(agent_client_protocol::v1::schema::LogoutResponse::new())
            },
            agent_client_protocol::on_receive_request!(),
        )
        .on_receive_request(
            async move |request: NewSessionRequest,
                        responder,
                        connection: ConnectionTo<Client>| {
                let n = NEXT_SESSION.fetch_add(1, Ordering::SeqCst);
                let session_id = format!("sess-{n}");
                state_new_session
                    .write()
                    .await
                    .cancelled
                    .insert(session_id.clone(), false);
                let _ = request.cwd;
                let mode = command_mode();
                if mode == "early" {
                    // 协议只要求「通知可以随时来」,不保证排在响应之后:
                    // 这条会在客户端登记会话之前到达,只能靠暂存补投接住。
                    let _ = emit(
                        &connection,
                        &session_id,
                        SessionUpdate::AvailableCommandsUpdate(AvailableCommandsUpdate::new(
                            initial_commands(),
                        )),
                    )
                    .await;
                    // 留出足够时间让客户端先收下这条通知(它这会儿还没这个会话),
                    // 否则「通知和响应谁先被处理」就成了运气,测不出暂存这条路。
                    tokio::time::sleep(std::time::Duration::from_millis(150)).await;
                    return responder.respond(
                        NewSessionResponse::new(session_id).config_options(vec![model_options()]),
                    );
                }
                // 和 claude-code-acp 一样:斜杠指令清单在响应「之后」才推
                // (适配器里是 setTimeout(0))。客户端这会儿还没订阅会话事件,
                // 所以清单只能靠会话缓存接住 —— 集成测试就测这一条。
                let push = connection.clone();
                let push_session = session_id.clone();
                let commands = initial_commands();
                let silent = mode == "none";
                tokio::spawn(async move {
                    tokio::time::sleep(std::time::Duration::from_millis(20)).await;
                    if silent {
                        return;
                    }
                    let _ = emit(
                        &push,
                        &push_session,
                        SessionUpdate::AvailableCommandsUpdate(AvailableCommandsUpdate::new(commands)),
                    )
                    .await;
                });
                responder.respond(
                    NewSessionResponse::new(session_id).config_options(vec![model_options()]),
                )
            },
            agent_client_protocol::on_receive_request!(),
        )
        .on_receive_request(
            async move |request: agent_client_protocol::v1::schema::LoadSessionRequest,
                        responder,
                        _connection: ConnectionTo<Client>| {
                state_load_session
                    .write()
                    .await
                    .cancelled
                    .insert(request.session_id.to_string(), false);
                responder.respond(
                    agent_client_protocol::v1::schema::LoadSessionResponse::new()
                        .config_options(vec![model_options()]),
                )
            },
            agent_client_protocol::on_receive_request!(),
        )
        .on_receive_request(
            async move |request: ResumeSessionRequest,
                        responder,
                        _connection: ConnectionTo<Client>| {
                state_resume_session
                    .write()
                    .await
                    .cancelled
                    .insert(request.session_id.to_string(), false);
                // 和 DSH 一样:响应形状与 session/load 一致,且不回带 session id。
                responder.respond(ResumeSessionResponse::new().config_options(vec![model_options()]))
            },
            agent_client_protocol::on_receive_request!(),
        )
        .on_receive_request(
            async move |request: SetSessionConfigOptionRequest,
                        responder,
                        connection: ConnectionTo<Client>| {
                // 回发更新后的 configOptions(当前值 = 刚设置的值)。
                let mut option = model_options();
                if let SessionConfigOption {
                    kind: agent_client_protocol::v1::schema::SessionConfigKind::Select(select),
                    ..
                } = &mut option
                {
                    select.current_value = SessionConfigValueIdOf(&request).clone();
                }
                let _ = emit(
                    &connection,
                    &request.session_id.to_string(),
                    SessionUpdate::ConfigOptionUpdate(
                        agent_client_protocol::v1::schema::ConfigOptionUpdate::new(vec![option]),
                    ),
                )
                .await;
                responder.respond(SetSessionConfigOptionResponse::new(vec![model_options()]))
            },
            agent_client_protocol::on_receive_request!(),
        )
        .on_receive_request(
            async move |request: PromptRequest,
                        responder,
                        connection: ConnectionTo<Client>| {
                let session_id = request.session_id.to_string();
                let text = request
                    .prompt
                    .iter()
                    .filter_map(|block| match block {
                        ContentBlock::Text(text) => Some(text.text.clone()),
                        _ => None,
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                // 交互权限:带 `[[ask]]` 的 prompt 先要一次授权。答案要等人点,
                // 所以结果用回调接 —— 在 handler 里 `block_task` 会把派发环卡死。
                // 引擎把收到的选项原样回显进消息,测试据此分辨三种结局。
                if text.contains("[[ask]]") {
                    let mut fields = ToolCallUpdateFields::default();
                    fields.raw_input = Some(serde_json::json!({ "command": "rm -rf build" }));
                    let permission_request = RequestPermissionRequest::new(
                        session_id.clone(),
                        ToolCallUpdate::new(ToolCallId::new("tool-ask"), fields),
                        vec![
                            PermissionOption::new(
                                "allow-once",
                                "允许一次",
                                PermissionOptionKind::AllowOnce,
                            ),
                            PermissionOption::new(
                                "allow-always",
                                "本会话允许",
                                PermissionOptionKind::AllowAlways,
                            ),
                            PermissionOption::new(
                                "reject-once",
                                "拒绝",
                                PermissionOptionKind::RejectOnce,
                            ),
                        ],
                    );
                    let reply_to = connection.clone();
                    let reply_session = session_id.clone();
                    let _ = connection.send_request(permission_request).on_receiving_result(
                        move |result| async move {
                            let answer = match result {
                                Ok(response) => match &response.outcome {
                                    RequestPermissionOutcome::Selected(selected) => {
                                        format!("selected:{}", selected.option_id)
                                    }
                                    _ => "cancelled".to_string(),
                                },
                                Err(error) => format!("error:{error}"),
                            };
                            emit(
                                &reply_to,
                                &reply_session,
                                SessionUpdate::AgentMessageChunk(ContentChunk::new(
                                    ContentBlock::Text(TextContent::new(format!(
                                        "[mock] 授权结果:{answer}"
                                    ))),
                                )),
                            )
                            .await
                        },
                    );
                }
                let _ = emit(
                    &connection,
                    &session_id,
                    SessionUpdate::AgentThoughtChunk(ContentChunk::new(
                        ContentBlock::Text(TextContent::new("[mock] thinking".to_string())),
                    )),
                )
                .await;
                let _ = emit(
                    &connection,
                    &session_id,
                    SessionUpdate::AgentMessageChunk(ContentChunk::new(
                        ContentBlock::Text(TextContent::new("你好,".to_string())),
                    )),
                )
                .await;
                // 工具卡:开始 → 完成。
                let _ = emit(
                    &connection,
                    &session_id,
                    SessionUpdate::ToolCall(ToolCall::new(
                        ToolCallId::new("tool-1"),
                        "读取 README",
                    )
                    .name("read")
                    .kind(ToolKind::Read)
                    .status(ToolCallStatus::InProgress)),
                )
                .await;
                let _ = emit(
                    &connection,
                    &session_id,
                    SessionUpdate::ToolCallUpdate(ToolCallUpdate::new(
                        ToolCallId::new("tool-1"),
                        {
                            let mut fields = ToolCallUpdateFields::default();
                            fields.status = Some(ToolCallStatus::Completed);
                            fields.content = Some(vec![agent_client_protocol::v1::schema::ToolCallContent::from(
                                ContentBlock::Text(TextContent::new("README 内容".to_string())),
                            )]);
                            fields
                        },
                    )),
                )
                .await;
                let _ = emit(
                    &connection,
                    &session_id,
                    SessionUpdate::AgentMessageChunk(ContentChunk::new(
                        ContentBlock::Text(TextContent::new("这是 mock 引擎的回复。".to_string())),
                    )),
                )
                .await;
                let cancelled = {
                    let mut guard = state_prompt.write().await;
                    guard.cancelled.remove(&session_id).unwrap_or(false)
                };
                let stop = if cancelled || text.contains("[[cancel]]") {
                    StopReason::Cancelled
                } else {
                    StopReason::EndTurn
                };
                // `replace` / `clear` 档:每轮结束再推一份全量清单,验证「整份替换」
                // 而不是追加,以及空数组能清空菜单。
                match command_mode().as_str() {
                    "replace" => {
                        let _ = emit(
                            &connection,
                            &session_id,
                            SessionUpdate::AvailableCommandsUpdate(AvailableCommandsUpdate::new(
                                replaced_commands(),
                            )),
                        )
                        .await;
                    }
                    "clear" => {
                        let _ = emit(
                            &connection,
                            &session_id,
                            SessionUpdate::AvailableCommandsUpdate(AvailableCommandsUpdate::new(
                                Vec::new(),
                            )),
                        )
                        .await;
                    }
                    _ => {}
                }
                responder.respond(PromptResponse::new(stop))
            },
            agent_client_protocol::on_receive_request!(),
        )
        .on_receive_request(
            async move |request: ReadTextFileRequest,
                        responder,
                        _connection: ConnectionTo<Client>| {
                let bytes = std::fs::read(&request.path)
                    .map_err(|error| agent_client_protocol::Error::internal_error().data(error.to_string()))?;
                responder.respond(ReadTextFileResponse::new(
                    String::from_utf8_lossy(&bytes).into_owned(),
                ))
            },
            agent_client_protocol::on_receive_request!(),
        )
        .on_receive_request(
            async move |request: WriteTextFileRequest,
                        responder,
                        _connection: ConnectionTo<Client>| {
                if let Some(parent) = request.path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                std::fs::write(&request.path, request.content.as_bytes())
                    .map_err(|error| agent_client_protocol::Error::internal_error().data(error.to_string()))?;
                responder.respond(WriteTextFileResponse::new())
            },
            agent_client_protocol::on_receive_request!(),
        )
        .on_receive_notification(
            async move |notification: CancelNotification, _connection: ConnectionTo<Client>| {
                state_cancel
                    .write()
                    .await
                    .cancelled
                    .insert(notification.session_id.to_string(), true);
                Ok(())
            },
            agent_client_protocol::on_receive_notification!(),
        )
        .connect_to(Stdio::new())
        .await
}

/// 从 set_config_option 请求里取 select 值 id。
#[allow(non_snake_case)]
fn SessionConfigValueIdOf(
    request: &SetSessionConfigOptionRequest,
) -> &agent_client_protocol::v1::schema::SessionConfigValueId {
    match &request.value {
        agent_client_protocol::v1::schema::SessionConfigOptionValue::ValueId { value } => value,
        _ => panic!("mock agent only supports select config values"),
    }
}

// 引用以避免 unused 警告。
#[allow(dead_code)]
fn _unused(_: &Client, _: &SessionId) {}
