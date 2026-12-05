//! ACP `session/update` → 本机事件 JSON 的映射(§5.3),以及
//! StopReason → 结束原因映射(附录 A)。
//!
//! 纪律:未知事件安全降级为普通文本/状态,绝不因不认识的扩展字段中断流。
//!
//! 这里只产出 JSON,不依赖宿主的事件类型:同一个 `acp-core` 既被 FirstLight 用,
//! 也被握手示例用,把宿主的类型塞进来这两边就绑死了。

use serde_json::{json, Value};

use agent_client_protocol::v1::schema::{
    AvailableCommandInput, AvailableCommandsUpdate, ContentBlock, PlanEntryStatus, SessionUpdate,
    StopReason, ToolCallContent, ToolCallStatus,
};

/// ACP 会话事件映射产物:进事件管线的 JSON,或需要旁路到 UI 的
/// 非回合载荷(模型选择器刷新等)。
#[derive(Debug, Clone, PartialEq)]
pub enum MappedEvent {
    /// 进入宿主的消息管线(持久化 + 线程快照 + UI)。
    Agent(Value),
    /// 会话配置选项(configOptions)已更新 → 右下角模型选择器数据源。
    ConfigOptions(Vec<Value>),
    /// 当前会话模式更新。
    CurrentMode { id: String },
    /// 引擎声明的斜杠指令清单(`available_commands_update`)。
    ///
    /// 这批指令就是引擎侧的 `/compact`、`/init`、自定义 skill 之类:输入框把它们
    /// 列出来,发出去时原样当作 prompt(引擎自己解释),客户端不猜语义。
    Commands(Vec<Value>),
    /// 回合结束(stop reason)。
    PromptFinished(StopReasonKind),
}

/// 结束原因(附录 A:照抄 dsh 已实现口径)。
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StopReasonKind {
    /// 完成
    EndTurn,
    /// 达到 token 上限
    MaxTokens,
    /// 拒绝
    Refusal,
    /// 已取消
    Cancelled,
    /// 无对等语义,任务未完成 → 错误
    MaxTurnRequests,
    /// 未知值 → 错误
    Unknown(String),
}

impl StopReasonKind {
    pub fn from_acp(reason: &StopReason) -> Self {
        match reason {
            StopReason::EndTurn => Self::EndTurn,
            StopReason::MaxTokens => Self::MaxTokens,
            StopReason::Refusal => Self::Refusal,
            StopReason::Cancelled => Self::Cancelled,
            StopReason::MaxTurnRequests => Self::MaxTurnRequests,
            other => Self::Unknown(format!("{other:?}")),
        }
    }

    /// 结束时是否以错误状态呈现。
    pub fn is_error(&self) -> bool {
        matches!(self, Self::MaxTurnRequests | Self::Unknown(_))
    }

    /// 前端展示文案。
    pub fn label(&self) -> &'static str {
        match self {
            Self::EndTurn => "完成",
            Self::MaxTokens => "达到 token 上限",
            Self::Refusal => "引擎拒绝继续",
            Self::Cancelled => "已取消",
            Self::MaxTurnRequests => "达到回合请求上限,任务未完成",
            Self::Unknown(_) => "未知的结束原因",
        }
    }
}

/// 把一条 `session/update` 映射为零或多条事件。
///
/// `session_id` 是我们的会话 id(对话 id),直接盖进 AgentEvent。
pub fn map_session_update(session_id: &str, update: &SessionUpdate) -> Vec<MappedEvent> {
    match update {
        SessionUpdate::AgentMessageChunk(chunk) => {
            vec![text_delta(session_id, &chunk.content, false)]
        }
        SessionUpdate::AgentThoughtChunk(chunk) => {
            vec![text_delta(session_id, &chunk.content, true)]
        }
        // 用户消息回显:我们自己已经持久化用户气泡,跳过。
        SessionUpdate::UserMessageChunk(_) => Vec::new(),
        SessionUpdate::ToolCall(call) => map_tool_call(session_id, call),
        SessionUpdate::ToolCallUpdate(update) => map_tool_call_update(session_id, update),
        SessionUpdate::Plan(plan) => {
            let text = render_plan(&plan.entries);
            vec![MappedEvent::Agent(json!({
                "type": "status",
                "session_id": session_id,
                "status": "acp_plan",
                "message": text,
            }))]
        }
        SessionUpdate::UsageUpdate(usage) => {
            vec![MappedEvent::Agent(json!({
                "type": "context_usage",
                "session_id": session_id,
                "used": usage.used,
                "capacity": usage.size,
            }))]
        }
        SessionUpdate::CurrentModeUpdate(mode) => {
            vec![MappedEvent::CurrentMode { id: mode.current_mode_id.to_string() }]
        }
        SessionUpdate::ConfigOptionUpdate(options) => {
            vec![MappedEvent::ConfigOptions(
                options.config_options.iter().map(|option| serde_json::to_value(option).unwrap_or(Value::Null)).collect(),
            )]
        }
        SessionUpdate::AvailableCommandsUpdate(update) => {
            vec![MappedEvent::Commands(map_available_commands(update))]
        }
        SessionUpdate::SessionInfoUpdate(_) => Vec::new(),
        SessionUpdate::Notice(notice) => {
            let title = notice.title.clone();
            let description = notice.description.clone().unwrap_or_default();
            let message = if title.is_empty() {
                description
            } else if description.is_empty() {
                title
            } else {
                format!("{title}: {description}")
            };
            vec![MappedEvent::Agent(json!({
                "type": "status",
                "session_id": session_id,
                "status": "acp_notice",
                "message": message,
            }))]
        }
        // 其余(unstable / 未知扩展)安全降级为状态文本,不中断流。
        other => {
            let detail = serde_json::to_string(other).unwrap_or_else(|_| "unserializable".into());
            vec![MappedEvent::Agent(json!({
                "type": "status",
                "session_id": session_id,
                "status": "acp_unhandled",
                "message": format!("引擎事件已降级显示: {detail}"),
            }))]
        }
    }
}

