//! Claude 系引擎的回合用量(ACP 协议本身不带 usage)。
//!
//! `session/update` 只有文本、思考、工具调用和计划,协议里没有 token 或成本字段
//! (vendored schema 里也没有 usage 类型),所以任何 ACP 引擎都不会「上报」用量。
//! 但 claude-code-acp 跑的是官方 CLI,回合结束会把这一轮写进
//! `~/.claude/projects/<encoded-cwd>/<session-id>.jsonl`:每条 assistant 消息带
//! `message.usage`,`cost-state` 行带累计美元金额。
//!
//! 这里不去猜编码之外的路径:回合开始记下转录文件的末尾偏移(和当时的累计成本),
//! 回合结束后**只读新增的那一段**,汇总成本回合的用量。这样既不需要 CLI 配合,
//! 也不会把历史回合重复计一遍。
//!
//! 这里产出的 JSON 与 `agent-core` 的 `AgentUsage` 同形(camelCase),
//! 由上层反转成强类型后填进终止事件,前端用量条因此有真实读数。

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

/// 找最后一个 `cost-state` 时回看的字节数。
const COST_TAIL_BYTES: u64 = 256 * 1024;

/// 回合开始时的读取起点。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct TurnBaseline {
    /// 回合开始时的转录长度(字节)。文件只追加,这段之前的内容与本回合无关。
    pub offset: u64,
    /// 回合开始前累计成本(美元);`None` 表示此前还没有成本读数。
    pub total_cost_usd: Option<f64>,
}

/// 一回合的厂商侧用量。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TurnUsage {
    /// 未命中缓存的输入 token。
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cached_input_tokens: u64,
    pub cache_creation_input_tokens: u64,
    pub reasoning_tokens: u64,
    /// 最后一次请求的上下文规模(输入 + 缓存命中 + 缓存写入)。
    pub context_tokens: u64,
    /// 最后一次请求的三个输入计数,给「单次请求缓存命中」用。
    pub latest_input_tokens: u64,
    pub latest_cached_input_tokens: u64,
    pub latest_cache_creation_input_tokens: u64,
    pub total_cost: Option<f64>,
    pub currency: Option<String>,
}

impl TurnUsage {
    /// 转成 `AgentUsage` 的 JSON 形态。
    ///
    /// `AgentUsage` 里多数字段没有 serde 默认值,所以这里把每个键都写全
    /// (没读到的写 `null`),避免上层反序列化失败。
    pub fn to_agent_usage_json(&self) -> Value {
        json!({
            "inputTokens": self.input_tokens,
            "outputTokens": self.output_tokens,
            "cachedInputTokens": self.cached_input_tokens,
            "cacheCreationInputTokens": self.cache_creation_input_tokens,
            "reasoningTokens": self.reasoning_tokens,
            // 计数是 Anthropic 口径(input 不含缓存,缓存读写单列),
            // 前端的命中率按这个口径算,所以这里必须声明。
            "providerKind": "anthropic",
            "contextTokens": self.context_tokens,
            "contextWindow": Value::Null,
            // AgentUsage 里这两个键也没有默认值,同样要写全。
            "cacheStatsSource": Value::Null,
            "cacheStats": Value::Null,
            "inputCost": Value::Null,
            "outputCost": Value::Null,
            "totalCost": self.total_cost,
            "currency": self.currency,
            "latestRequestUsage": {
                "providerKind": "anthropic",
                "inputTokens": self.latest_input_tokens,
                "cachedInputTokens": self.latest_cached_input_tokens,
                "cacheCreationInputTokens": self.latest_cache_creation_input_tokens,
            },
        })
    }
}

/// 工作目录 → Claude 的工程目录名(`D:\a\b` → `D--a-b`)。
pub fn encode_project_dir(cwd: &Path) -> String {
    cwd.to_string_lossy()
        .chars()
        .map(|c| if matches!(c, '\\' | '/' | ':') { '-' } else { c })
        .collect()
}

