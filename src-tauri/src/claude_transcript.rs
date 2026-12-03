//! Claude Code 把完整的 `tool_use.input` 和 `tool_result` 写在项目 transcript 里。
//! ACP 这一路经常只剩工具说明，所以按 Orca 的做法回读 transcript，用 `tool_use_id` 对上。

use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

use serde_json::Value;

pub struct TranscriptTool {
    pub name: String,
    pub input: Value,
    pub output: Option<String>,
    pub failed: bool,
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
