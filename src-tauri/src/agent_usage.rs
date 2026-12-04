use std::{env, future::Future, path::PathBuf, process::Stdio, time::Duration};

use serde::Serialize;
use serde_json::Value;
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    process::Command,
};

const DEADLINE: Duration = Duration::from_secs(12);
type ReadResult = Result<Vec<UsageWindow>, &'static str>;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageWindow {
    label: String,
    used_percent: f64,
    resets_at: Option<Value>,
}

#[derive(Serialize)]
pub struct ProviderUsage {
    id: &'static str,
    windows: Vec<UsageWindow>,
    error: Option<&'static str>,
}

async fn provider(id: &'static str, read: impl Future<Output = ReadResult>) -> ProviderUsage {
    match tokio::time::timeout(DEADLINE, read).await {
        Ok(Ok(windows)) if !windows.is_empty() => ProviderUsage {
            id,
            windows,
            error: None,
        },
        result => ProviderUsage {
            id,
            windows: vec![],
            error: Some(match result {
                Ok(Err(error)) => error,
                Err(_) => "查询超时",
                _ => "账号未返回用量额度",
            }),
        },
    }
}

#[tauri::command]
pub async fn load_agent_usage() -> Vec<ProviderUsage> {
    let (codex, claude) = tokio::join!(
        provider("codex", read_codex()),
        provider("claude", read_claude()),
    );
    vec![codex, claude]
}

async fn read_codex() -> ReadResult {
    let executable = acp_core::resolve_program("codex")
        .or_else(|error| {
            let entry = agent_catalog::catalog()
                .iter()
                .find(|entry| entry.id == "codex");
            entry
                .and_then(|entry| agent_catalog::probe(entry).cli)
                .ok_or(error)
        })
        .map_err(|_| "未找到 Codex 命令")?;
    let mut command = Command::new(executable);
    command
        .args(["app-server"])
        .envs(os_core::network::child_proxy_environment())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    #[cfg(windows)]
    command.creation_flags(0x08000000);
    let mut child = command.spawn().map_err(|_| "无法启动 Codex")?;
    let mut send = child.stdin.take().ok_or("无法连接 Codex")?;
    let mut receive = BufReader::new(child.stdout.take().ok_or("无法连接 Codex")?).lines();
    send.write_all(b"{\"id\":1,\"method\":\"initialize\",\"params\":{\"clientInfo\":{\"name\":\"firstlight\",\"version\":\"0.1.0\"}}}\n")
        .await.map_err(|_| "无法连接 Codex")?;
    while let Some(line) = receive
        .next_line()
        .await
        .map_err(|_| "无法读取 Codex 响应")?
    {
        let Ok(response) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        match response["id"].as_i64() {
            Some(1) if response.get("error").is_none() => send
                .write_all(b"{\"method\":\"initialized\"}\n{\"id\":2,\"method\":\"account/rateLimits/read\"}\n")
                .await.map_err(|_| "无法连接 Codex")?,
            Some(2) if response.get("result").is_some() => return Ok(codex_windows(&response["result"])),
            Some(1 | 2) => return Err("无法读取额度，请检查 Codex 登录或代理"),
            _ => {}
        }
    }
    Err("Codex 未返回额度")
}

fn window(label: String, percent: Option<f64>, reset: &Value) -> Option<UsageWindow> {
    let used_percent = percent.filter(|value| value.is_finite())?.clamp(0.0, 100.0);
    Some(UsageWindow {
        label,
        used_percent,
        resets_at: (reset.is_number() || reset.is_string()).then(|| reset.clone()),
    })
}

fn codex_windows(result: &Value) -> Vec<UsageWindow> {
    let mut windows = Vec::new();
    let main = result
        .get("rateLimits")
        .filter(|value| !value.is_null())
        .unwrap_or(&result["rateLimitsByLimitId"]["codex"]);
    push_codex_bucket(&mut windows, main, None);
    if let Some(buckets) = result["rateLimitsByLimitId"].as_object() {
        for (key, bucket) in buckets {
            if key != "codex" && bucket != main && main["limitId"].as_str() != Some(key) {
                push_codex_bucket(
                    &mut windows,
                    bucket,
                    Some(bucket["limitName"].as_str().unwrap_or(key)),
                );
            }
        }
    }
    windows
}