/// 会话转录文件的位置。
///
/// 先按工程目录名直连;目录名编码随 CLI 版本变过(盘符/分隔符),所以再按会话 id
/// 兜底找一遍 —— 会话 id 本身就是文件名,不会重名。
pub fn transcript_path(cwd: &Path, session_id: &str) -> Option<PathBuf> {
    if session_id.is_empty() {
        return None;
    }
    let projects = crate::profile::home_dir()?.join(".claude").join("projects");
    let direct = projects
        .join(encode_project_dir(cwd))
        .join(format!("{session_id}.jsonl"));
    if direct.is_file() {
        return Some(direct);
    }
    let entries = std::fs::read_dir(&projects).ok()?;
    entries
        .flatten()
        .map(|entry| entry.path().join(format!("{session_id}.jsonl")))
        .find(|candidate| candidate.is_file())
}

/// 回合开始前的基线。文件还不存在时给默认值(整份文件都算本回合)。
pub fn turn_baseline(cwd: &Path, session_id: &str) -> TurnBaseline {
    let Some(path) = transcript_path(cwd, session_id) else {
        return TurnBaseline::default();
    };
    let offset = std::fs::metadata(&path).map(|meta| meta.len()).unwrap_or(0);
    TurnBaseline {
        offset,
        total_cost_usd: last_cost_usd(&path),
    }
}

/// 读取基线之后新增的用量。没有任何 assistant 计数就是 `None`。
pub fn turn_usage(cwd: &Path, session_id: &str, baseline: &TurnBaseline) -> Option<TurnUsage> {
    let path = transcript_path(cwd, session_id)?;
    let tail = read_from(&path, baseline.offset)?;
    let mut usage = TurnUsage::default();
    let mut assistant_lines = 0usize;
    let mut cumulative_cost: Option<f64> = None;
    // 同一个请求会按内容块写成多行(每行都带整请求的 usage),按请求 id 只计一次,
    // 否则回合总量会成倍放大。
    let mut counted_requests = std::collections::HashSet::new();
    for line in tail.lines() {
        let line = line.trim();
        if !line.starts_with('{') {
            continue;
        }
        let Ok(value) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        // `-p` 形态的 result 行也带总成本,和 cost-state 二选一都认。
        if let Some(cost) = value.get("total_cost_usd").and_then(Value::as_f64) {
            cumulative_cost = Some(cost);
        }
        match value.get("type").and_then(Value::as_str) {
            Some("assistant") => {
                let Some(message) = value.get("message") else {
                    continue;
                };
                let Some(reported) = message.get("usage") else {
                    continue;
                };
                let request_id = message
                    .get("id")
                    .and_then(Value::as_str)
                    .or_else(|| value.get("requestId").and_then(Value::as_str))
                    .or_else(|| value.get("uuid").and_then(Value::as_str));
                if let Some(id) = request_id {
                    if !counted_requests.insert(id.to_string()) {
                        continue;
                    }
                }
                let counter = |key: &str| {
                    reported
                        .get(key)
                        .and_then(Value::as_u64)
                        .unwrap_or(0)
                };
                let input = counter("input_tokens");
                let cached = counter("cache_read_input_tokens");
                let creation = counter("cache_creation_input_tokens");
                let output = counter("output_tokens");
                // 全零是一行没有上报计数的痕迹(例如 API 报错留的记录),不算用量。
                if input == 0 && cached == 0 && creation == 0 && output == 0 {
                    continue;
                }
                usage.input_tokens = usage.input_tokens.saturating_add(input);
                usage.output_tokens = usage.output_tokens.saturating_add(output);
                usage.cached_input_tokens = usage.cached_input_tokens.saturating_add(cached);
                usage.cache_creation_input_tokens =
                    usage.cache_creation_input_tokens.saturating_add(creation);
                usage.reasoning_tokens = usage.reasoning_tokens.saturating_add(
                    reported
                        .get("output_tokens_details")
                        .and_then(|detail| detail.get("thinking_tokens"))
                        .and_then(Value::as_u64)
                        .unwrap_or(0),
                );
                usage.context_tokens = input.saturating_add(cached).saturating_add(creation);
                usage.latest_input_tokens = input;
                usage.latest_cached_input_tokens = cached;
                usage.latest_cache_creation_input_tokens = creation;
                assistant_lines += 1;
            }
            Some("cost-state") => {
                if let Some(cost) = value.get("totalCostUSD").and_then(Value::as_f64) {
                    cumulative_cost = Some(cost);
                }
            }
            _ => {}
        }
    }
    if assistant_lines == 0 {
        return None;
    }
    usage.total_cost = match (cumulative_cost, baseline.total_cost_usd) {
        (Some(after), Some(before)) => Some((after - before).max(0.0)),
        (Some(after), None) => Some(after.max(0.0)),
        _ => None,
    };
    usage.currency = usage.total_cost.map(|_| "USD".to_string());
    Some(usage)
}

