//! Claude Code 把完整的 `tool_use.input` 和 `tool_result` 写在项目 transcript 里。
//! ACP 这一路经常只剩工具说明，所以按 Orca 的做法回读 transcript，用 `tool_use_id` 对上。

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};

use serde_json::Value;

pub struct TranscriptTool {
    pub name: String,
    pub input: Value,
    pub output: Option<String>,
    pub failed: bool,
}

pub struct BackgroundAgent {
    pub id: String,
    pub title: String,
    pub is_command: bool,
    pub exit_code: Option<i64>,
    pub progress: Option<String>,
    pub result: Option<(String, Option<String>)>,
}

pub fn background_agents(workspace: &str, session_id: &str) -> HashMap<String, BackgroundAgent> {
    if session_id.len() != 36
        || !session_id.bytes().enumerate().all(|(index, byte)| {
            if matches!(index, 8 | 13 | 18 | 23) { byte == b'-' } else { byte.is_ascii_hexdigit() }
        })
    {
        return HashMap::new();
    }
    let Some(file) = acp_core::usage::transcript_path(Path::new(workspace), session_id)
        .and_then(|path| File::open(path).ok())
    else {
        return HashMap::new();
    };
    parse_background_agents(BufReader::new(file), Some(session_id))
}

fn parse_background_agents(reader: impl BufRead, session_id: Option<&str>) -> HashMap<String, BackgroundAgent> {
    let mut agents = HashMap::new();
    let mut task_ids = HashMap::new();
    for line in reader.lines().map_while(Result::ok) {
        if !line.contains("async_launched") && !line.contains("backgroundTaskId") && !line.contains("<task-notification>") {
            continue;
        }
        let Ok(row) = serde_json::from_str::<Value>(&line) else { continue };
        if row.get("type").and_then(Value::as_str) != Some("user") {
            continue;
        }
        let content = row.pointer("/message/content");
        let shell_id = row.pointer("/toolUseResult/backgroundTaskId").and_then(Value::as_str);
        if shell_id.is_some() || row.pointer("/toolUseResult/status").and_then(Value::as_str) == Some("async_launched") {
            if let Some(task_id) = shell_id.or_else(|| row.pointer("/toolUseResult/agentId").and_then(Value::as_str)) {
                if let Some(tool_result) = content.and_then(Value::as_array).into_iter().flatten()
                    .find(|part| part.get("type").and_then(Value::as_str) == Some("tool_result"))
                {
                    let Some(call_id) = tool_result.get("tool_use_id").and_then(Value::as_str) else { continue };
                    task_ids.insert(call_id.to_string(), task_id.to_string());
                    let title = row.pointer("/toolUseResult/description")
                        .and_then(Value::as_str)
                        .filter(|title| !title.trim().is_empty())
                        .unwrap_or(if shell_id.is_some() { "后台命令" } else { "后台子任务" });
                    agents.insert(call_id.to_string(), BackgroundAgent {
                        id: task_id.to_string(),
                        title: title.to_string(),
                        is_command: shell_id.is_some(),
                        exit_code: None,
                        progress: shell_id.and_then(|_| {
                            let receipt = result_text(tool_result.get("content"))?;
                            let (_, suffix) = receipt.split_once("Output is being written to: ")?;
                            let (path, _) = suffix.split_once(". You will be notified")?;
                            let output = read_task_output(session_id?, task_id, path.trim())?;
                            let (output, _) = split_command_output(&output);
                            (!output.is_empty()).then(|| output.to_string())
                        }),
                        result: None,
                    });
                }
            }
        } else if let Some(notice) = content.and_then(Value::as_str)
            .filter(|text| text.trim_start().starts_with("<task-notification>"))
        {
            let Some(call_id) = notification_field(notice, "tool-use-id") else { continue };
            if task_ids.get(call_id).map(String::as_str) != notification_field(notice, "task-id") {
                continue;
            }
            let Some(status @ ("completed" | "failed" | "stopped" | "cancelled")) =
                notification_field(notice, "status") else { continue };
            if let Some(agent) = agents.get_mut(call_id) {
                let output = notification_field(notice, "result").map(str::to_string)
                    .or_else(|| read_task_output(session_id?, task_ids.get(call_id)?, notification_field(notice, "output-file")?));
                let output = if agent.is_command {
                    let (output, exit) = split_command_output(output.as_deref().unwrap_or_default());
                    agent.exit_code = exit.or_else(|| {
                        let (_, code) = notification_field(notice, "summary")?.rsplit_once("(exit code ")?;
                        code.strip_suffix(')')?.parse().ok()
                    });
                    (!output.is_empty()).then(|| output.to_string())
                } else {
                    output.or_else(|| notification_field(notice, "summary").map(str::to_string))
                };
                agent.result = Some((status.to_string(), output));
            }
        }
    }
    agents
}

