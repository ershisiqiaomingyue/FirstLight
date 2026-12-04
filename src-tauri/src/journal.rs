//! 工具调用按 Orca 的 journal 来记，不把命令和输出压成一行标题。
//!
//! Orca 的 Claude / Codex 适配器写成 `kind: tool-call`：`name`、原始 `input`、
//! `output`、`state`、`durationMs` 分开存。界面再按工具类别取主参数、缩短预览。
//! 这里是同一套规则的 Rust 版。ACP 经常只在 `title` 里给 `Bash(ls -la …)`，
//! 收进 journal 时把括号里的参数提升成 `command` / `file_path` / `query`。

use serde::Serialize;
use serde_json::{Map, Value};

const PREVIEW_CHARS: usize = 80;
const RUNNING_OUTPUT_BYTES: usize = 16 * 1024;
const FINAL_OUTPUT_BYTES: usize = 512 * 1024;

const COMMAND_TOOLS: &[&str] = &[
    "bash",
    "shell",
    "powershell",
    "terminal",
    "execute",
    "exec",
    "local_shell",
    "run_command",
    "run_commands",
    "run_shell_command",
    "shell_command",
    "exec_command",
    "run_terminal_cmd",
    "run_terminal_command",
];

const EDIT_TOOLS: &[&str] = &[
    "edit",
    "multiedit",
    "write",
    "str_replace",
    "apply_patch",
    "diff",
];

#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct ToolCall {
    pub name: String,
    pub call_id: String,
    pub input: Value,
    pub state: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background_agent_title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background_task_kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit_code: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub started_at: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<u64>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolView {
    pub name: String,
    pub call_id: String,
    pub state: String,
    pub background_agent_title: Option<String>,
    pub background_task_kind: Option<String>,
    pub verb: Option<String>,
    pub label: String,
    pub target: String,
    pub title: String,
    pub command: bool,
    pub icon: String,
    pub input: Value,
    pub output: Option<String>,
    pub duration_ms: Option<u64>,
    pub exit_code: Option<i64>,
    pub description: Option<String>,
    pub started_at: Option<u64>,
    pub completed_at: Option<u64>,
}

struct Line {
    verb: Option<&'static str>,
    target: String,
    title: String,
    command: bool,
    icon: &'static str,
}

pub fn open_tool(
    name: &str,
    title: &str,
    call_id: &str,
    input: Option<&Value>,
    at: u64,
) -> ToolCall {
    let name = clean_name(name, title);
    ToolCall {
        input: journal_input(&name, title, input),
        name,
        call_id: call_id.to_string(),
        state: "running".into(),
        background_agent_title: None,
        background_task_kind: None,
        output: None,
        duration_ms: None,
        exit_code: None,
        started_at: Some(at),
        completed_at: None,
    }
}

pub fn note_progress(tool: &mut ToolCall, output: Option<&Value>) {
    if tool.state != "running" {
        return;
    }
    if let Some(text) = output_text(output, true) {
        tool.output = Some(text);
    }
}

pub fn finish_tool(
    tool: &mut ToolCall,
    name: &str,
    title: &str,
    input: Option<&Value>,
    output: Option<&Value>,
    is_error: bool,
    at: u64,
) {
    let cleaned = clean_name(name, title);
    if tool.name.is_empty() || tool.name == "工具" {
        tool.name = cleaned;
    }
    tool.input = journal_input(&tool.name, title, Some(&tool.input));
    if let Some(incoming) = input {
        if !has_primary(&tool.input) && has_primary(incoming) {
            tool.input = journal_input(&tool.name, title, Some(incoming));
        }
    }
    tool.state = if is_error { "failed" } else { "completed" }.into();
    tool.exit_code = exit_code(output).or(tool.exit_code);
    if let Some(text) = output_text(output, false) {
        tool.output = Some(text);
    }
    tool.completed_at = Some(at);
    tool.duration_ms = provider_duration(output)
        .or(provider_duration(input))
        .or_else(|| tool.started_at.and_then(|start| at.checked_sub(start)));
}

