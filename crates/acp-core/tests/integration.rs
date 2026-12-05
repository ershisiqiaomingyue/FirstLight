//! 端到端集成测试:真实 spawn mock-acp-agent 子进程,走完整 ACP 链路。
//!
//! 覆盖 `docs/acp-engine-groups.md` §8 的 V0/V1 验收面:
//! 起会话 / 流式 / 取消 / configOptions 选模型 / 进程关闭结算。

use std::time::Duration;

use acp_core::{
    AcpSessionEvent, EngineManager, EngineStore, PermissionPolicy, StopReasonKind,
};
use tokio::time::timeout;

fn mock_agent_profile() -> acp_core::EngineProfile {
    let exe = env!("CARGO_BIN_EXE_mock-acp-agent");
    let mut profile = acp_core::EngineProfile::new("mock", "Mock Agent", exe);
    profile.env.insert("RUST_LOG".into(), "error".into());
    profile
}

/// 只申报 `session/resume`、不申报 `loadSession` 的变体 —— DSH 就是这个形状。
fn resume_only_profile() -> acp_core::EngineProfile {
    let mut profile = mock_agent_profile();
    profile.env.insert("MOCK_ACP_LOAD".into(), "0".into());
    profile
}

/// 指定斜杠指令申报形态的 mock 引擎(档位见 `mock-acp-agent` 的 `MOCK_ACP_COMMANDS`)。
fn commands_profile(mode: &str) -> acp_core::EngineProfile {
    let mut profile = mock_agent_profile();
    profile.env.insert("MOCK_ACP_COMMANDS".into(), mode.into());
    profile
}

fn command_names(commands: &[serde_json::Value]) -> Vec<String> {
    commands
        .iter()
        .map(|command| command["name"].as_str().unwrap_or("?").to_string())
        .collect()
}