/// 从 `offset` 读到末尾;文件被截短(重建/轮换)时退回整份读。
fn read_from(path: &Path, offset: u64) -> Option<String> {
    let mut file = File::open(path).ok()?;
    let length = file.metadata().ok()?.len();
    let start = if length < offset { 0 } else { offset };
    file.seek(SeekFrom::Start(start)).ok()?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).ok()?;
    // 起点可能切在多字节字符中间,用 lossy 不做整体丢弃。
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

/// 文件末尾最后一次累计成本。
fn last_cost_usd(path: &Path) -> Option<f64> {
    let mut file = File::open(path).ok()?;
    let length = file.metadata().ok()?.len();
    file.seek(SeekFrom::Start(length.saturating_sub(COST_TAIL_BYTES)))
        .ok()?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).ok()?;
    let text = String::from_utf8_lossy(&bytes);
    text.lines().rev().find_map(|line| {
        if !line.contains("\"cost-state\"") {
            return None;
        }
        let value: Value = serde_json::from_str(line.trim()).ok()?;
        value.get("totalCostUSD").and_then(Value::as_f64)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::sync::Mutex;

    /// 这几个用例要改 `USERPROFILE`,并行跑会互相踩,串起来。
    static ENV_LOCK: Mutex<()> = Mutex::new(());

    fn write_transcript(name: &str, lines: &[&str]) -> (PathBuf, PathBuf, String) {
        let root = std::env::temp_dir().join(format!("acp-usage-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let project = root
            .join(".claude")
            .join("projects")
            .join(encode_project_dir(Path::new("/work/demo")));
        std::fs::create_dir_all(&project).unwrap();
        std::env::set_var("USERPROFILE", &root);
        std::env::set_var("HOME", &root);
        let session = "session-1".to_string();
        let path = project.join(format!("{session}.jsonl"));
        let mut file = File::create(&path).unwrap();
        for line in lines {
            writeln!(file, "{line}").unwrap();
        }
        (root, path, session)
    }

    const ASSISTANT_ONE: &str = r#"{"type":"assistant","message":{"usage":{"input_tokens":10,"output_tokens":4,"cache_read_input_tokens":100,"cache_creation_input_tokens":2,"output_tokens_details":{"thinking_tokens":1}}}}"#;
    const ASSISTANT_TWO: &str = r#"{"type":"assistant","message":{"usage":{"input_tokens":20,"output_tokens":6,"cache_read_input_tokens":200,"cache_creation_input_tokens":0}}}"#;

    #[test]
    fn reads_only_the_lines_added_by_the_turn() {
        let _guard = ENV_LOCK.lock().unwrap();
        let (_root, path, session) = write_transcript("diff", &[ASSISTANT_ONE]);
        let cwd = Path::new("/work/demo");
        let baseline = turn_baseline(cwd, &session);
        assert!(baseline.offset > 0);
        assert_eq!(turn_usage(cwd, &session, &baseline), None, "本轮还没写东西");

        let mut file = std::fs::OpenOptions::new().append(true).open(&path).unwrap();
        writeln!(file, "{ASSISTANT_TWO}").unwrap();
        writeln!(
            file,
            r#"{{"type":"cost-state","totalCostUSD":0.25}}"#
        )
        .unwrap();

        let usage = turn_usage(cwd, &session, &baseline).expect("本轮用量");
        assert_eq!(usage.input_tokens, 20);
        assert_eq!(usage.output_tokens, 6);
        assert_eq!(usage.cached_input_tokens, 200);
        assert_eq!(usage.context_tokens, 220);
        assert_eq!(usage.total_cost, Some(0.25));
        assert_eq!(usage.currency.as_deref(), Some("USD"));
    }

    #[test]
    fn cost_is_the_difference_from_the_baseline() {
        let _guard = ENV_LOCK.lock().unwrap();
        let (_root, path, session) = write_transcript(
            "cost",
            &[ASSISTANT_ONE, r#"{"type":"cost-state","totalCostUSD":0.10}"#],
        );
        let cwd = Path::new("/work/demo");
        let baseline = turn_baseline(cwd, &session);
        assert_eq!(baseline.total_cost_usd, Some(0.10));

        let mut file = std::fs::OpenOptions::new().append(true).open(&path).unwrap();
        writeln!(file, "{ASSISTANT_TWO}").unwrap();
        writeln!(file, r#"{{"type":"cost-state","totalCostUSD":0.40}}"#).unwrap();

        let usage = turn_usage(cwd, &session, &baseline).unwrap();
        let cost = usage.total_cost.expect("成本应该按差值算出来");
        assert!((cost - 0.30).abs() < 1e-9, "cost = {cost}");
        let json = usage.to_agent_usage_json();
        assert_eq!(json["providerKind"], "anthropic");
        assert_eq!(json["inputTokens"], 20);
        assert_eq!(json["latestRequestUsage"]["cachedInputTokens"], 200);
        assert!(json.get("contextWindow").is_some(), "AgentUsage 的键要写全");
    }

    #[test]
    fn missing_transcript_is_not_an_error() {
        let _guard = ENV_LOCK.lock().unwrap();
        std::env::set_var("USERPROFILE", std::env::temp_dir().join("acp-usage-absent"));
        let cwd = Path::new("/work/demo");
        assert_eq!(turn_baseline(cwd, "nope"), TurnBaseline::default());
        assert_eq!(turn_usage(cwd, "nope", &TurnBaseline::default()), None);
    }

    /// 同一请求按内容块写成多行,每行都带整请求的 usage;all-zero 行不算用量。
    const ASSISTANT_DUPLICATED: &str = r#"{"type":"assistant","uuid":"u1","message":{"id":"req-1","usage":{"input_tokens":20,"output_tokens":6,"cache_read_input_tokens":200,"cache_creation_input_tokens":0}}}"#;

    #[test]
    fn one_request_written_twice_is_counted_once() {
        let _guard = ENV_LOCK.lock().unwrap();
        let (_root, path, session) = write_transcript("dedupe", &[ASSISTANT_ONE]);
        let cwd = Path::new("/work/demo");
        let baseline = turn_baseline(cwd, &session);
        let mut file = std::fs::OpenOptions::new().append(true).open(&path).unwrap();
        writeln!(file, "{ASSISTANT_DUPLICATED}").unwrap();
        writeln!(file, "{}", ASSISTANT_DUPLICATED.replace("\"u1\"", "\"u2\"")).unwrap();
        writeln!(
            file,
            "{}",
            r#"{"type":"assistant","message":{"id":"req-0","usage":{"input_tokens":0,"output_tokens":0}}}"#
        )
        .unwrap();

        let usage = turn_usage(cwd, &session, &baseline).expect("本轮用量");
        assert_eq!(usage.input_tokens, 20, "重复行不能重复计");
        assert_eq!(usage.output_tokens, 6);
        assert_eq!(usage.context_tokens, 220);
        assert_eq!(usage.total_cost, None, "没有 cost-state 就没有成本读数");

        let json = usage.to_agent_usage_json();
        for key in ["cacheStats", "cacheStatsSource", "contextTokens", "outputCost"] {
            assert!(json.get(key).is_some(), "{key} 没有 serde 默认值,必须写全");
        }
    }
}