pub fn view(tool: &ToolCall, now: u64) -> ToolView {
    let line = classify(tool);
    let duration_ms = tool.duration_ms.or_else(|| match tool.state.as_str() {
        "running" => tool.started_at.and_then(|start| now.checked_sub(start)),
        _ => tool
            .completed_at
            .zip(tool.started_at)
            .and_then(|(end, start)| end.checked_sub(start)),
    });
    ToolView {
        label: row_label(&line, &tool.name),
        verb: line.verb.map(str::to_string),
        target: line.target,
        title: line.title,
        command: line.command,
        icon: line.icon.into(),
        name: tool.name.clone(),
        call_id: tool.call_id.clone(),
        state: tool.state.clone(),
        background_agent_title: tool.background_agent_title.clone(),
        background_task_kind: tool.background_task_kind.clone(),
        input: tool.input.clone(),
        output: tool.output.clone(),
        duration_ms,
        exit_code: tool.exit_code,
        description: text_field(&tool.input, &["description"]),
        started_at: tool.started_at,
        completed_at: tool.completed_at,
    }
}

pub fn row_text(tool: &ToolCall, now: u64) -> String {
    view(tool, now).label
}

fn row_label(line: &Line, name: &str) -> String {
    if line.target.is_empty() {
        name.to_string()
    } else {
        format!("{name}({})", line.target)
    }
}

/// ACP 经常只把工具说明当成输出。transcript 里的 `input` / `tool_result` 到了之后补上。
pub fn merge_transcript(
    tool: &mut ToolCall,
    name: &str,
    input: Value,
    output: Option<String>,
    failed: bool,
) {
    if !name.trim().is_empty() && (tool.name.is_empty() || tool.name == "工具") {
        tool.name = name.to_string();
    }
    if !has_primary(&tool.input) && has_primary(&input) {
        tool.input = input;
    }
    let description = tool
        .input
        .get("description")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    if let Some(output) = output.filter(|text| !text.trim().is_empty()) {
        let current = tool.output.as_deref().unwrap_or("").trim().to_string();
        if current.is_empty() || (!description.is_empty() && current == description) {
            tool.output = Some(output);
            if failed && tool.state != "running" {
                tool.state = "failed".into();
            }
        }
    }
}

fn classify(tool: &ToolCall) -> Line {
    let category = category(&tool.name);
    let command = category == "command";
    let running = tool.state == "running";
    let failed = tool.state == "failed";
    let completed = tool.state == "completed";
    let full_command = if command {
        command_text(&tool.input)
    } else {
        None
    };
    let display = describe_input(&tool.input);
    let (verb, target, title, icon) = if command {
        let target = full_command
            .as_deref()
            .map(summarize)
            .unwrap_or_else(|| display.clone());
        let title = full_command.clone().unwrap_or_else(|| target.clone());
        let verb = if running {
            Some("running")
        } else if completed || failed || tool.exit_code.is_some() {
            Some("ran")
        } else {
            None
        };
        (verb, target, title, "terminal")
    } else if category == "read" || category == "edit" {
        let path = file_path(&tool.input);
        let target = path
            .as_deref()
            .map(base_name)
            .unwrap_or_else(|| display.clone());
        let title = path.unwrap_or_else(|| target.clone());
        let verb = if category == "read" {
            if running {
                Some("reading")
            } else if failed {
                Some("triedRead")
            } else if completed {
                Some("read")
            } else {
                None
            }
        } else if running {
            Some("editing")
        } else if failed {
            Some("triedEdit")
        } else if completed {
            Some("edited")
        } else {
            None
        };
        let icon = if category == "read" {
            "file-text"
        } else {
            "file-pen"
        };
        (verb, target, title, icon)
    } else if category == "search" {
        let verb = phase_verb(
            running,
            completed,
            failed,
            "searching",
            "searched",
            "triedSearch",
        );
        (verb, display.clone(), display, "search")
    } else if category == "list" {
        let verb = phase_verb(running, completed, failed, "listing", "listed", "triedList");
        (verb, display.clone(), display.clone(), "folder")
    } else if category == "web" {
        if tool.name.eq_ignore_ascii_case("webfetch") {
            let url = text_field(&tool.input, &["url"]).unwrap_or_else(|| display.clone());
            let target = url
                .trim_start_matches("https://")
                .trim_start_matches("http://")
                .to_string();
            let verb = phase_verb(
                running,
                completed,
                failed,
                "fetching",
                "fetched",
                "triedFetch",
            );
            (verb, target, url, "globe")
        } else {
            let verb = phase_verb(
                running,
                completed,
                failed,
                "searchingWeb",
                "searchedWeb",
                "triedSearchWeb",
            );
            (verb, display.clone(), display, "globe")
        }
    } else if category == "subagent" {
        (Some("subagent"), display.clone(), display, "bot")
    } else if category == "plan" {
        (None, display.clone(), display, "clipboard-list")
    } else {
        (None, display.clone(), display, "wrench")
    };
    Line {
        verb,
        target,
        title,
        command,
        icon,
    }
}

