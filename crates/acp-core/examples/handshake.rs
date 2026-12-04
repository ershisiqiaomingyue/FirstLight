//! 本机握手自检：拉起一个 ACP 引擎，走 initialize → session/new，然后收工。
//!
//! ```text
//! cargo run --manifest-path crates/Cargo.toml -p acp-core --example handshake -- dsh .
//! cargo run ... --example handshake -- claude-acp . "只回复 ok"
//! ```
//!
//! 第三个参数给了才会真的发一条 prompt（会花额度）。不给就只握手，用来判断
//! 「这台机器上这条通道通不通」。

use std::path::PathBuf;

use acp_core::{AcpSessionEvent, EngineManager, EngineStore, PermissionPolicy};

#[tokio::main]
async fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let engine_id = args.next().unwrap_or_else(|| "dsh".to_string());
    let cwd = match args.next() {
        Some(path) => PathBuf::from(path),
        None => std::env::current_dir().map_err(|error| format!("拿不到当前目录：{error}"))?,
    };
    let prompt = args.next();
    // 可选第四个参数 `id=value`：在发 prompt 之前切一次选项（模型或思考强度），
    // 用来在终端证明「换模型真的发到了引擎」，而不是只在界面上变了个字。
    let switch = args.next().and_then(|pair| {
        let (id, value) = pair.split_once('=')?;
        Some((id.to_string(), value.to_string()))
    });

    // 用临时 store，别动用户真实的 engines.json。
    let store = std::env::temp_dir().join("firstlight-handshake-engines.json");
    let manager = EngineManager::new(EngineStore::new(store));

    let info = manager
        .connect(&engine_id)
        .await
        .map_err(|error| format!("连接失败：{error}"))?;
    println!(
        "已连接 {}（协议版本 {}）· load={} resume={}",
        info.agent_name.as_deref().unwrap_or(&engine_id),
        info.protocol_version,
        info.supports_load_session,
        info.supports_resume_session
    );

    let conversation = format!("handshake-{}", std::process::id());
    let view = manager
        .new_session(
            &engine_id,
            &conversation,
            cwd.clone(),
            PermissionPolicy::DenyAll,
        )
        .await
        .map_err(|error| format!("session/new 失败：{error}"))?;
    println!("会话 {} · 工作区 {} · 选项 {} 个", view.acp_session_id, cwd.display(), view.config_options.len());
    for option in &view.config_options {
        let id = option.get("id").and_then(|value| value.as_str()).unwrap_or("?");
        let current = option.get("currentValue").map(|value| value.to_string()).unwrap_or_default();
        let count = option
            .get("options")
            .and_then(|value| value.as_array())
            .map(|list| list.len())
            .unwrap_or(0);
        println!("  {id} = {current} · {count} 档");
        let mut choices = Vec::new();
        collect_choices(option.get("options"), &mut choices);
        if !choices.is_empty() {
            println!("    可选：{}", choices.join("、"));
        }
    }

    if let Some((id, value)) = switch {
        let options = manager
            .set_config_option(&engine_id, &conversation, &id, &value)
            .await
            .map_err(|error| format!("切换 {id} 失败：{error}"))?;
        let now = options
            .iter()
            .find(|option| option.get("id").and_then(|v| v.as_str()) == Some(id.as_str()))
            .and_then(|option| option.get("currentValue"))
            .map(|value| value.to_string())
            .unwrap_or_else(|| "（引擎没回带）".to_string());
        println!("已切 {id} → {value}，引擎回报当前值 {now}");
    }

    if let Some(text) = prompt {
        let mut events = manager
            .subscribe(&engine_id, &conversation)
            .await
            .map_err(|error| format!("订阅失败：{error}"))?;
        manager
            .prompt(&engine_id, &conversation, text.clone())
            .await
            .map_err(|error| format!("prompt 失败：{error}"))?;
        // 最多看两百个事件：够看清一轮对话有没有真的流出正文。
        for _ in 0..200 {
            match events.recv().await {
                Ok(AcpSessionEvent::Agent(value)) => {
                    println!("agent · {}", describe_update(&value));
                }
                Ok(AcpSessionEvent::PromptFinished(result)) => {
                    println!("回合结束 · {result:?}");
                    break;
                }
                Ok(other) => println!("事件 · {}", event_label(&other)),
                // 慢读者被广播跳过或通道关闭，都不影响「握手成功」这个结论。
                Err(_) => break,
            }
        }
    }

    manager.shutdown_all().await;
    Ok(())
}

/// 把一条事件压成一行：类别 + 文本（有的话）。
///
/// 事件是我们自己的 `AgentEvent` 形状，类别在 `type`、增量正文在 `text`；
/// 顺手兜住引擎原样的 `sessionUpdate` / `content.text`，免得换个来源就看不见
/// 「到底有没有收到字」。
fn describe_update(value: &serde_json::Value) -> String {
    let update = value.get("update").unwrap_or(value);
    let kind = update
        .get("type")
        .or_else(|| update.get("sessionUpdate"))
        .and_then(|v| v.as_str())
        .unwrap_or("?");
    let text = update
        .get("text")
        .or_else(|| update.get("content").and_then(|content| content.get("text")))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    if text.is_empty() {
        kind.to_string()
    } else {
        format!("{kind} {text:?}")
    }
}

/// 把选项里的档位摊平成一串「value（label）」。
///
/// 有些引擎会把档位分组（`{name, options:[…]}`），所以这里递归一层，而不是
/// 只读顶层 —— 只看顶层会把分组引擎的档位全漏掉。
fn collect_choices(node: Option<&serde_json::Value>, out: &mut Vec<String>) {
    let Some(list) = node.and_then(|value| value.as_array()) else {
        return;
    };
    for item in list {
        if item.get("options").map(|v| v.is_array()).unwrap_or(false) {
            collect_choices(item.get("options"), out);
            continue;
        }
        let Some(value) = item.get("value").and_then(|v| v.as_str()) else {
            continue;
        };
        let label = item
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or(value);
        out.push(if label == value {
            value.to_string()
        } else {
            format!("{value}（{label}）")
        });
    }
}

fn event_label(event: &AcpSessionEvent) -> String {    match event {
        AcpSessionEvent::Agent(_) => "agent".to_string(),
        AcpSessionEvent::ConfigOptions(options) => format!("configOptions({})", options.len()),
        AcpSessionEvent::CurrentMode { id } => format!("mode({id})"),
        AcpSessionEvent::Commands(list) => format!("commands({})", list.len()),
        AcpSessionEvent::PermissionDecided { title, allowed } => format!("permission({title}, {allowed})"),
        AcpSessionEvent::PermissionAsked { title, .. } => format!("permissionAsked({title})"),
        AcpSessionEvent::InquiryAsked { request_id, .. } => format!("inquiry({request_id})"),
        AcpSessionEvent::InquiryFinished { request_id } => format!("inquiryFinished({request_id})"),
        AcpSessionEvent::PromptFinished(result) => format!("finished({result:?})"),
        AcpSessionEvent::Usage(_) => "usage".to_string(),
        AcpSessionEvent::Closed { reason } => format!("closed({reason})"),
    }
}