/// 引擎声明的斜杠指令 → 前端菜单用的最小结构。
///
/// 除了 `name` / `description`,还带上 `needsInput` 与 `inputHint`:引擎会给出
/// 「这条指令后面要跟什么」的提示文本,菜单里原样展示比让用户猜要好。
fn map_available_commands(update: &AvailableCommandsUpdate) -> Vec<Value> {
    update
        .available_commands
        .iter()
        .map(|command| {
            let hint = match &command.input {
                Some(AvailableCommandInput::Unstructured(input)) => Some(input.hint.clone()),
                _ => None,
            };
            json!({
                "name": command.name,
                "description": command.description,
                "needsInput": command.input.is_some(),
                "inputHint": hint,
            })
        })
        .collect()
}

fn text_delta(session_id: &str, content: &ContentBlock, reasoning: bool) -> MappedEvent {
    let text = content_block_text(content);
    MappedEvent::Agent(if reasoning {
        json!({ "type": "reasoning_delta", "session_id": session_id, "text": text })
    } else {
        json!({ "type": "text_delta", "session_id": session_id, "text": text })
    })
}

fn map_tool_call(session_id: &str, call: &agent_client_protocol::v1::schema::ToolCall) -> Vec<MappedEvent> {
    let mut events = vec![MappedEvent::Agent(json!({
        "type": "tool_call_started",
        "session_id": session_id,
        "call_id": call.tool_call_id.to_string(),
        "tool_name": tool_display_name(&call.name, &call.title),
        "title": call.title.clone(),
        "input": call.raw_input.clone().unwrap_or_else(|| json!({ "title": call.title })),
    }))];
    // 有些引擎直接以完成状态上报 ToolCall:补一条结束事件。
    match call.status {
        ToolCallStatus::Completed | ToolCallStatus::Failed => {
            events.push(MappedEvent::Agent(finished_tool_event(
                session_id,
                &call.tool_call_id.to_string(),
                &call.name,
                &call.title,
                &call.content,
                &call.raw_output,
                call.status == ToolCallStatus::Failed,
            )));
        }
        _ => {}
    }
    events
}