pub fn child_messages(workspace: &str, session_id: &str, call_id: &str) -> Vec<super::MessageDto> {
    let background = background_agents(workspace, session_id);
    let Some(child) = background.get(call_id).filter(|child| {
        !child.is_command && !child.id.is_empty() && child.id.bytes().all(|byte| byte.is_ascii_alphanumeric())
    }) else {
        return Vec::new();
    };
    let Some(parent) = acp_core::usage::transcript_path(Path::new(workspace), session_id) else {
        return Vec::new();
    };
    let dir = parent.with_extension("").join("subagents");
    let file = dir.join(format!("agent-{}.jsonl", child.id));
    let Ok(dir) = dir.canonicalize() else { return Vec::new() };
    let Ok(file) = file.canonicalize() else { return Vec::new() };
    if file.parent() != Some(dir.as_path()) {
        return Vec::new();
    }
    let Ok(file) = File::open(file) else { return Vec::new() };
    parse_child_messages(BufReader::new(file))
}

fn parse_child_messages(reader: impl BufRead) -> Vec<super::MessageDto> {
    use super::{journal, MessageDto};
    let mut rows = Vec::<MessageDto>::new();
    let mut tools = HashMap::<String, (usize, journal::ToolCall)>::new();
    for (line_number, line) in reader.lines().map_while(Result::ok).enumerate() {
        let Ok(record) = serde_json::from_str::<Value>(&line) else { continue };
        let Some(role @ ("user" | "assistant")) = record.get("type").and_then(Value::as_str) else { continue };
        let Some(content) = record.pointer("/message/content") else { continue };
        let id = record.get("uuid").and_then(Value::as_str).map(str::to_string)
            .unwrap_or_else(|| format!("child-{line_number}"));
        let text_row = |id: String, kind: &str, text: &str| MessageDto {
            id, kind: kind.into(), text: text.into(), tool: None, started_at: None, completed_at: None,
        };
        if let Some(text) = content.as_str() {
            if !text.is_empty() && !text.trim_start().starts_with("<task-notification>") {
                rows.push(text_row(id, role, text));
            }
            continue;
        }
        let Some(parts) = content.as_array() else { continue };
        for (index, part) in parts.iter().enumerate() {
            let id = format!("{id}-{index}");
            match part.get("type").and_then(Value::as_str) {
                Some("text") => {
                    if let Some(text) = part.get("text").and_then(Value::as_str).filter(|text| !text.is_empty()) {
                        rows.push(text_row(id, role, text));
                    }
                }
                Some("thinking") if role == "assistant" => {
                    if let Some(text) = part.get("thinking").and_then(Value::as_str).filter(|text| !text.is_empty()) {
                        rows.push(text_row(id, "thought", text));
                    }
                }
                Some("tool_use") if role == "assistant" => {
                    let Some(call_id) = part.get("id").and_then(Value::as_str) else { continue };
                    if tools.contains_key(call_id) { continue; }
                    let name = part.get("name").and_then(Value::as_str).unwrap_or("工具");
                    let tool = journal::open_tool(name, "", call_id, part.get("input"), 0);
                    let mut row = text_row(id, "tool", &journal::row_text(&tool, 0));
                    row.tool = Some(journal::view(&tool, 0));
                    tools.insert(call_id.to_string(), (rows.len(), tool));
                    rows.push(row);
                }
                Some("tool_result") if role == "user" => {
                    let Some((row_index, tool)) = part.get("tool_use_id").and_then(Value::as_str)
                        .and_then(|id| tools.get_mut(id)) else { continue };
                    let failed = part.get("is_error").and_then(Value::as_bool).unwrap_or(false);
                    journal::finish_tool(tool, "", "", None, None, failed, 0);
                    tool.output = result_text(part.get("content"));
                    tool.started_at = None;
                    tool.completed_at = None;
                    tool.duration_ms = None;
                    rows[*row_index].tool = Some(journal::view(tool, 0));
                }
                _ => {}
            }
        }
    }
    rows
}

