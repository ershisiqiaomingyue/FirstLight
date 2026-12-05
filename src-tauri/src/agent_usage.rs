use std::{env, path::PathBuf, process::Stdio, time::Duration};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    process::Command,
};

const DEADLINE: Duration = Duration::from_secs(12);
const NOT_SIGNED_IN: &str = "账号未登录";
const UNAVAILABLE: &str = "无法查询";
type ReadResult<T = Vec<UsageWindow>> = Result<T, &'static str>;

#[derive(Serialize)]
struct Balance {
    currency: String,
    amount: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageWindow {
    label: String,
    used_percent: f64,
    resets_at: Option<Value>,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
enum UsageMode {
    Account,
    Api,
    SignedOut,
    Unknown,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageEndpoint {
    url: String,
    balance_pointer: String,
    currency: String,
    token_env: String,
}

#[derive(Serialize)]
pub struct ProviderUsage {
    id: &'static str,
    mode: UsageMode,
    windows: Vec<UsageWindow>,
    balances: Vec<Balance>,
    error: Option<&'static str>,
}

async fn provider(
    id: &'static str,
    enabled: bool,
    endpoint: Option<&UsageEndpoint>,
) -> Option<ProviderUsage> {
    if !enabled {
        return None;
    }
    let mut usage = ProviderUsage {
        id,
        mode: UsageMode::Unknown,
        windows: vec![],
        balances: vec![],
        error: None,
    };
    let read = async {
        if id == "codex" {
            usage.windows = read_codex(&mut usage.mode).await?;
        } else if id == "claude" {
            usage.mode = claude_mode(&claude_auth_status().await?);
            if matches!(usage.mode, UsageMode::Account) {
                usage.windows = read_claude().await?;
            }
        } else {
            usage.mode = UsageMode::Api;
        }
        match usage.mode {
            UsageMode::Api => {
                if let Some(endpoint) = endpoint {
                    usage.balances = vec![read_custom(endpoint).await?];
                } else if id == "deepseek" {
                    usage.balances = read_deepseek().await?;
                }
            }
            UsageMode::SignedOut => return Err(NOT_SIGNED_IN),
            _ => {}
        }
        if usage.windows.is_empty() && usage.balances.is_empty() {
            return Err(UNAVAILABLE);
        }
        Ok(())
    };
    usage.error = tokio::time::timeout(DEADLINE, read)
        .await
        .unwrap_or(Err(UNAVAILABLE))
        .err();
    Some(usage)
}

#[tauri::command]
pub async fn load_agent_usage(
    providers: Vec<String>,
    endpoints: HashMap<String, UsageEndpoint>,
) -> Vec<ProviderUsage> {
    let enabled = |id: &str| providers.iter().any(|provider| provider == id);
    let (codex, claude, deepseek) = tokio::join!(
        provider("codex", enabled("codex"), endpoints.get("codex")),
        provider("claude", enabled("claude"), endpoints.get("claude")),
        provider("deepseek", enabled("deepseek"), endpoints.get("deepseek")),
    );
    [codex, claude, deepseek].into_iter().flatten().collect()
}

async fn read_codex(mode: &mut UsageMode) -> ReadResult {
    let executable = acp_core::resolve_program("codex")
        .or_else(|error| {
            let entry = agent_catalog::catalog()
                .iter()
                .find(|entry| entry.id == "codex");
            entry
                .and_then(|entry| agent_catalog::probe(entry).cli)
                .ok_or(error)
        })
        .map_err(|_| UNAVAILABLE)?;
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
    let mut child = command.spawn().map_err(|_| UNAVAILABLE)?;
    let mut send = child.stdin.take().ok_or(UNAVAILABLE)?;
    let mut receive = BufReader::new(child.stdout.take().ok_or(UNAVAILABLE)?).lines();
    send.write_all(b"{\"id\":1,\"method\":\"initialize\",\"params\":{\"clientInfo\":{\"name\":\"firstlight\",\"version\":\"0.1.0\"}}}\n")
        .await.map_err(|_| UNAVAILABLE)?;
    while let Some(line) = receive.next_line().await.map_err(|_| UNAVAILABLE)? {
        let Ok(response) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        match response["id"].as_i64() {
            Some(1) if response.get("error").is_none() => send
                .write_all(b"{\"method\":\"initialized\"}\n{\"id\":2,\"method\":\"account/read\",\"params\":{\"refreshToken\":false}}\n")
                .await.map_err(|_| UNAVAILABLE)?,
            Some(1) => return Err(UNAVAILABLE),
            Some(2) if response.get("result").is_some() => send
                .write_all(b"{\"id\":3,\"method\":\"account/rateLimits/read\",\"params\":{}}\n")
                .await.map_err(|_| UNAVAILABLE)?,
            Some(2) if response.get("result").is_some() => {
                *mode = codex_mode(&response["result"]);
                if !matches!(mode, UsageMode::Account) { return Ok(vec![]); }
            }
            Some(3) if response.get("result").is_some() => return Ok(codex_windows(&response["result"])),
            Some(1..=3) => return Err(UNAVAILABLE),
            _ => {}
        }
    }
    Err(UNAVAILABLE)
}

fn codex_mode(result: &Value) -> UsageMode {
    match result["account"]["type"].as_str() {
        Some("chatgpt" | "chatgptAuthTokens") => UsageMode::Account,
        Some("apiKey") => UsageMode::Api,
        None if result.get("account").is_some_and(Value::is_null)
            && result["requiresOpenaiAuth"].as_bool() == Some(true) =>
        {
            UsageMode::SignedOut
        }
        _ => UsageMode::Unknown,
    }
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

async fn claude_auth_status() -> ReadResult<Value> {
    let path = acp_core::resolve_program("claude").map_err(|_| UNAVAILABLE)?;
    let mut command = Command::new(path);
    command.args(["auth", "status"]).kill_on_drop(true);
    #[cfg(windows)]
    command.creation_flags(0x08000000);
    let output = command.output().await.map_err(|_| UNAVAILABLE)?;
    // `auth status` may exit nonzero when signed out; its JSON distinguishes that from a probe failure.
    serde_json::from_slice(&output.stdout).map_err(|_| UNAVAILABLE)
}

fn claude_mode(status: &Value) -> UsageMode {
    match (
        status["loggedIn"].as_bool(),
        status["authMethod"].as_str(),
        status["apiProvider"].as_str(),
    ) {
        (Some(false), _, _) => UsageMode::SignedOut,
        (Some(true), Some("claude.ai" | "console" | "oauth_token"), Some("firstParty")) => {
            if status["authMethod"] == "console" {
                UsageMode::Api
            } else if status["authMethod"] == "claude.ai"
                || status["subscriptionType"]
                    .as_str()
                    .is_some_and(|plan| !plan.is_empty())
            {
                UsageMode::Account
            } else {
                UsageMode::Unknown
            }
        }
        (Some(true), Some("apiKey" | "api_key" | "apiKeyHelper" | "api_key_helper"), _)
        | (Some(true), _, Some("bedrock" | "vertex" | "foundry")) => UsageMode::Api,
        _ => UsageMode::Unknown,
    }
}

fn usage_client() -> ReadResult<reqwest::Client> {
    os_core::network::http_client_builder()
        .map_err(|_| UNAVAILABLE)?
        .redirect(reqwest::redirect::Policy::none())
        .timeout(DEADLINE)
        .build()
        .map_err(|_| UNAVAILABLE)
}

async fn read_claude() -> ReadResult {
    let config = env::var_os("CLAUDE_CONFIG_DIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| env::home_dir().map(|dir| dir.join(".claude")))
        .ok_or(UNAVAILABLE)?;
    let credentials = tokio::fs::read(config.join(".credentials.json"))
        .await
        .map_err(|_| UNAVAILABLE)?;
    let credentials: Value = serde_json::from_slice(&credentials).map_err(|_| UNAVAILABLE)?;
    let token = credentials["claudeAiOauth"]["accessToken"]
        .as_str()
        .filter(|value| !value.is_empty())
        .ok_or(UNAVAILABLE)?;
    let client = usage_client()?;
    let response = client
        .get("https://api.anthropic.com/api/oauth/usage")
        .bearer_auth(token)
        .header("anthropic-beta", "oauth-2025-04-20")
        .header("user-agent", "firstlight/0.1.0")
        .send()
        .await
        .map_err(|_| UNAVAILABLE)?;
    if response.status() != reqwest::StatusCode::OK {
        return Err(UNAVAILABLE);
    }
    let body = response.json::<Value>().await.map_err(|_| UNAVAILABLE)?;
    Ok(claude_windows(&body))
}

fn endpoint_url(input: &str) -> ReadResult<reqwest::Url> {
    let url = reqwest::Url::parse(input).map_err(|_| UNAVAILABLE)?;
    let local = matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"));
    if url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.fragment().is_some()
        || (url.scheme() != "https" && !(url.scheme() == "http" && local))
    {
        return Err(UNAVAILABLE);
    }
    Ok(url)
}

fn custom_balance(body: &Value, endpoint: &UsageEndpoint) -> ReadResult<Balance> {
    let raw = body.pointer(&endpoint.balance_pointer).ok_or(UNAVAILABLE)?;
    let amount = if let Some(text) = raw.as_str() {
        text.trim().to_owned()
    } else if raw.is_number() {
        raw.to_string()
    } else {
        return Err(UNAVAILABLE);
    };
    if amount.len() > 24 || !amount.parse::<f64>().is_ok_and(f64::is_finite) {
        return Err(UNAVAILABLE);
    }
    let currency = endpoint.currency.trim().to_ascii_uppercase();
    if currency.len() != 3 || !currency.bytes().all(|byte| byte.is_ascii_uppercase()) {
        return Err(UNAVAILABLE);
    }
    Ok(Balance { currency, amount })
}

async fn read_custom(endpoint: &UsageEndpoint) -> ReadResult<Balance> {
    let url = endpoint_url(&endpoint.url)?;
    let client = if matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]")) {
        reqwest::Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(DEADLINE)
            .build()
            .map_err(|_| UNAVAILABLE)?
    } else {
        usage_client()?
    };
    let mut request = client.get(url);
    let name = endpoint.token_env.trim();
    if !name.is_empty() {
        if !name.starts_with("FIRSTLIGHT_USAGE_")
            || name.len() > 100
            || !name
                .bytes()
                .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit() || byte == b'_')
        {
            return Err(UNAVAILABLE);
        }
        let token = env::var(name)
            .ok()
            .filter(|value| !value.trim().is_empty())
            .ok_or(UNAVAILABLE)?;
        request = request.bearer_auth(token.trim());
    }
    let mut response = request.send().await.map_err(|_| UNAVAILABLE)?;
    if !response.status().is_success() {
        return Err(UNAVAILABLE);
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| UNAVAILABLE)? {
        if bytes.len() + chunk.len() > 65_536 {
            return Err(UNAVAILABLE);
        }
        bytes.extend_from_slice(&chunk);
    }
    let body = serde_json::from_slice(&bytes).map_err(|_| UNAVAILABLE)?;
    custom_balance(&body, endpoint)
}

async fn read_deepseek() -> ReadResult<Vec<Balance>> {
    let key = env::var("DEEPSEEK_API_KEY")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .ok_or(NOT_SIGNED_IN)?;
    // Do not reuse this credential against custom/third-party API hosts.
    let response = usage_client()?
        .get("https://api.deepseek.com/user/balance")
        .bearer_auth(key.trim())
        .send()
        .await
        .map_err(|_| UNAVAILABLE)?;
    if response.status() != reqwest::StatusCode::OK {
        return Err(UNAVAILABLE);
    }
    let body = response.json::<Value>().await.map_err(|_| UNAVAILABLE)?;
    Ok(deepseek_balances(&body))
}

fn deepseek_balances(body: &Value) -> Vec<Balance> {
    let mut balances = Vec::new();
    if let Some(rows) = body["balance_infos"].as_array() {
        for row in rows.iter().take(8) {
            let (Some(currency), Some(amount)) =
                (row["currency"].as_str(), row["total_balance"].as_str())
            else {
                continue;
            };
            if !matches!(currency, "CNY" | "USD")
                || balances
                    .iter()
                    .any(|item: &Balance| item.currency == currency)
                || amount.len() > 24
                || !amount.parse::<f64>().is_ok_and(f64::is_finite)
            {
                continue;
            }
            balances.push(Balance {
                currency: currency.into(),
                amount: amount.into(),
            });
        }
    }
    balances.sort_by(|a, b| a.currency.cmp(&b.currency));
    balances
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
    fn authentication_modes_do_not_confuse_api_and_signed_out() {
        assert!(matches!(
            codex_mode(&json!({"account": null, "requiresOpenaiAuth": true})),
            UsageMode::SignedOut
        ));
        assert!(matches!(
            codex_mode(&json!({"account": {"type":"apiKey"}})),
            UsageMode::Api
        ));
        assert!(matches!(
            codex_mode(&json!({"account": {"type":"chatgpt"}})),
            UsageMode::Account
        ));
        assert!(matches!(
            claude_mode(&json!({"loggedIn":false})),
            UsageMode::SignedOut
        ));
        assert!(matches!(
            claude_mode(&json!({"loggedIn":true,"authMethod":"api_key"})),
            UsageMode::Api
        ));
        assert!(matches!(
            claude_mode(
                &json!({"loggedIn":true,"authMethod":"claude.ai","apiProvider":"firstParty"})
            ),
            UsageMode::Account
        ));
        assert!(matches!(claude_mode(&json!({})), UsageMode::Unknown));
    }

    #[test]
    fn codex_accepts_chatgpt_auth_tokens_from_the_logged_in_account() {
        let mode = codex_mode(&json!({
            "account": {
                "type": "chatgptAuthTokens",
                "email": "codex@example.com"
            }
        }));
        assert!(matches!(mode, UsageMode::Account));
    }

    #[test]
    fn custom_endpoint_rejects_plaintext_remote_and_embedded_credentials() {
        assert!(endpoint_url("https://example.com/balance").is_ok());
        assert!(endpoint_url("http://127.0.0.1:3000/balance").is_ok());
        assert!(endpoint_url("http://example.com/balance").is_err());
        assert!(endpoint_url("https://user:pass@example.com/balance").is_err());
        assert!(endpoint_url("file:///balance").is_err());
    }

    #[test]
    fn custom_balance_fetches_json_over_local_http() {
        use std::{
            io::{Read, Write},
            net::TcpListener,
        };
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/balance", listener.local_addr().unwrap());
        let server = std::thread::spawn(move || {
            let (mut socket, _) = listener.accept().unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(3)))
                .unwrap();
            let mut request = [0; 4096];
            let length = socket.read(&mut request).unwrap();
            let request = String::from_utf8_lossy(&request[..length]);
            assert!(request.starts_with("GET /balance HTTP/1.1"));
            assert!(!request.to_ascii_lowercase().contains("authorization:"));
            let body = r#"{"data":{"available":12.50}}"#;
            write!(
                socket,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            )
            .unwrap();
        });
        let endpoint = UsageEndpoint {
            url,
            balance_pointer: "/data/available".into(),
            currency: "USD".into(),
            token_env: String::new(),
        };
        let balance = tauri::async_runtime::block_on(read_custom(&endpoint)).unwrap();
        assert_eq!(balance.amount, "12.5");
        server.join().unwrap();
    }

    #[test]
    fn custom_balance_uses_explicit_path_and_preserves_zero() {
        let endpoint = UsageEndpoint {
            url: String::new(),
            balance_pointer: "/data/balance".into(),
            currency: "usd".into(),
            token_env: String::new(),
        };
        let balance = custom_balance(&json!({"data":{"balance":"0.00"}}), &endpoint).unwrap();
        assert_eq!(balance.amount, "0.00");
        assert_eq!(balance.currency, "USD");
        assert!(custom_balance(&json!({"balance":42}), &endpoint).is_err());
    }

    #[test]
    fn deepseek_preserves_zero_and_does_not_invent_a_missing_balance() {
        let rows = deepseek_balances(&json!({"is_available": false, "balance_infos": [
            {"currency": "USD", "total_balance": "0.00"}, {"currency": "CNY", "total_balance": "NaN"}
        ]}));
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].amount, "0.00");
        assert!(deepseek_balances(&json!({})).is_empty());
    }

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