fn phase_verb(
    running: bool,
    completed: bool,
    failed: bool,
    running_verb: &'static str,
    completed_verb: &'static str,
    failed_verb: &'static str,
) -> Option<&'static str> {
    if running {
        Some(running_verb)
    } else if completed {
        Some(completed_verb)
    } else if failed {
        Some(failed_verb)
    } else {
        None
    }
}

fn category(name: &str) -> &'static str {
    let word = name.trim().to_ascii_lowercase();
    if COMMAND_TOOLS.contains(&word.as_str()) {
        return "command";
    }
    if word.starts_with("mcp__") || word.contains("mcp") {
        return "mcp";
    }
    match word.as_str() {
        "read" | "fileread" => "read",
        "grep" | "glob" | "search" | "find" => "search",
        "list" | "ls" => "list",
        "webfetch" | "websearch" | "web_search" | "web search" => "web",
        "task" | "agent" | "subagent" => "subagent",
        "todowrite" | "update_plan" | "plan" => "plan",
        _ if EDIT_TOOLS.contains(&word.as_str()) => "edit",
        _ => "other",
    }
}

fn journal_input(name: &str, title: &str, input: Option<&Value>) -> Value {
    let mut object = match input {
        Some(Value::Object(map)) => map.clone(),
        Some(Value::String(text)) => {
            let trimmed = text.trim();
            if trimmed.starts_with('{') || trimmed.starts_with('[') {
                if let Ok(Value::Object(map)) = serde_json::from_str(trimmed) {
                    map
                } else {
                    Map::from_iter([("command".into(), Value::String(text.clone()))])
                }
            } else if trimmed.is_empty() {
                Map::new()
            } else {
                Map::from_iter([("command".into(), Value::String(text.clone()))])
            }
        }
        _ => Map::new(),
    };
    lift_title(name, title, &mut object);
    Value::Object(object)
}

fn lift_title(name: &str, title: &str, input: &mut Map<String, Value>) {
    if has_primary(&Value::Object(input.clone())) {
        return;
    }
    let Some(argument) = title_argument(title) else {
        return;
    };
    let key = match category(name) {
        "command" => "command",
        "read" | "edit" => "file_path",
        "search" | "list" => "query",
        "web" if name.eq_ignore_ascii_case("webfetch") => "url",
        "web" => "query",
        _ => "description",
    };
    input.insert(key.into(), Value::String(argument));
}

fn title_argument(title: &str) -> Option<String> {
    let title = title.trim();
    let open = title.find('(')?;
    if !title.ends_with(')') || open + 1 >= title.len() {
        return None;
    }
    let inside = title[open + 1..title.len() - 1].trim();
    if inside.is_empty() {
        None
    } else {
        Some(inside.to_string())
    }
}