fn split_command_output(text: &str) -> (&str, Option<i64>) {
    let trimmed = text.trim_end();
    let (body, last) = trimmed.rsplit_once('\n').unwrap_or(("", trimmed));
    let exit = last.trim().strip_prefix("[exited with code ")
        .and_then(|code| code.strip_suffix(']')).and_then(|code| code.parse().ok());
    if exit.is_some() { (body.trim_end(), exit) } else { (trimmed, None) }
}

fn read_task_output(session_id: &str, task_id: &str, output_path: &str) -> Option<String> {
    let root = std::env::temp_dir().join("claude").canonicalize().ok()?;
    let path = Path::new(output_path).canonicalize().ok()?;
    let relative = path.strip_prefix(root).ok()?;
    let tasks = relative.parent()?;
    if tasks.file_name()?.to_str()? != "tasks"
        || tasks.parent()?.file_name()?.to_str()? != session_id
        || relative.file_name()?.to_str()? != format!("{task_id}.output")
    {
        return None;
    }
    let mut bytes = Vec::new();
    File::open(path).ok()?.take(64 * 1024).read_to_end(&mut bytes).ok()?;
    let output = String::from_utf8_lossy(&bytes).trim().to_string();
    (!output.is_empty()).then_some(output)
}

fn notification_field<'a>(notice: &'a str, tag: &str) -> Option<&'a str> {
    let (_, rest) = notice.split_once(&format!("<{tag}>"))?;
    let (value, _) = rest.split_once(&format!("</{tag}>"))?;
    Some(value.trim()).filter(|value| !value.is_empty())
}

pub fn find(workspace: &str, call_id: &str) -> Option<TranscriptTool> {
    let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"))?;
    find_in(
        &PathBuf::from(home).join(".claude").join("projects"),
        workspace,
        call_id,
    )
}

pub fn find_in(projects: &Path, workspace: &str, call_id: &str) -> Option<TranscriptTool> {
    if call_id.is_empty() || workspace.trim().is_empty() {
        return None;
    }
    let dir = projects.join(project_key(workspace));
    let mut files = std::fs::read_dir(&dir)
        .ok()?
        .filter_map(|entry| entry.ok())
        .collect::<Vec<_>>();
    files.sort_by_key(|entry| {
        std::cmp::Reverse(entry.metadata().and_then(|meta| meta.modified()).ok())
    });
    let mut found: Option<TranscriptTool> = None;
    for entry in files {
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("jsonl") {
            continue;
        }
        absorb_file(&path, call_id, &mut found);
        if found
            .as_ref()
            .is_some_and(|tool| tool.output.is_some() && has_args(&tool.input))
        {
            break;
        }
    }
    found.filter(|tool| has_args(&tool.input) || tool.output.is_some())
}

fn absorb_file(path: &Path, call_id: &str, found: &mut Option<TranscriptTool>) {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(_) => return,
    };
    for line in BufReader::new(file).lines() {
        let Ok(line) = line else { continue };
        if !line.contains(call_id) {
            continue;
        }
        let Ok(value) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        let Some(content) = value.pointer("/message/content").and_then(Value::as_array) else {
            continue;
        };
        for part in content {
            let id = part.get("id").and_then(Value::as_str);
            let tool_use_id = part.get("tool_use_id").and_then(Value::as_str);
            if part.get("type").and_then(Value::as_str) == Some("tool_use") && id == Some(call_id) {
                let slot = found.get_or_insert(TranscriptTool {
                    name: String::new(),
                    input: Value::Null,
                    output: None,
                    failed: false,
                });
                if let Some(name) = part.get("name").and_then(Value::as_str) {
                    slot.name = name.to_string();
                }
                if let Some(input) = part.get("input") {
                    slot.input = input.clone();
                }
            }
            if part.get("type").and_then(Value::as_str) == Some("tool_result")
                && tool_use_id == Some(call_id)
            {
                let slot = found.get_or_insert(TranscriptTool {
                    name: String::new(),
                    input: Value::Null,
                    output: None,
                    failed: false,
                });
                slot.output = result_text(part.get("content"));
                slot.failed = part
                    .get("is_error")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
            }
        }
    }
}