fn temp_store(tag: &str) -> EngineStore {
    let dir = std::env::temp_dir().join(format!("acp-core-it-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    EngineStore::new(dir.join("engines.json"))
}

fn drain(event: &AcpSessionEvent) -> String {
    match event {
        AcpSessionEvent::Agent(value) => {
            format!("{}|{}", value["type"].as_str().unwrap_or("?"), value)
        }
        AcpSessionEvent::ConfigOptions(_) => "config_options".into(),
        AcpSessionEvent::CurrentMode { id } => format!("mode:{id}"),
        AcpSessionEvent::PermissionDecided { title, allowed } => {
            format!("permission:{title}:{allowed}")
        }
        AcpSessionEvent::PermissionAsked {
            request_id,
            title,
            options,
            ..
        } => format!("permission_ask:{title}:{request_id}:{}", options.len()),
        AcpSessionEvent::InquiryAsked { request_id, fields, .. } => {
            format!("inquiry:{request_id}:{}", fields.len())
        }
        AcpSessionEvent::InquiryFinished { request_id } => format!("inquiry_finished:{request_id}"),
        AcpSessionEvent::PromptFinished(outcome) => match outcome {
            Ok(reason) => format!("prompt_finished:{reason:?}"),
            Err(error) => format!("prompt_finished:error:{error}"),
        },
        AcpSessionEvent::Commands(commands) => format!("commands:{}", commands.len()),
        AcpSessionEvent::Usage(_) => "usage".into(),
        AcpSessionEvent::Closed { reason } => format!("closed:{reason}"),
    }
}

#[tokio::test]
async fn full_prompt_turn_streams_and_finishes() {
    let manager = EngineManager::new(temp_store("prompt"));
    manager.upsert_profile(mock_agent_profile()).await.unwrap();

    let info = manager.connect("mock").await.unwrap();
    assert_eq!(info.agent_name.as_deref(), Some("mock-acp-agent"));
    assert!(info.supports_load_session, "mock advertises loadSession");
    assert!(
        info.auth_methods
            .iter()
            .any(|m| m["id"].as_str() == Some("mock-login")),
        "auth methods must surface from initialize"
    );

    let cwd = std::env::temp_dir().join(format!("acp-core-it-cwd-{}", std::process::id()));
    std::fs::create_dir_all(&cwd).unwrap();
    let session = manager
        .new_session("mock", "conv-1", cwd.clone(), PermissionPolicy::ApproveFirst)
        .await
        .unwrap();
    assert!(session.acp_session_id.starts_with("sess-"));
    assert!(
        !session.config_options.is_empty(),
        "session/new must carry configOptions for the model selector"
    );

    let mut events = manager.subscribe("mock", "conv-1").await.unwrap();
    manager
        .prompt("mock", "conv-1", "介绍一下你自己".into())
        .await
        .unwrap();

    let mut saw_thought = false;
    let mut saw_text = false;
    let mut saw_tool_started = false;
    let mut saw_tool_finished = false;
    let mut finished = None;
    for _ in 0..200 {
        let event = timeout(Duration::from_secs(10), events.recv())
            .await
            .expect("event stream timed out")
            .expect("event channel closed");
        match &event {
            AcpSessionEvent::Agent(value) => match value["type"].as_str() {
                Some("reasoning_delta") => saw_thought = true,
                Some("text_delta") => saw_text = true,
                Some("tool_call_started") => saw_tool_started = true,
                Some("tool_call_finished") => saw_tool_finished = true,
                _ => {}
            },
            AcpSessionEvent::PromptFinished(outcome) => {
                finished = Some(outcome.clone());
                break;
            }
            _ => {}
        }
    }
    assert!(saw_thought, "missing reasoning delta; got: {}", drain(&AcpSessionEvent::Agent(serde_json::json!({}))));
    assert!(saw_text, "missing text delta");
    assert!(saw_tool_started, "missing tool_call_started");
    assert!(saw_tool_finished, "missing tool_call_finished");
    assert_eq!(finished, Some(Ok(StopReasonKind::EndTurn)));

    // configOptions 选模型。
    manager
        .set_config_option("mock", "conv-1", "model", "mock-small")
        .await
        .unwrap();
    let mut saw_config_update = false;
    for _ in 0..50 {
        let event = timeout(Duration::from_secs(5), events.recv())
            .await
            .unwrap()
            .unwrap();
        if matches!(event, AcpSessionEvent::ConfigOptions(_)) {
            saw_config_update = true;
            break;
        }
    }
    assert!(saw_config_update, "set_config_option must refresh configOptions");

    // 会话级取消。
    let mut events2 = manager.subscribe("mock", "conv-1").await.unwrap();
    manager
        .prompt("mock", "conv-1", "[[cancel]] 请取消".into())
        .await
        .unwrap();
    let mut cancelled = false;
    for _ in 0..50 {
        let event = timeout(Duration::from_secs(5), events2.recv())
            .await
            .unwrap()
            .unwrap();
        if let AcpSessionEvent::PromptFinished(Ok(StopReasonKind::Cancelled)) = event {
            cancelled = true;
            break;
        }
    }
    assert!(cancelled, "cancellation must settle as Cancelled");

    // 并发 prompt 快速失败(SessionBusy)。
    {
        manager
            .prompt("mock", "conv-1", "第一回合".into())
            .await
            .unwrap();
        let busy = manager
            .prompt("mock", "conv-1", "并发第二回合".into())
            .await;
        assert!(matches!(busy, Err(acp_core::AcpError::SessionBusy { .. })));
        // 等第一回合结束,守卫应被清理。
        for _ in 0..50 {
            let event = timeout(Duration::from_secs(5), events.recv())
                .await
                .unwrap()
                .unwrap();
            if matches!(event, AcpSessionEvent::PromptFinished(_)) {
                break;
            }
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
        assert!(
            manager.prompt("mock", "conv-1", "再次发送".into()).await.is_ok(),
            "prompt guard must clear after turn settles"
        );
    }

    // memoized 关闭:会话收到 Closed,连接任务结束。
    manager.shutdown_engine("mock").await;
    let closed = timeout(Duration::from_secs(10), async {
        loop {
            match events.recv().await {
                Ok(event) => {
                    if matches!(event, AcpSessionEvent::Closed { .. }) {
                        return true;
                    }
                }
                Err(tokio::sync::broadcast::error::RecvError::Closed) => return false,
                Err(_) => continue,
            }
        }
    })
    .await
    .unwrap_or(false);
    assert!(closed, "sessions must be settled as Closed on engine shutdown");

    let _ = std::fs::remove_dir_all(&cwd);
}

#[tokio::test]
async fn fs_requests_resolve_inside_session_root() {
    let manager = EngineManager::new(temp_store("fs"));
    manager.upsert_profile(mock_agent_profile()).await.unwrap();
    manager.connect("mock").await.unwrap();

    let root = std::env::temp_dir().join(format!("acp-core-it-fs-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    manager
        .new_session("mock", "conv-fs", root.clone(), PermissionPolicy::ApproveFirst)
        .await
        .unwrap();

    // mock agent 的 fs 处理是它自己的实现;这里验证我们 spawn 出的会话能正常
    // 完成 prompt(mock 会读它自己写的路径)。真正的越界拒绝在单元层测。
    manager
        .prompt("mock", "conv-fs", "普通回合".into())
        .await
        .unwrap();
    let mut events = manager.subscribe("mock", "conv-fs").await.unwrap();
    for _ in 0..100 {
        let event = timeout(Duration::from_secs(5), events.recv()).await.unwrap().unwrap();
        if matches!(event, AcpSessionEvent::PromptFinished(_)) {
            break;
        }
    }
    let _ = std::fs::remove_dir_all(&root);
}

#[tokio::test]
async fn permission_asks_wait_for_the_user() {
    /// 抓到下一条「问人」事件(中间夹着的其它事件一律跳过)。
    async fn next_ask(
        events: &mut tokio::sync::broadcast::Receiver<AcpSessionEvent>,
    ) -> (String, Vec<serde_json::Value>) {
        loop {
            let event = events.recv().await.expect("event channel closed");
            if let AcpSessionEvent::PermissionAsked {
                request_id, options, ..
            } = event
            {
                return (request_id, options);
            }
        }
    }

    let manager = EngineManager::new(temp_store("perm"));
    manager.upsert_profile(mock_agent_profile()).await.unwrap();
    manager.connect("mock").await.unwrap();

    let cwd = std::env::temp_dir().join(format!("acp-core-it-perm-{}", std::process::id()));
    std::fs::create_dir_all(&cwd).unwrap();
    manager
        .new_session("mock", "conv-perm", cwd.clone(), PermissionPolicy::Ask)
        .await
        .unwrap();
    let mut events = manager.subscribe("mock", "conv-perm").await.unwrap();

    // 等第一条「问人」事件 —— 顺带验证引擎给的选项原样透传。
    manager
        .prompt("mock", "conv-perm", "[[ask]] 删一下 build".into())
        .await
        .unwrap();
    let (request_id, options) = timeout(Duration::from_secs(10), next_ask(&mut events))
        .await
        .expect("interactive policy must surface the ask");
    assert_eq!(options.len(), 3, "engine options are passed through as-is");
    assert_eq!(options[0]["optionId"], "allow-once");
    assert_eq!(options[0]["kind"], "allow_once");
    assert_eq!(options[2]["kind"], "reject_once");

    // 答之前界面不该往前走:没有回合收尾、也没有后续消息。
    assert!(
        timeout(Duration::from_millis(300), events.recv()).await.is_err(),
        "nothing may advance until the user answers"
    );

    // 作答 → 引擎收到选中的选项,带着结果跑完这一回合。
    assert!(
        manager
            .respond_permission("mock", &request_id, "allow-once")
            .await
            .unwrap()
    );
    let mut approved = false;
    let mut finished = None;
    for _ in 0..100 {
        if approved && finished.is_some() {
            break;
        }
        match timeout(Duration::from_secs(10), events.recv())
            .await
            .unwrap()
            .unwrap()
        {
            AcpSessionEvent::Agent(value) => {
                let text = value.to_string();
                if text.contains("授权结果") {
                    approved = text.contains("selected:allow-once");
                }
            }
            AcpSessionEvent::PromptFinished(outcome) => finished = Some(outcome),
            _ => {}
        }
    }
    assert!(approved, "the chosen option must reach the agent");
    assert_eq!(finished, Some(Ok(StopReasonKind::EndTurn)));

    // 拒绝(空 optionId)→ 引擎收到 Cancelled,回合照样正常收尾。
    manager
        .prompt("mock", "conv-perm", "[[ask]] 再删一次".into())
        .await
        .unwrap();
    let (request_id, _) = timeout(Duration::from_secs(10), next_ask(&mut events))
        .await
        .unwrap();
    assert!(
        manager
            .respond_permission("mock", &request_id, "")
            .await
            .unwrap()
    );
    let mut denied = false;
    let mut finished = false;
    for _ in 0..100 {
        if denied && finished {
            break;
        }
        match timeout(Duration::from_secs(10), events.recv())
            .await
            .unwrap()
            .unwrap()
        {
            AcpSessionEvent::Agent(value) => {
                let text = value.to_string();
                if text.contains("授权结果") {
                    denied = text.contains("cancelled");
                }
            }
            AcpSessionEvent::PromptFinished(_) => finished = true,
            _ => {}
        }
    }
    assert!(denied, "an empty answer must be reported as cancelled");
    assert!(finished, "the mock prompt must finish");

    // 已经结束的请求再答一次:返回 false,界面据此提示而不是报错。
    assert!(
        !manager
            .respond_permission("mock", &request_id, "allow-once")
            .await
            .unwrap()
    );

    manager.prompt("mock", "conv-perm", "[[ask]] 等待时停止".into()).await.unwrap();
    let (request_id, _) = timeout(Duration::from_secs(5), next_ask(&mut events)).await.unwrap();
    manager.cancel("mock", "conv-perm").await.unwrap();
    assert!(manager.respond_permission("mock", &request_id, "").await.unwrap());
    let allowed = timeout(Duration::from_secs(5), async {
        loop {
            if let AcpSessionEvent::PermissionDecided { allowed, .. } = events.recv().await.unwrap() {
                break allowed;
            }
        }
    }).await.unwrap();
    assert!(!allowed, "stopping while permission is pending must not authorize the tool");

    let _ = std::fs::remove_dir_all(&cwd);
}

#[tokio::test]
async fn engine_commands_are_cached_for_late_subscribers() {
    let manager = EngineManager::new(temp_store("commands"));
    manager.upsert_profile(mock_agent_profile()).await.unwrap();
    manager.connect("mock").await.unwrap();

    let cwd = std::env::temp_dir().join(format!("acp-core-it-cmd-{}", std::process::id()));
    std::fs::create_dir_all(&cwd).unwrap();
    manager
        .new_session("mock", "conv-cmd", cwd.clone(), PermissionPolicy::ApproveFirst)
        .await
        .unwrap();

    // 引擎在 `session/new` 响应之后才推 available_commands_update,那一刻还没有
    // 任何订阅者。缓存没接住的话,右下的 `/` 菜单会一直是空的(只能等下一次
    // 回合,而回合里引擎一般不会重推)。
    let commands = manager
        .wait_for_commands("mock", "conv-cmd", Duration::from_secs(5))
        .await
        .expect("引擎在响应之后推了清单,必须等到");
    assert_eq!(command_names(&commands), vec!["compact"]);
    assert_eq!(commands[0]["needsInput"], false);
    assert_eq!(commands[0]["inputHint"], serde_json::Value::Null);
    // 已经缓存过之后再问,必须立刻拿到(不再等超时)。
    let again = manager
        .wait_for_commands("mock", "conv-cmd", Duration::from_millis(1))
        .await
        .expect("已缓存");
    assert_eq!(again.len(), 1);

    let _ = std::fs::remove_dir_all(&cwd);
}

/// 引擎压根不申报指令时必须是 `None` 而不是空清单:界面要能说「这个智能体没有
/// `/` 指令」,而不是转圈等一个永远不来的推送。
#[tokio::test]
async fn undeclared_commands_are_none_not_an_empty_list() {
    let manager = EngineManager::new(temp_store("commands-none"));
    manager
        .upsert_profile(commands_profile("none"))
        .await
        .unwrap();
    manager.connect("mock").await.unwrap();

    let cwd = std::env::temp_dir().join(format!("acp-core-it-cmd-none-{}", std::process::id()));
    std::fs::create_dir_all(&cwd).unwrap();
    manager
        .new_session("mock", "conv-none", cwd.clone(), PermissionPolicy::ApproveFirst)
        .await
        .unwrap();

    assert_eq!(
        manager
            .wait_for_commands("mock", "conv-none", Duration::from_millis(300))
            .await,
        None,
        "一直没推就是未声明"
    );
    assert!(manager.declared_commands("mock", "conv-none").await.is_none());

    let _ = std::fs::remove_dir_all(&cwd);
}

/// 明说「有指令能力但当前没有」的引擎推空清单,界面上是「空清单」而非「未声明」。
#[tokio::test]
async fn empty_command_list_is_declared_not_missing() {
    let manager = EngineManager::new(temp_store("commands-empty"));
    manager
        .upsert_profile(commands_profile("empty"))
        .await
        .unwrap();
    manager.connect("mock").await.unwrap();

    let cwd = std::env::temp_dir().join(format!("acp-core-it-cmd-empty-{}", std::process::id()));
    std::fs::create_dir_all(&cwd).unwrap();
    manager
        .new_session("mock", "conv-empty", cwd.clone(), PermissionPolicy::ApproveFirst)
        .await
        .unwrap();

    let commands = manager
        .wait_for_commands("mock", "conv-empty", Duration::from_secs(5))
        .await;
    assert_eq!(commands, Some(Vec::new()), "推了空清单要拿到 Some([])");

    let _ = std::fs::remove_dir_all(&cwd);
}

/// 引擎抢在 `session/new` 响应之前推清单(协议允许)时,通知到达那一刻本地还没有
/// 会话项。以前这种更新被直接丢掉,菜单只能永远显示「未声明」;现在要先暂存,
/// 等会话登记完立刻补投。
#[tokio::test]
async fn commands_pushed_before_the_new_session_response_are_not_dropped() {
    let manager = EngineManager::new(temp_store("commands-early"));
    manager
        .upsert_profile(commands_profile("early"))
        .await
        .unwrap();
    manager.connect("mock").await.unwrap();

    let cwd = std::env::temp_dir().join(format!("acp-core-it-cmd-early-{}", std::process::id()));
    std::fs::create_dir_all(&cwd).unwrap();
    manager
        .new_session("mock", "conv-early", cwd.clone(), PermissionPolicy::ApproveFirst)
        .await
        .unwrap();

    // 通知比登记早 150ms 到,补投在登记完成的同一刻发生,所以这里几乎不用等。
    let commands = manager
        .wait_for_commands("mock", "conv-early", Duration::from_secs(5))
        .await
        .expect("响应之前推的清单也必须补投进缓存");
    assert_eq!(command_names(&commands), vec!["compact"]);

    let _ = std::fs::remove_dir_all(&cwd);
}

/// 回合里再推一份清单时是整份替换,不是往旧清单后面追加;参数提示也要带过来。
#[tokio::test]
async fn command_list_is_replaced_wholesale_then_cleared() {
    let manager = EngineManager::new(temp_store("commands-replace"));
    manager
        .upsert_profile(commands_profile("replace"))
        .await
        .unwrap();
    manager.connect("mock").await.unwrap();

    let cwd = std::env::temp_dir().join(format!("acp-core-it-cmd-rep-{}", std::process::id()));
    std::fs::create_dir_all(&cwd).unwrap();
    manager
        .new_session("mock", "conv-rep", cwd.clone(), PermissionPolicy::ApproveFirst)
        .await
        .unwrap();
    let first = manager
        .wait_for_commands("mock", "conv-rep", Duration::from_secs(5))
        .await
        .expect("首份清单");
    assert_eq!(command_names(&first), vec!["compact"]);

    // 订阅之后跑一轮:回合结束时引擎换一份清单过来。
    let mut events = manager.subscribe("mock", "conv-rep").await.unwrap();
    manager
        .prompt("mock", "conv-rep", "随便说一句".into())
        .await
        .unwrap();
    let mut replaced = None;
    while replaced.is_none() {
        let event = timeout(Duration::from_secs(5), events.recv())
            .await
            .expect("等得到回合内推送")
            .expect("通道还开着");
        if let AcpSessionEvent::Commands(commands) = event {
            replaced = Some(commands);
        }
    }
    let replaced = replaced.unwrap();
    assert_eq!(
        command_names(&replaced),
        vec!["review", "init"],
        "整份替换,不能和上一份合并"
    );
    assert_eq!(replaced[0]["needsInput"], true);
    assert_eq!(replaced[0]["inputHint"], "要审阅的分支");
    assert_eq!(replaced[1]["needsInput"], false);
    // 缓存也要跟着换:重开对话时读到的是新的一份。
    assert_eq!(
        command_names(&manager.session_commands("mock", "conv-rep").await),
        vec!["review", "init"]
    );

    let _ = std::fs::remove_dir_all(&cwd);
}

/// 引擎推空数组就是清空:列表不能留着上一份不放。
#[tokio::test]
async fn empty_push_clears_the_command_list() {
    let manager = EngineManager::new(temp_store("commands-clear"));
    manager
        .upsert_profile(commands_profile("clear"))
        .await
        .unwrap();
    manager.connect("mock").await.unwrap();

    let cwd = std::env::temp_dir().join(format!("acp-core-it-cmd-clr-{}", std::process::id()));
    std::fs::create_dir_all(&cwd).unwrap();
    manager
        .new_session("mock", "conv-clr", cwd.clone(), PermissionPolicy::ApproveFirst)
        .await
        .unwrap();
    let first = manager
        .wait_for_commands("mock", "conv-clr", Duration::from_secs(5))
        .await
        .expect("首份清单");
    assert_eq!(command_names(&first), vec!["compact"]);

    let mut events = manager.subscribe("mock", "conv-clr").await.unwrap();
    manager
        .prompt("mock", "conv-clr", "随便说一句".into())
        .await
        .unwrap();
    let mut cleared = false;
    while !cleared {
        let event = timeout(Duration::from_secs(5), events.recv())
            .await
            .expect("等得到回合内推送")
            .expect("通道还开着");
        if let AcpSessionEvent::Commands(commands) = event {
            cleared = commands.is_empty();
        }
    }
    assert_eq!(
        manager.declared_commands("mock", "conv-clr").await,
        Some(Vec::new()),
        "清空后是「声明了空清单」,不是「未声明」"
    );

    let _ = std::fs::remove_dir_all(&cwd);
}


/// 只申报 `session/resume` 的引擎(DSH 就是这形状)必须走 resume 而不是 load:
/// 引擎没报 `loadSession` 时发 `session/load` 只会拿到 `-32601 Method not found`,
/// 恢复直接失败,用户重启后看到的是「会话没了」。
///
/// 顺带覆盖两条容易写错的分支:
/// 1. 会话在本进程里还活着时不能再发恢复请求 —— DSH 会回
///    `-32602 Invalid params: session is already active`;
/// 2. resume 的响应里也带 configOptions,不回带的话模型/思考强度会掉回默认档。
#[tokio::test]
async fn resume_only_engine_restores_through_session_resume() {
    let manager = EngineManager::new(temp_store("resume"));
    manager.upsert_profile(resume_only_profile()).await.unwrap();
    let info = manager.connect("mock").await.unwrap();
    assert!(
        !info.supports_load_session,
        "MOCK_ACP_LOAD=0 不该申报 loadSession"
    );
    assert!(info.supports_resume_session, "只报 resume 也算能恢复");
    assert!(info.supports_session_restore());

    let cwd = std::env::temp_dir().join(format!("acp-core-it-resume-{}", std::process::id()));
    std::fs::create_dir_all(&cwd).unwrap();
    let session = manager
        .new_session(
            "mock",
            "conv-a",
            cwd.clone(),
            PermissionPolicy::ApproveFirst,
        )
        .await
        .unwrap();

    // 还活着:直接复用缓存,别再问引擎。
    let live = manager
        .resume_session(
            "mock",
            "conv-a",
            &session.acp_session_id,
            cwd.clone(),
            PermissionPolicy::ApproveFirst,
        )
        .await
        .unwrap();
    assert_eq!(live.acp_session_id, session.acp_session_id);
    assert!(
        !live.config_options.is_empty(),
        "resume 路径也要带回 configOptions"
    );

    // 换个会话键恢复同一个 ACP 会话:这次真的发 `session/resume`。
    let restored = manager
        .resume_session(
            "mock",
            "conv-b",
            &session.acp_session_id,
            cwd.clone(),
            PermissionPolicy::ApproveFirst,
        )
        .await
        .unwrap();
    assert_eq!(restored.acp_session_id, session.acp_session_id);
    assert!(
        !restored.config_options.is_empty(),
        "session/resume 的响应带 configOptions,不能丢"
    );

    let _ = std::fs::remove_dir_all(&cwd);
}

/// 引擎起来了、进程在,但永不回 `initialize`:超时报出来之后子进程必须已经没了。
///
/// 只发取消信号(`shutdown.cancel()`)的那版行为是:连接任务卡在 `connect_with`
/// 里,取消信号传不进去,引擎一直挂着占 stdio;用户每点一次重试就在任务管理器里
/// 多一个 `node`/`claude` 进程。
#[tokio::test]
async fn startup_timeout_reaps_the_engine_process() {
    let pid_file = std::env::temp_dir().join(format!("acp-core-it-hang-{}.pid", std::process::id()));
    let _ = std::fs::remove_file(&pid_file);

    let mut profile = mock_agent_profile();
    profile.env.insert("MOCK_ACP_HANG".into(), "1".into());
    profile
        .env
        .insert("MOCK_ACP_PID_FILE".into(), pid_file.display().to_string());
    profile.startup_timeout_secs = Some(2);

    let manager = EngineManager::new(temp_store("hang"));
    manager.upsert_profile(profile).await.unwrap();

    let error = manager
        .connect("mock")
        .await
        .expect_err("不回 initialize 的引擎必须报超时");
    assert!(
        format!("{error}").contains("未在 2s 内完成"),
        "错误得说清是超时: {error}"
    );

    // 超时那一刻子进程确实被拉起来过(不然这条测试什么也没验证)。
    let pid = std::fs::read_to_string(&pid_file)
        .expect("mock 引擎应当把自己 pid 写在 MOCK_ACP_PID_FILE 里")
        .trim()
        .parse::<u32>()
        .expect("pid 文件内容不是数字");
    assert!(
        process_gone_within(pid, Duration::from_secs(3)).await,
        "超时之后引擎进程 {pid} 还活着:重试几次就会攒下一串孤儿"
    );
}

/// 进程是否已经退出(Windows 走 `tasklist`,其他平台走 `kill -0`)。
///
/// 用 async 轮询:测试跑在单线程运行时上,这里若阻塞睡,被 abort 的任务就再也
/// 没机会被 drop —— 那样测出来的「进程还活着」是测试自己的问题,不是代码的。
fn process_gone_within(pid: u32, within: Duration) -> impl std::future::Future<Output = bool> {
    async move {
        let deadline = std::time::Instant::now() + within;
        loop {
            if !process_is_alive(pid) {
                return true;
            }
            if std::time::Instant::now() >= deadline {
                return false;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }
}

fn process_is_alive(pid: u32) -> bool {
    #[cfg(windows)]
    {
        let output = std::process::Command::new("tasklist")
            .args(["/FI", &format!("PID eq {pid}"), "/NH"])
            .output();
        match output {
            Ok(output) => String::from_utf8_lossy(&output.stdout).contains(&pid.to_string()),
            Err(_) => false,
        }
    }
    #[cfg(not(windows))]
    {
        std::process::Command::new("kill")
            .args(["-0", &pid.to_string()])
            .status()
            .map(|status| status.success())
            .unwrap_or(false)
    }
}

/// `/` 菜单预热出来的候选会话，第一条消息要接着用：认领之后按对话键建会话，
/// 拿到的必须是同一条 ACP 会话，否则预热白做，引擎那边还会多出一条空会话。
#[tokio::test]
async fn adopted_warm_session_is_reused_by_the_conversation() {
    let manager = EngineManager::new(temp_store("adopt"));
    manager.upsert_profile(mock_agent_profile()).await.unwrap();
    manager.connect("mock").await.unwrap();
    let cwd = std::env::temp_dir().join(format!("acp-core-it-adopt-{}", std::process::id()));
    std::fs::create_dir_all(&cwd).unwrap();

    let warm_key = format!("warm|mock|{}", cwd.to_string_lossy());
    let warm = manager
        .new_session("mock", &warm_key, cwd.clone(), PermissionPolicy::Ask)
        .await
        .unwrap();
    manager.subscribe("mock", &warm_key).await.unwrap();

    let adopted = manager.adopt_session("mock", &warm_key, "conv-adopt").await;
    assert_eq!(adopted.as_deref(), Some(warm.acp_session_id.as_str()));

    // 旧键必须一起解绑：还挂着的话，下一次预热会抱到别人的会话上。
    assert!(
        manager.subscribe("mock", &warm_key).await.is_err(),
        "the warm key must be unbound after adoption"
    );
    assert!(
        manager.adopt_session("mock", &warm_key, "conv-adopt").await.is_none(),
        "adoption cannot happen twice"
    );

    let reopened = manager
        .new_session("mock", "conv-adopt", cwd.clone(), PermissionPolicy::Ask)
        .await
        .unwrap();
    assert_eq!(
        reopened.acp_session_id, warm.acp_session_id,
        "the first message must reuse the warm session"
    );
}

/// 预热会话只在自己那条引擎进程里有效。引擎被换掉（权限档变更、程序换新）
/// 之后不能再认领一个已经死掉的会话 id。
#[tokio::test]
async fn adopt_is_refused_after_the_engine_restarts() {
    let manager = EngineManager::new(temp_store("adopt-gone"));
    manager.upsert_profile(mock_agent_profile()).await.unwrap();
    manager.connect("mock").await.unwrap();
    let cwd = std::env::temp_dir().join(format!("acp-core-it-adopt-gone-{}", std::process::id()));
    std::fs::create_dir_all(&cwd).unwrap();

    let warm_key = format!("warm|mock|{}", cwd.to_string_lossy());
    manager
        .new_session("mock", &warm_key, cwd.clone(), PermissionPolicy::Ask)
        .await
        .unwrap();

    manager.shutdown_engine("mock").await;
    assert!(
        manager.adopt_session("mock", &warm_key, "conv-gone").await.is_none(),
        "a session on a dead engine must not be adopted"
    );
}