fn has_primary(value: &Value) -> bool {
    let Some(object) = value.as_object() else {
        return false;
    };
    [
        "query",
        "pattern",
        "directory",
        "command",
        "cmd",
        "url",
        "file_path",
        "filePath",
        "path",
    ]
    .into_iter()
    .any(|key| {
        object
            .get(key)
            .and_then(Value::as_str)
            .is_some_and(|text| !text.trim().is_empty())
    })
}

fn describe_input(input: &Value) -> String {
    if let Some(path) = file_path(input) {
        if !is_search(input) {
            return summarize_path(&path);
        }
    }
    if let Some(primary) = primary_arg(input) {
        return summarize(&primary);
    }
    match input {
        Value::String(text) => summarize(text),
        Value::Object(map) if map.is_empty() => String::new(),
        other => summarize(&serde_json::to_string(other).unwrap_or_default()),
    }
}

fn is_search(input: &Value) -> bool {
    text_field(input, &["query", "pattern"]).is_some()
}

fn file_path(input: &Value) -> Option<String> {
    if is_search(input) {
        return text_field(input, &["file_path", "filePath", "notebook_path"]);
    }
    text_field(input, &["file_path", "filePath", "path", "notebook_path"]).or_else(|| {
        input
            .get("changes")
            .and_then(Value::as_array)
            .and_then(|changes| {
                changes
                    .iter()
                    .find_map(|change| change.get("path")?.as_str().map(str::to_string))
            })
    })
}

fn primary_arg(input: &Value) -> Option<String> {
    text_field(
        input,
        &[
            "query",
            "pattern",
            "directory",
            "command",
            "cmd",
            "url",
            "description",
        ],
    )
}

fn text_field(input: &Value, keys: &[&str]) -> Option<String> {
    let object = input.as_object()?;
    for key in keys {
        if let Some(value) = object.get(*key) {
            if let Some(text) = value.as_str() {
                let text = text.trim();
                if !text.is_empty() {
                    return Some(text.to_string());
                }
            }
            if let Some(parts) = value.as_array() {
                let words: Vec<&str> = parts.iter().filter_map(Value::as_str).collect();
                if !words.is_empty() && words.len() == parts.len() {
                    return Some(words.join(" "));
                }
            }
        }
    }
    None
}

fn command_text(input: &Value) -> Option<String> {
    text_field(input, &["command", "cmd"]).map(|command| unwrap_login_shell(&command))
}

fn base_name(path: &str) -> String {
    path.rsplit(['\\', '/'])
        .find(|part| !part.is_empty())
        .unwrap_or(path)
        .to_string()
}

fn summarize_path(path: &str) -> String {
    let collapsed = collapse_space(path);
    if collapsed.chars().count() <= PREVIEW_CHARS {
        return collapsed;
    }
    let tail: String = collapsed
        .chars()
        .rev()
        .take(PREVIEW_CHARS.saturating_sub(1))
        .collect::<String>()
        .chars()
        .rev()
        .collect();
    let boundary = tail.find(['\\', '/']).unwrap_or(0);
    if boundary > 0 {
        format!("…{}", &tail[boundary..])
    } else {
        format!("…{tail}")
    }
}

fn summarize(text: &str) -> String {
    let collapsed = collapse_space(&unwrap_login_shell(text));
    if collapsed.chars().count() <= PREVIEW_CHARS {
        collapsed
    } else {
        let mut short: String = collapsed.chars().take(PREVIEW_CHARS - 1).collect();
        short.push('…');
        short
    }
}