fn result_text(content: Option<&Value>) -> Option<String> {
    let content = content?;
    if let Some(text) = content.as_str() {
        let text = text.trim();
        return if text.is_empty() {
            None
        } else {
            Some(text.to_string())
        };
    }
    if let Some(parts) = content.as_array() {
        let text = parts
            .iter()
            .filter_map(|part| {
                part.get("text")
                    .and_then(Value::as_str)
                    .or_else(|| part.as_str())
            })
            .collect::<Vec<_>>()
            .join("\n");
        let text = text.trim();
        return if text.is_empty() {
            None
        } else {
            Some(text.to_string())
        };
    }
    None
}

fn has_args(input: &Value) -> bool {
    input.as_object().is_some_and(|object| !object.is_empty())
}

/// Claude 的项目目录名：路径里每个非字母数字都换成 `-`。
fn project_key(workspace: &str) -> String {
    workspace
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '-' })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn background_command_stays_pending_until_its_notification() {
        let launch = serde_json::json!({
            "type": "user",
            "toolUseResult": { "backgroundTaskId": "shell-1" },
            "message": { "content": [{ "type": "tool_result", "tool_use_id": "call-shell" }] }
        });
        let pending = format!("{launch}\n");
        assert!(parse_background_agents(pending.as_bytes(), None)["call-shell"].result.is_none());
        let finished = serde_json::json!({
            "type": "user",
            "message": { "content": "<task-notification><task-id>shell-1</task-id><tool-use-id>call-shell</tool-use-id><status>completed</status><summary>exit code 0</summary></task-notification>" }
        });
        let received = format!("{pending}{finished}\n");
        assert_eq!(
            parse_background_agents(received.as_bytes(), None)["call-shell"].result,
            Some(("completed".into(), None))
        );
    }

    #[test]
    fn command_footer_is_exit_metadata_and_keeps_stdout() {
        assert_eq!(split_command_output("1\r\n\r\n[exited with code 0]\r\n"), ("1", Some(0)));
        assert_eq!(split_command_output("failed\n[exited with code 2]"), ("failed", Some(2)));
        assert_eq!(split_command_output("[exited with code 0]\nstill printing"), ("[exited with code 0]\nstill printing", None));
    }

    #[test]
    fn background_agent_launch_and_result_are_matched_by_both_ids() {
        let launch = serde_json::json!({
            "type": "user",
            "toolUseResult": { "status": "async_launched", "agentId": "child-1" },
            "message": { "content": [{ "type": "tool_result", "tool_use_id": "call-1" }] }
        });
        let notice = |task_id| serde_json::json!({
            "type": "user",
            "message": { "content": format!(
                "<task-notification><task-id>{task_id}</task-id><tool-use-id>call-1</tool-use-id><status>completed</status><result>done</result></task-notification>"
            ) }
        });
        let pending = format!("{launch}\n{}\n", notice("unrelated"));
        assert!(parse_background_agents(pending.as_bytes(), None)["call-1"].result.is_none());
        let complete = format!("{pending}{}\n", notice("child-1"));
        assert_eq!(
            parse_background_agents(complete.as_bytes(), None)["call-1"].result,
            Some(("completed".into(), Some("done".into())))
        );
    }

    #[test]
    fn project_key_matches_claude_directory_name() {
        assert_eq!(
            project_key(r"C:\Users\95233\.fl\dev\workspaces\default"),
            "C--Users-95233--fl-dev-workspaces-default"
        );
    }

    #[test]
    fn tool_use_and_result_are_paired_by_id() {
        let root =
            std::env::temp_dir().join(format!("firstlight-transcript-{}", std::process::id()));
        let dir = root.join(project_key(r"D:\work\demo"));
        std::fs::create_dir_all(&dir).unwrap();
        let call = "call-1";
        let line = format!(
            "{}\n{}\n",
            serde_json::json!({
                "message": { "content": [{ "type": "tool_use", "id": call, "name": "Bash", "input": { "command": "ls -la", "description": "List contents" } }] }
            }),
            serde_json::json!({
                "message": { "content": [{ "type": "tool_result", "tool_use_id": call, "is_error": false, "content": "total 0\n." }] }
            }),
        );
        std::fs::write(dir.join("session.jsonl"), line).unwrap();
        let found = find_in(&root, r"D:\work\demo", call).unwrap();
        assert_eq!(found.name, "Bash");
        assert_eq!(found.input["command"], "ls -la");
        assert_eq!(found.output.as_deref(), Some("total 0\n."));
        std::fs::remove_dir_all(root).ok();
    }
}