fn map_tool_call_update(
    session_id: &str,
    update: &agent_client_protocol::v1::schema::ToolCallUpdate,
) -> Vec<MappedEvent> {
    let fields = &update.fields;
    match fields.status {
        Some(ToolCallStatus::Completed) | Some(ToolCallStatus::Failed) => {
            let empty: Vec<ToolCallContent> = Vec::new();
            let content = fields.content.as_deref().unwrap_or(&empty);
            vec![MappedEvent::Agent(finished_tool_event(
                session_id,
                &update.tool_call_id.to_string(),
                &fields.name,
                &fields.title.clone().unwrap_or_default(),
                content,
                &fields.raw_output,
                fields.status == Some(ToolCallStatus::Failed),
            ))]
        }
        // Preserve lifecycle updates even when the agent only sends a status.
        _ => {
            let empty: Vec<ToolCallContent> = Vec::new();
            let content = fields.content.as_deref().unwrap_or(&empty);
            let output = tool_output_value(content, &fields.raw_output);
            let title = fields.title.clone().unwrap_or_default();
            let text = output.get("text").and_then(Value::as_str).unwrap_or("");
            if fields.status.is_none() && title.is_empty() && text.is_empty() {
                Vec::new()
            } else {
                vec![MappedEvent::Agent(json!({
                    "type": "tool_call_progress",
                    "session_id": session_id,
                    "call_id": update.tool_call_id.to_string(),
                    "tool_name": fields.name.clone().unwrap_or(title.clone()),
                    "title": title,
                    "input": fields.raw_input.clone(),
                    "output": output,
                }))]
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn finished_tool_event(
    session_id: &str,
    call_id: &str,
    name: &Option<String>,
    title: &str,
    content: &[ToolCallContent],
    raw_output: &Option<Value>,
    is_error: bool,
) -> Value {
    let output = tool_output_value(content, raw_output);
    json!({
        "type": "tool_call_finished",
        "session_id": session_id,
        "call_id": call_id,
        "tool_name": name.clone().unwrap_or_else(|| title.to_string()),
        "input": json!({ "title": title }),
        "output": output,
        "is_error": is_error,
    })
}

fn tool_output_value(content: &[ToolCallContent], raw_output: &Option<Value>) -> Value {
    let mut text = String::new();
    let mut diffs: Vec<Value> = Vec::new();
    for item in content {
        match item {
            ToolCallContent::Content(block) => {
                text.push_str(&content_block_text(&block.content));
            }
            ToolCallContent::Diff(diff) => {
                diffs.push(serde_json::to_value(diff).unwrap_or(Value::Null));
            }
            ToolCallContent::Terminal(terminal) => {
                text.push_str(&format!(
                    "\n[terminal {} 输出已省略]\n",
                    terminal.terminal_id
                ));
            }
            _ => {}
        }
    }
    let mut output = raw_output.clone().unwrap_or_else(|| json!({}));
    if let Some(object) = output.as_object_mut() {
        if !text.is_empty() {
            object.insert("text".into(), Value::String(text));
        }
        if !diffs.is_empty() {
            object.insert("diffs".into(), Value::Array(diffs));
        }
    } else {
        let mut merged = serde_json::Map::new();
        merged.insert("raw".into(), output);
        output = Value::Object(merged);
    }
    output
}

fn tool_display_name(name: &Option<String>, title: &str) -> String {
    match name {
        Some(name) if !name.trim().is_empty() => name.clone(),
        _ => {
            let mut short = title.to_string();
            if short.len() > 60 {
                short.truncate(60);
            }
            if short.trim().is_empty() { "tool".into() } else { short }
        }
    }
}

fn content_block_text(block: &ContentBlock) -> String {
    match block {
        ContentBlock::Text(text) => text.text.clone(),
        ContentBlock::Image(image) => format!("[图片: {}]", image.mime_type),
        ContentBlock::Audio(audio) => format!("[音频: {}]", audio.mime_type),
        ContentBlock::ResourceLink(link) => link.uri.clone(),
        ContentBlock::Resource(resource) => match &resource.resource {
            agent_client_protocol::v1::schema::EmbeddedResourceResource::TextResourceContents(text) => {
                text.text.clone()
            }
            other => format!("[资源: {}]", serde_json::to_string(other).unwrap_or_default()),
        },
        other => serde_json::to_string(other).unwrap_or_default(),
    }
}

fn render_plan(entries: &[agent_client_protocol::v1::schema::PlanEntry]) -> String {
    let mut lines = Vec::with_capacity(entries.len() + 1);
    lines.push("执行计划".to_string());
    for entry in entries {
        let mark = match entry.status {
            PlanEntryStatus::Completed => "[x]",
            PlanEntryStatus::InProgress => "[~]",
            PlanEntryStatus::Pending => "[ ]",
            _ => "[ ]",
        };
        lines.push(format!("{mark} {}", entry.content));
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use agent_client_protocol::v1::schema::{
        AvailableCommand, AvailableCommandInput, AvailableCommandsUpdate, ContentChunk,
        TextContent, ToolCall as AcpToolCall, ToolCallUpdate as AcpToolCallUpdate,
        ToolCallUpdateFields, ToolKind, ToolCallId, UnstructuredCommandInput,
    };

    #[test]
    fn agent_message_chunk_maps_to_text_delta() {
        let update = SessionUpdate::AgentMessageChunk(ContentChunk::new(
            ContentBlock::Text(TextContent::new("你好".to_string())),
        ));
        let events = map_session_update("conv-1", &update);
        assert_eq!(events.len(), 1);
        match &events[0] {
            MappedEvent::Agent(value) => {
                assert_eq!(value["type"], "text_delta");
                assert_eq!(value["session_id"], "conv-1");
                assert_eq!(value["text"], "你好");
            }
            other => panic!("unexpected: {other:?}"),
        }
    }

    #[test]
    fn thought_chunk_maps_to_reasoning_delta() {
        let update = SessionUpdate::AgentThoughtChunk(ContentChunk::new(
            ContentBlock::Text(TextContent::new("思考".to_string())),
        ));
        let events = map_session_update("conv-1", &update);
        assert_eq!(events[0], MappedEvent::Agent(json!({
            "type": "reasoning_delta", "session_id": "conv-1", "text": "思考",
        })));
    }

    #[test]
    fn available_commands_map_to_engine_command_list() {
        let mut init = AvailableCommand::new("init", "初始化项目");
        init.input = Some(AvailableCommandInput::Unstructured(
            UnstructuredCommandInput::new("想初始化的目录"),
        ));
        let update = SessionUpdate::AvailableCommandsUpdate(AvailableCommandsUpdate::new(vec![
            AvailableCommand::new("compact", "压缩上下文"),
            init,
        ]));
        let events = map_session_update("conv-1", &update);
        assert_eq!(
            events,
            vec![MappedEvent::Commands(vec![
                json!({
                    "name": "compact",
                    "description": "压缩上下文",
                    "needsInput": false,
                    "inputHint": null,
                }),
                json!({
                    "name": "init",
                    "description": "初始化项目",
                    "needsInput": true,
                    "inputHint": "想初始化的目录",
                }),
            ])]
        );
    }

    #[test]
    fn user_message_chunk_is_skipped() {
        let update = SessionUpdate::UserMessageChunk(ContentChunk::new(
            ContentBlock::Text(TextContent::new("hi".to_string())),
        ));
        assert!(map_session_update("s", &update).is_empty());
    }

    #[test]
    fn tool_call_in_progress_maps_to_started() {
        let mut call = AcpToolCall::new(ToolCallId::new("call-1"), "读取文件");
        call.name = Some("read".into());
        call.kind = ToolKind::Read;
        call.raw_input = Some(json!({ "path": "a.rs" }));
        let events = map_session_update("conv-1", &SessionUpdate::ToolCall(call));
        assert_eq!(events.len(), 1);
        match &events[0] {
            MappedEvent::Agent(value) => {
                assert_eq!(value["type"], "tool_call_started");
                assert_eq!(value["call_id"], "call-1");
                assert_eq!(value["tool_name"], "read");
                assert_eq!(value["input"]["path"], "a.rs");
            }
            other => panic!("unexpected: {other:?}"),
        }
    }

    #[test]
    fn tool_call_update_completed_maps_to_finished() {
        let update = AcpToolCallUpdate::new(
            ToolCallId::new("call-1"),
            {
                let mut fields = ToolCallUpdateFields::default();
                fields.status = Some(ToolCallStatus::Completed);
                fields
            },
        );
        let events = map_session_update("conv-1", &SessionUpdate::ToolCallUpdate(update));
        assert_eq!(events.len(), 1);
        match &events[0] {
            MappedEvent::Agent(value) => {
                assert_eq!(value["type"], "tool_call_finished");
                assert_eq!(value["is_error"], false);
            }
            other => panic!("unexpected: {other:?}"),
        }
    }

    #[test]
    fn tool_call_update_in_progress_with_title_maps_to_progress() {
        let update = AcpToolCallUpdate::new(
            ToolCallId::new("call-1"),
            {
                let mut fields = ToolCallUpdateFields::default();
                fields.status = Some(ToolCallStatus::InProgress);
                fields.title = Some("检索南京天气".into());
                fields.name = Some("WebSearch".into());
                fields
            },
        );
        let events = map_session_update("conv-1", &SessionUpdate::ToolCallUpdate(update));
        assert_eq!(events.len(), 1);
        match &events[0] {
            MappedEvent::Agent(value) => {
                assert_eq!(value["type"], "tool_call_progress");
                assert_eq!(value["title"], "检索南京天气");
            }
            other => panic!("unexpected: {other:?}"),
        }
    }

    #[test]
    fn stop_reason_maps_per_appendix_a() {
        assert_eq!(StopReasonKind::from_acp(&StopReason::EndTurn), StopReasonKind::EndTurn);
        assert_eq!(StopReasonKind::from_acp(&StopReason::Cancelled), StopReasonKind::Cancelled);
        assert_eq!(
            StopReasonKind::from_acp(&StopReason::MaxTurnRequests),
            StopReasonKind::MaxTurnRequests
        );
        assert!(StopReasonKind::MaxTurnRequests.is_error());
        assert!(!StopReasonKind::EndTurn.is_error());
    }
}