fn collapse_space(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn clean_name(name: &str, title: &str) -> String {
    let source = if name.trim().is_empty() || name == "工具" {
        title
    } else {
        name
    };
    let short = source.split(['(', '"']).next().unwrap_or(source).trim();
    if short.is_empty() {
        "工具".into()
    } else {
        short.to_string()
    }
}

fn output_text(output: Option<&Value>, running: bool) -> Option<String> {
    let value = output?;
    let mut text = String::new();
    if let Some(raw) = value.as_str() {
        text = raw.to_string();
    } else if let Some(raw) = value.get("text").and_then(Value::as_str) {
        text = raw.to_string();
    } else if let Some(raw) = value.get("stdout").and_then(Value::as_str) {
        text = raw.to_string();
    }
    if let Some(diffs) = value.get("diffs").filter(|diffs| !diffs.is_null()) {
        if !text.is_empty() {
            text.push('\n');
        }
        text.push_str(&serde_json::to_string_pretty(diffs).unwrap_or_default());
    }
    if text.trim().is_empty() {
        return None;
    }
    Some(clip_bytes(
        &text,
        if running {
            RUNNING_OUTPUT_BYTES
        } else {
            FINAL_OUTPUT_BYTES
        },
    ))
}

fn clip_bytes(text: &str, max: usize) -> String {
    if text.len() <= max {
        return text.to_string();
    }
    let mut end = max;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}\n[输出已截断]", &text[..end])
}

fn exit_code(output: Option<&Value>) -> Option<i64> {
    let value = output?;
    value
        .get("exitCode")
        .or_else(|| value.get("exit_code"))
        .and_then(Value::as_i64)
}

fn provider_duration(value: Option<&Value>) -> Option<u64> {
    let value = value?;
    value
        .get("durationMs")
        .or_else(|| value.get("duration_ms"))
        .and_then(Value::as_u64)
}

/// 去掉 `bash -c "…"` 这种整段都是一个引号词的包装。管道和没配对的引号保持原样。
fn unwrap_login_shell(command: &str) -> String {
    let Some(rest) = login_shell_body(command) else {
        return command.to_string();
    };
    match shell_words(rest) {
        Some(words) if words.len() == 1 => words
            .into_iter()
            .next()
            .unwrap_or_else(|| command.to_string()),
        _ => command.to_string(),
    }
}

fn login_shell_body(command: &str) -> Option<&str> {
    let mut rest = command.trim_start();
    if let Some(slash) = rest.rfind(['\\', '/']) {
        let prefix = &rest[..=slash];
        if !prefix.contains(['\'', '"']) {
            rest = &rest[slash + 1..];
        }
    }
    let lower = rest.to_ascii_lowercase();
    let name_len = [
        "bash.exe", "zsh.exe", "fish.exe", "dash.exe", "ksh.exe", "sh.exe", "bash", "zsh", "fish",
        "dash", "ksh", "sh",
    ]
    .into_iter()
    .find(|name| {
        lower.starts_with(name)
            && rest[name.len()..].starts_with(|ch: char| ch.is_ascii_whitespace())
    })
    .map(str::len)?;
    rest = rest[name_len..].trim_start();
    if !rest.starts_with('-') {
        return None;
    }
    let flag_end = rest.find(char::is_whitespace)?;
    let flag = &rest[1..flag_end];
    if !flag.to_ascii_lowercase().contains('c') {
        return None;
    }
    let body = rest[flag_end..].trim_start();
    if body.starts_with(['\'', '"']) {
        Some(body)
    } else {
        None
    }
}

fn shell_words(text: &str) -> Option<Vec<String>> {
    let chars: Vec<char> = text.chars().collect();
    let mut words = Vec::new();
    let mut word: Option<String> = None;
    let mut index = 0;
    while index < chars.len() {
        let char = chars[index];
        if char == ' ' || char == '\t' {
            if let Some(current) = word.take() {
                words.push(current);
            }
            index += 1;
            continue;
        }
        let current = word.get_or_insert_with(String::new);
        if char == '\'' {
            let end = chars[index + 1..].iter().position(|item| *item == '\'')? + index + 1;
            current.extend(chars[index + 1..end].iter());
            index = end + 1;
        } else if char == '"' {
            index += 1;
            while index < chars.len() && chars[index] != '"' {
                if chars[index] == '\\' && index + 1 < chars.len() {
                    let next = chars[index + 1];
                    if "$`\"\\\n".contains(next) {
                        if next != '\n' {
                            current.push(next);
                        }
                        index += 2;
                        continue;
                    }
                }
                current.push(chars[index]);
                index += 1;
            }
            if index >= chars.len() {
                return None;
            }
            index += 1;
        } else if char == '\\' && index + 1 < chars.len() {
            if chars[index + 1] != '\n' {
                current.push(chars[index + 1]);
            }
            index += 2;
        } else if is_plain_word(char) {
            current.push(char);
            index += 1;
        } else {
            return None;
        }
    }
    if let Some(current) = word {
        words.push(current);
    }
    Some(words)
}