fn push_codex_bucket(windows: &mut Vec<UsageWindow>, bucket: &Value, name: Option<&str>) {
    let start = windows.len();
    for (key, fallback) in [("primary", "主要额度"), ("secondary", "次要额度")] {
        let raw = &bucket[key];
        let span = match raw["windowDurationMins"].as_u64() {
            Some(299..=301) => "5 小时".into(),
            Some(10079..=10081) => "7 天".into(),
            Some(n) if n > 0 && n % 1440 == 0 => format!("{} 天", n / 1440),
            Some(n) if n > 0 && n % 60 == 0 => format!("{} 小时", n / 60),
            Some(n) if n > 0 => format!("{n} 分钟"),
            _ => fallback.into(),
        };
        let label = name.map_or(span.clone(), |name| format!("{name} · {span}"));
        windows.extend(window(label, raw["usedPercent"].as_f64(), &raw["resetsAt"]));
    }
    if windows.len() == start {
        let raw = &bucket["individualLimit"];
        windows.extend(window(
            "月度用量".into(),
            raw["remainingPercent"].as_f64().map(|v| 100.0 - v),
            &raw["resetsAt"],
        ));
    }
}

async fn read_claude() -> ReadResult {
    let config = env::var_os("CLAUDE_CONFIG_DIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| env::home_dir().map(|dir| dir.join(".claude")))
        .ok_or("找不到 Claude 登录目录")?;
    let credentials = tokio::fs::read(config.join(".credentials.json"))
        .await
        .map_err(|_| "未找到 Claude Code 本地账号登录")?;
    let credentials: Value =
        serde_json::from_slice(&credentials).map_err(|_| "无法读取 Claude 登录状态")?;
    let token = credentials["claudeAiOauth"]["accessToken"]
        .as_str()
        .filter(|v| !v.is_empty())
        .ok_or("Claude Code 未使用订阅账号登录")?;
    let client = os_core::network::http_client_builder()
        .map_err(|_| "代理配置不可用")?
        .redirect(reqwest::redirect::Policy::none())
        .timeout(DEADLINE)
        .build()
        .map_err(|_| "无法连接 Claude")?;
    let response = client
        .get("https://api.anthropic.com/api/oauth/usage")
        .bearer_auth(token)
        .header("anthropic-beta", "oauth-2025-04-20")
        .header("user-agent", "firstlight/0.1.0")
        .send()
        .await
        .map_err(|_| "无法连接 Claude，请检查网络或代理")?;
    match response.status().as_u16() {
        200 => (),
        401 | 403 => return Err("Claude 登录无效或账号不支持查询"),
        429 => return Err("Claude 查询过于频繁，稍后自动重试"),
        _ => return Err("Claude 暂未返回额度"),
    }
    let body = response
        .json::<Value>()
        .await
        .map_err(|_| "无法读取 Claude 额度响应")?;
    Ok(claude_windows(&body))
}

fn claude_windows(body: &Value) -> Vec<UsageWindow> {
    let mut windows = Vec::new();
    for (key, label) in [("five_hour", "5 小时"), ("seven_day", "7 天")] {
        let raw = &body[key];
        windows.extend(claude_window(label.into(), raw));
    }
    if let Some(fields) = body.as_object() {
        for (key, raw) in fields {
            if let Some(scope) = key
                .strip_prefix("seven_day_")
                .filter(|scope| !scope.is_empty())
            {
                windows.extend(claude_window(
                    format!("{} · 7 天", scope.replace('_', " ")),
                    raw,
                ));
            }
        }
    }
    windows
}

fn claude_window(label: String, raw: &Value) -> Option<UsageWindow> {
    window(
        label,
        raw["utilization"]
            .as_f64()
            .or_else(|| raw["used_percentage"].as_f64()),
        &raw["resets_at"],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn codex_preserves_weekly_and_model_windows_without_duplicating_default() {
        let main =
            json!({"primary": {"usedPercent": 42, "windowDurationMins": 10080, "resetsAt": 123}});
        let windows = codex_windows(&json!({"rateLimits": main, "rateLimitsByLimitId": {
            "codex": main, "spark": {"limitName": "Spark", "primary": {"usedPercent": 20, "windowDurationMins": 300}}
        }}));
        assert_eq!(windows.len(), 2);
        assert_eq!(windows[0].label, "7 天");
        assert_eq!(windows[0].resets_at, Some(json!(123)));
        assert_eq!(windows[1].label, "Spark · 5 小时");
    }

    #[test]
    fn claude_omits_missing_windows_and_includes_model_quotas() {
        let windows = claude_windows(&json!({"five_hour": null, "seven_day": {"utilization": 0},
            "seven_day_sonnet": {"used_percentage": 110, "resets_at": "2026-12-05T10:00:00Z"}}));
        assert_eq!(windows.len(), 2);
        assert_eq!(windows[0].used_percent, 0.0);
        assert_eq!(windows[1].used_percent, 100.0);
    }
}