fn is_plain_word(char: char) -> bool {
    char.is_ascii_alphanumeric() || "@%+=:,./]_-".contains(char)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn bash_title_becomes_command_and_keeps_output() {
        let mut tool = open_tool(
            "Bash",
            r#"Bash(ls -la "src")"#,
            "call-1",
            Some(&json!({ "title": r#"Bash(ls -la "src")"# })),
            1_000,
        );
        assert_eq!(tool.name, "Bash");
        assert_eq!(tool.input["command"], r#"ls -la "src""#);
        assert_eq!(view(&tool, 1_200).label, r#"Bash(ls -la "src")"#);

        finish_tool(
            &mut tool,
            "",
            r#"Bash(ls -la "src")"#,
            Some(&json!({ "title": r#"Bash(ls -la "src")"# })),
            Some(&json!({ "text": "Cargo.toml\nsrc\n" })),
            false,
            1_458,
        );
        let shown = view(&tool, 2_000);
        assert_eq!(tool.input["command"], r#"ls -la "src""#);
        assert_eq!(shown.state, "completed");
        assert_eq!(shown.duration_ms, Some(458));
        assert_eq!(shown.output.as_deref(), Some("Cargo.toml\nsrc\n"));
        assert_eq!(shown.label, r#"Bash(ls -la "src")"#);
        assert_eq!(shown.title, r#"ls -la "src""#);
    }

    #[test]
    fn raw_command_input_wins_over_title() {
        let tool = open_tool(
            "Bash",
            "Bash",
            "call-2",
            Some(&json!({ "command": "pwd", "cwd": "D:/workspace" })),
            10,
        );
        assert_eq!(tool.input["command"], "pwd");
        assert_eq!(view(&tool, 10).target, "pwd");
    }

    #[test]
    fn login_shell_wrapper_is_unwrapped_before_preview() {
        let tool = open_tool(
            "shell",
            "",
            "call-3",
            Some(&json!({ "command": r#"bash -lc "ls -la""# })),
            0,
        );
        assert_eq!(view(&tool, 0).target, "ls -la");
        let pipeline = open_tool(
            "shell",
            "",
            "call-4",
            Some(&json!({ "command": "ls | wc -l" })),
            0,
        );
        assert_eq!(view(&pipeline, 0).target, "ls | wc -l");
    }

    #[test]
    fn read_row_uses_file_name_and_search_keeps_query() {
        let read = open_tool(
            "Read",
            "Read",
            "call-5",
            Some(&json!({ "file_path": "src/main.rs" })),
            0,
        );
        let shown = view(&read, 0);
        assert_eq!(shown.label, "Read(main.rs)");
        assert_eq!(shown.title, "src/main.rs");
        assert_eq!(shown.icon, "file-text");

        let search = open_tool(
            "Grep",
            "Grep",
            "call-6",
            Some(&json!({ "pattern": "tool_call", "path": "src" })),
            0,
        );
        assert_eq!(view(&search, 0).label, "Grep(tool_call)");
    }

    #[test]
    fn provider_duration_overrides_local_clock() {
        let mut tool = open_tool("Bash", "", "call-7", Some(&json!({ "command": "true" })), 0);
        finish_tool(
            &mut tool,
            "Bash",
            "",
            None,
            Some(&json!({ "text": "ok", "durationMs": 12 })),
            false,
            9_000,
        );
        assert_eq!(tool.duration_ms, Some(12));
    }
}
