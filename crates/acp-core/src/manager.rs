//! 引擎管理器:档案 + 运行中的引擎连接 + 会话生命周期。
//!
//! 对应 `docs/acp-engine-groups.md` §5:一个成员 = 一个 ACP session;
//! 一个引擎进程服务多个会话(单连接多路复用);跨引擎才是多进程。
//! 所有权与关闭路径:每个会话绑定对话 key;连接拆除时全部结算(§7.7)。

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use tokio::sync::{broadcast, Mutex, RwLock};
use tracing::info;

use agent_client_protocol::v1::schema::{
    AuthenticateRequest, LogoutRequest, PromptRequest, SessionConfigOptionValue,
    SessionConfigValueId, SetSessionConfigOptionRequest,
};
use agent_client_protocol::v1::ConnectionTo;
use agent_client_protocol::{Agent, UntypedMessage};

use crate::error::{AcpError, AcpResult};
use crate::map::StopReasonKind;
use crate::profile::{detect_engines, builtin_presets, EngineProfile, DetectedEngine};
use crate::store::EngineStore;
use crate::transport::{
    cancel_notification, prompt_blocks, spawn_engine, AcpSessionEvent, EngineHandle, EngineInfo,
    EngineShared, PermissionPolicy, SessionEntry,
};

/// 会话视图(session/new 或 session/load 的结果)。
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionView {
    /// 我们的对话 key。
    pub conversation_key: String,
    /// ACP session id(重启后可用于 loadSession 恢复)。
    pub acp_session_id: String,
    /// 初始 configOptions(模型选择器)。
    pub config_options: Vec<serde_json::Value>,
    /// 引擎是否支持 `session/load`(会把历史一起回放)。
    pub supports_load_session: bool,
    /// 引擎是否支持 `session/resume`(装回上下文但不回放)。
    pub supports_resume_session: bool,
    /// 重启后能否接着这条会话继续(上面两者之一)。
    pub can_resume: bool,
}

/// 运行中的引擎。
struct RunningEngine {
    handle: EngineHandle,
    /// 对话 key → ACP session id。
    by_conversation: HashMap<String, String>,
}

/// 引擎管理器对外门面。克隆廉价(内部全是 Arc/RwLock)。
#[derive(Clone)]
pub struct EngineManager {
    store: Arc<EngineStore>,
    /// 用户保存的档案(预设覆盖 + 自定义)。
    saved: Arc<RwLock<Vec<EngineProfile>>>,
    engines: Arc<RwLock<HashMap<String, RunningEngine>>>,
    /// 进行中的 prompt 键(engine|conversation):并发回合快速失败。
    prompt_guards: Arc<Mutex<HashMap<String, ()>>>,
}

impl EngineManager {
    pub fn new(store: EngineStore) -> Self {
        let saved = store.load().unwrap_or_default();
        Self {
            store: Arc::new(store),
            saved: Arc::new(RwLock::new(saved)),
            engines: Arc::new(RwLock::new(HashMap::new())),
            prompt_guards: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn store_path(&self) -> &std::path::Path {
        self.store.path()
    }

    /// 生效档案 = 预设 ∪ 保存覆盖 ∪ 自定义(按 id 去重,保存的优先)。
    pub async fn effective_profiles(&self) -> Vec<EngineProfile> {
        let saved = self.saved.read().await;
        let mut profiles: Vec<EngineProfile> = Vec::new();
        for preset in builtin_presets() {
            if let Some(override_profile) = saved.iter().find(|p| p.id == preset.profile.id) {
                let mut merged = override_profile.clone();
                // 内置引擎的展示名不算用户配置:预设改了名(例如去掉 ACP 后缀)
                // 必须能传到 UI,否则旧档案会把老名字永久锁住。
                merged.display_name = preset.profile.display_name.clone();
                profiles.push(merged);
            } else {
                profiles.push(preset.profile);
            }
        }
        for profile in saved.iter() {
            if !profiles.iter().any(|p| p.id == profile.id) {
                profiles.push(profile.clone());
            }
        }
        profiles
    }

    pub async fn profile(&self, engine_id: &str) -> AcpResult<EngineProfile> {
        let mut profile = self
            .effective_profiles()
            .await
            .into_iter()
            .find(|p| p.id == engine_id)
            .ok_or_else(|| AcpError::ProfileNotFound(engine_id.to_string()))?;
        // 厂商 CLI 自己配置文件里的环境变量(见 `profile::vendor_env`):只补
        // 进程环境里没有的键,也不写回档案,设置面板看不到这些注入。
        for (name, value) in crate::profile::vendor_env(&profile) {
            if std::env::var_os(&name).is_none() {
                profile.env.entry(name).or_insert(value);
            }
        }
        Ok(profile)
    }

    /// 保存(新增或覆盖)档案。
    pub async fn upsert_profile(&self, profile: EngineProfile) -> AcpResult<()> {
        if profile.id.trim().is_empty() || profile.program.trim().is_empty() {
            return Err(AcpError::InvalidProfile {
                profile: profile.id.clone(),
                reason: "id 与 program 不能为空".into(),
            });
        }
        let mut saved = self.saved.write().await;
        match saved.iter_mut().find(|p| p.id == profile.id) {
            Some(existing) => *existing = profile,
            None => saved.push(profile),
        }
        self.persist(&saved).await
    }

    /// 删除档案(内置预设只删覆盖,恢复默认)。
    pub async fn remove_profile(&self, engine_id: &str) -> AcpResult<()> {
        let mut saved = self.saved.write().await;
        saved.retain(|p| p.id != engine_id);
        self.persist(&saved).await
    }

    async fn persist(&self, saved: &[EngineProfile]) -> AcpResult<()> {
        self.store
            .save(saved)
            .map_err(|error| AcpError::Store(error.to_string()))
    }

    /// PATH 探测(§6.1)。
    pub fn detected_engines(&self) -> Vec<DetectedEngine> {
        detect_engines()
    }

    /// 连接(若未连接)。幂等:已连接则直接返回握手信息。
    pub async fn connect(&self, engine_id: &str) -> AcpResult<EngineInfo> {
        {
            let engines = self.engines.read().await;
            if let Some(running) = engines.get(engine_id) {
                return Ok(running.handle.info.clone());
            }
        }
        let profile = self.profile(engine_id).await?;
        if !profile.enabled {
            return Err(AcpError::InvalidProfile {
                profile: engine_id.to_string(),
                reason: "引擎已被禁用".into(),
            });
        }
        // 入口没全局安装就免装运行(`npx -y <包>`):不必先让用户点「安装」。
        let profile = crate::profile::launch_fallback(&profile).unwrap_or(profile);
        let (ready, shared, task) = spawn_engine(&profile).await?;
        let info = ready
            .await
            .map_err(|_| AcpError::Initialize("握手任务中断".into()))??;
        let handle = EngineHandle {
            engine_id: engine_id.to_string(),
            info: info.clone(),
            shared: shared.clone(),
        };
        {
            let mut engines = self.engines.write().await;
            // 双检:等待握手期间可能已被并发 connect。
            if let Some(existing) = engines.get(engine_id).map(|r| r.handle.info.clone()) {
                drop(engines);
                shared.shutdown.cancel();
                let _ = task;
                return Ok(existing);
            }
            engines.insert(
                engine_id.to_string(),
                RunningEngine {
                    handle,
                    by_conversation: HashMap::new(),
                },
            );
        }
        // 连接任务在后台自持:结束时自行结算会话。任务句柄分离(不 abort)。
        std::mem::forget(task);
        Ok(info)
    }

    /// 引擎是否在线;在线则返回握手信息。
    pub async fn connected_info(&self, engine_id: &str) -> Option<EngineInfo> {
        let engines = self.engines.read().await;
        engines.get(engine_id).map(|e| e.handle.info.clone())
    }

    /// 关闭引擎连接(memoized close,§7.7)。
    pub async fn shutdown_engine(&self, engine_id: &str) {
        let shared = {
            let mut engines = self.engines.write().await;
            let running = engines.remove(engine_id);
            running.map(|r| r.handle.shared)
        };
        if let Some(shared) = shared {
            info!(engine = %engine_id, "shutting down ACP engine");
            shared.shutdown.cancel();
        }
    }

    /// 应用退出时关闭全部引擎。
    pub async fn shutdown_all(&self) {
        let ids: Vec<String> = {
            let engines = self.engines.read().await;
            engines.keys().cloned().collect()
        };
        for id in ids {
            self.shutdown_engine(&id).await;
        }
    }

    async fn running(&self, engine_id: &str) -> AcpResult<RunningEngineRef> {
        let engines = self.engines.read().await;
        engines
            .get(engine_id)
            .map(|running| RunningEngineRef {
                shared: running.handle.shared.clone(),
                info: running.handle.info.clone(),
            })
            .ok_or_else(|| AcpError::NotConnected {
                engine: engine_id.to_string(),
                reason: "尚未连接".into(),
            })
    }

    /// 认证(§6.1 认证区:`type: "agent"` 的 authMethod)。
    pub async fn authenticate(&self, engine_id: &str, method_id: &str) -> AcpResult<()> {
        let running = self.running(engine_id).await?;
        let connection = running.shared.connection.read().await.clone();
        let Some(connection) = connection else {
            return Err(AcpError::NotConnected {
                engine: engine_id.to_string(),
                reason: "initialize 尚未完成".into(),
            });
        };
        connection
            .send_request(AuthenticateRequest::new(method_id.to_string()))
            .block_task()
            .await
            .map_err(|error| AcpError::Auth(error.to_string()))?;
        Ok(())
    }

    /// 登出(需要引擎声明 auth.logout 能力)。
    pub async fn logout(&self, engine_id: &str) -> AcpResult<()> {
        let running = self.running(engine_id).await?;
        let connection = running.shared.connection.read().await.clone();
        let Some(connection) = connection else {
            return Err(AcpError::NotConnected {
                engine: engine_id.to_string(),
                reason: "initialize 尚未完成".into(),
            });
        };
        if !running.info.supports_logout {
            return Err(AcpError::UnsupportedCapability("auth.logout".into()));
        }
        connection
            .send_request(LogoutRequest::new())
            .block_task()
            .await
            .map_err(|error| AcpError::Auth(error.to_string()))?;
        Ok(())
    }

    /// 新建(或复用)会话。
    pub async fn new_session(
        &self,
        engine_id: &str,
        conversation_key: &str,
        cwd: PathBuf,
        permission_policy: PermissionPolicy,
    ) -> AcpResult<SessionView> {
        let running = self.running(engine_id).await?;
        {
            let engines = self.engines.read().await;
            if let Some(existing) = engines
                .get(engine_id)
                .and_then(|e| e.by_conversation.get(conversation_key))
            {
                let acp_session_id = existing.clone();
                drop(engines);
                // 同一 ACP session 已经开过:协议不会再回带 configOptions,
                // 用建立会话时缓存的那份,模型选择器才不会空。
                let config_options = running
                    .shared
                    .sessions
                    .read()
                    .await
                    .get(&acp_session_id)
                    .map(|entry| entry.config_options.clone())
                    .unwrap_or_default();
                return Ok(SessionView {
                    conversation_key: conversation_key.to_string(),
                    acp_session_id,
                    config_options,
                    supports_load_session: running.info.supports_load_session,
                    supports_resume_session: running.info.supports_resume_session,
                    can_resume: running.info.supports_session_restore(),
                });
            }
        }
        let connection = running.shared.connection.read().await.clone();
        let Some(connection) = connection else {
            return Err(AcpError::NotConnected {
                engine: engine_id.to_string(),
                reason: "initialize 尚未完成".into(),
            });
        };
        // 会话级 `_meta`(目前只有 Claude 的思考强度):引擎只在建会话时读它,
        // 所以换档位对「下一次建会话」生效 —— 不必重启引擎进程,也不用改
        // 子进程的环境变量(那是启动时的快照)。
        let meta = self
            .profile(engine_id)
            .await
            .ok()
            .and_then(|profile| crate::profile::session_meta(&profile));
        let mut params = serde_json::json!({
            "cwd": cwd.to_string_lossy(),
            "mcpServers": [],
        });
        if let Some(serde_json::Value::Object(map)) = meta {
            params["_meta"] = serde_json::Value::Object(map);
        }
        let raw = send_untyped(&connection, "session/new", params).await?;
        let acp_session_id = raw
            .get("sessionId")
            .and_then(|value| value.as_str())
            .ok_or_else(|| AcpError::Rpc {
                method: "session/new".into(),
                message: "响应里没有 sessionId".into(),
            })?
            .to_string();
        let config_options = session_config_options(&raw);
        self.register_session(
            engine_id,
            SessionEntry {
                key: conversation_key.to_string(),
                events: broadcast::channel(256).0,
                permission_policy,
                cwd,
                config_options: config_options.clone(),
                commands: None,
            },
            acp_session_id.clone(),
        )
        .await;
        // 厂商配置里声明了模型(Claude 的 `ANTHROPIC_MODEL`)就直接选它:
        // 引擎自带的 `default` 会落到它自己的模型名,自建网关往往没放行。
        let config_options = self
            .apply_declared_model(engine_id, conversation_key, &acp_session_id)
            .await
            .unwrap_or(config_options);
        Ok(SessionView {
            conversation_key: conversation_key.to_string(),
            acp_session_id,
            config_options,
            supports_load_session: running.info.supports_load_session,
            supports_resume_session: running.info.supports_resume_session,
            can_resume: running.info.supports_session_restore(),
        })
    }

    /// 恢复既有会话。
    ///
    /// 引擎申报 `loadSession` 时走 `session/load`(会回放历史);只申报
    /// `sessionCapabilities.resume` 时走 `session/resume`(装回上下文但不回放)。
    /// DSH 属于后者:它把 `session/load` 报成 `-32601 Method not found`,却
    /// 完整实现 `session/resume` 并回带 configOptions。
    pub async fn resume_session(
        &self,
        engine_id: &str,
        conversation_key: &str,
        acp_session_id: &str,
        cwd: PathBuf,
        permission_policy: PermissionPolicy,
    ) -> AcpResult<SessionView> {
        let running = self.running(engine_id).await?;
        // 这条会话在本进程里还活着:别再发恢复请求。
        // DSH 对活着的会话回 `-32602 Invalid params: session is already active`,
        // 而它的上下文本来就在,直接复用缓存即可(和 new_session 的复用分支同理)。
        {
            let engines = self.engines.read().await;
            let live = engines
                .get(engine_id)
                .and_then(|e| e.by_conversation.get(conversation_key))
                .cloned();
            if live.as_deref() == Some(acp_session_id) {
                drop(engines);
                let config_options = running
                    .shared
                    .sessions
                    .read()
                    .await
                    .get(acp_session_id)
                    .map(|entry| entry.config_options.clone())
                    .unwrap_or_default();
                return Ok(SessionView {
                    conversation_key: conversation_key.to_string(),
                    acp_session_id: acp_session_id.to_string(),
                    config_options,
                    supports_load_session: running.info.supports_load_session,
                    supports_resume_session: running.info.supports_resume_session,
                    can_resume: running.info.supports_session_restore(),
                });
            }
        }
        if !running.info.supports_session_restore() {
            return Err(AcpError::UnsupportedCapability("session/resume".into()));
        }
        let connection = running.shared.connection.read().await.clone();
        let Some(connection) = connection else {
            return Err(AcpError::NotConnected {
                engine: engine_id.to_string(),
                reason: "initialize 尚未完成".into(),
            });
        };
        // 优先 loadSession:它才是「把历史也拿回来」的那一条;
        // 引擎没报就退到 resume,两者的响应形状完全一致。
        // 两个响应都得按原始 JSON 读:老式 `models` 没有对应的 SDK 字段。
        let cwd_text = cwd.to_string_lossy().to_string();
        let config_options: Vec<serde_json::Value> = if running.info.supports_load_session {
            send_untyped(
                &connection,
                "session/load",
                serde_json::json!({
                    "sessionId": acp_session_id,
                    "cwd": cwd_text,
                    "mcpServers": [],
                }),
            )
            .await
            .map(|raw| session_config_options(&raw))?
        } else {
            send_untyped(
                &connection,
                "session/resume",
                serde_json::json!({
                    "sessionId": acp_session_id,
                    "cwd": cwd_text,
                    "mcpServers": [],
                }),
            )
            .await
            .map(|raw| session_config_options(&raw))?
        };
        // session/load 与 session/resume 的响应都不回带 session id:恢复的就是请求里的那个。
        self.register_session(
            engine_id,
            SessionEntry {
                key: conversation_key.to_string(),
                events: broadcast::channel(256).0,
                permission_policy,
                cwd,
                config_options: config_options.clone(),
                commands: None,
            },
            acp_session_id.to_string(),
        )
        .await;
        // 恢复回来的会话也可能停在引擎自带的默认模型上(上一次就是这么 403 的),
        // 厂商配置声明了模型就顺手切过去。
        let config_options = self
            .apply_declared_model(engine_id, conversation_key, acp_session_id)
            .await
            .unwrap_or(config_options);
        Ok(SessionView {
            conversation_key: conversation_key.to_string(),
            acp_session_id: acp_session_id.to_string(),
            config_options,
            supports_load_session: running.info.supports_load_session,
            supports_resume_session: running.info.supports_resume_session,
            can_resume: running.info.supports_session_restore(),
        })
    }

    async fn register_session(
        &self,
        engine_id: &str,
        entry: SessionEntry,
        acp_session_id: String,
    ) {
        let mut engines = self.engines.write().await;
        if let Some(running) = engines.get_mut(engine_id) {
            running
                .by_conversation
                .insert(entry.key.clone(), acp_session_id.clone());
            let mut sessions = running.handle.shared.sessions.write().await;
            // 同一 ACP session 重复注册(对话切换来回 open)时复用既有事件通道:
            // 进行中的回合订阅不会被替换,流式事件不丢。
            let entry = match sessions.get(&acp_session_id) {
                Some(existing) if existing.key == entry.key => {
                    let mut reused = entry;
                    reused.events = existing.events.clone();
                    // 重复注册时若这次没拿到 configOptions,沿用上次缓存。
                    if reused.config_options.is_empty() {
                        reused.config_options = existing.config_options.clone();
                    }
                    // 指令清单只在会话建立时推一次,重开时同样要沿用。
                    if reused.commands.is_none() {
                        reused.commands = existing.commands.clone();
                    }
                    reused
                }
                _ => entry,
            };
            sessions.insert(acp_session_id.clone(), entry);
            // 会话项已经在了,再放开写锁去补投暂存的通知:
            // 补投自己要读会话表,握着写锁重入会卡死。
            drop(sessions);
            running
                .handle
                .shared
                .flush_early_notifications(&acp_session_id)
                .await;
        }
    }

    /// 会话当前登记的斜杠指令(引擎在 `available_commands_update` 里声明的)。
    ///
    /// `None` 表示引擎还没推过——要么不支持,要么推送还没到;`Some(vec![])` 才是
    /// 「引擎明确声明了,只是现在没有指令」。界面要区分这两种状态,所以不合并成空列表。
    pub async fn declared_commands(
        &self,
        engine_id: &str,
        conversation_key: &str,
    ) -> Option<Vec<serde_json::Value>> {
        let Ok(running) = self.running(engine_id).await else {
            return None;
        };
        let sessions = running.shared.sessions.read().await;
        sessions
            .values()
            .find(|entry| entry.key == conversation_key)
            .and_then(|entry| entry.commands.clone())
    }

    /// 会话当前登记的斜杠指令,未声明时退化成空列表。
    pub async fn session_commands(
        &self,
        engine_id: &str,
        conversation_key: &str,
    ) -> Vec<serde_json::Value> {
        self.declared_commands(engine_id, conversation_key)
            .await
            .unwrap_or_default()
    }

    /// 等引擎把指令清单推过来(最多 `timeout`)。
    ///
    /// 引擎是在 `session/new` 的响应**之后**才推 `available_commands_update` 的
    /// (适配器里是 `setTimeout(..., 0)`),所以客户端必须在拿到会话后立刻订阅,
    /// 否则那条推送会在没有订阅者时被丢掉,`/` 菜单永远是空的。
    ///
    /// 返回值与 [`Self::declared_commands`] 同义:超时仍未推送是 `None`,不是空列表。
    pub async fn wait_for_commands(
        &self,
        engine_id: &str,
        conversation_key: &str,
        timeout: std::time::Duration,
    ) -> Option<Vec<serde_json::Value>> {
        if let Some(cached) = self.declared_commands(engine_id, conversation_key).await {
            return Some(cached);
        }
        let Ok(mut events) = self.subscribe(engine_id, conversation_key).await else {
            return None;
        };
        let deadline = tokio::time::Instant::now() + timeout;
        loop {
            let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
            if remaining.is_zero() {
                // 等不到推送不等于没有清单:订阅期间缓存可能已经被别人填上了。
                return self.declared_commands(engine_id, conversation_key).await;
            }
            match tokio::time::timeout(remaining, events.recv()).await {
                Ok(Ok(AcpSessionEvent::Commands(commands))) => return Some(commands),
                Ok(Ok(_)) => continue,
                Ok(Err(_)) => return None,
                Err(_) => return self.declared_commands(engine_id, conversation_key).await,
            }
        }
    }

    /// 订阅某对话的会话事件。
    pub async fn subscribe(
        &self,
        engine_id: &str,
        conversation_key: &str,
    ) -> AcpResult<broadcast::Receiver<AcpSessionEvent>> {
        let engines = self.engines.read().await;
        let running = engines
            .get(engine_id)
            .ok_or_else(|| AcpError::NotConnected {
                engine: engine_id.to_string(),
                reason: "尚未连接".into(),
            })?;
        let acp_session_id = running
            .by_conversation
            .get(conversation_key)
            .ok_or_else(|| AcpError::SessionNotFound(conversation_key.to_string()))?;
        let sessions = running.handle.shared.sessions.read().await;
        let entry = sessions
            .get(acp_session_id)
            .ok_or_else(|| AcpError::SessionNotFound(conversation_key.to_string()))?;
        Ok(entry.events.subscribe())
    }

    /// 发送 prompt。流式更新经 [`Self::subscribe`] 的事件通道送达。
    pub async fn prompt(
        &self,
        engine_id: &str,
        conversation_key: &str,
        text: String,
    ) -> AcpResult<()> {
        let acp_session_id = self.engines.read().await
            .get(engine_id)
            .and_then(|engine| engine.by_conversation.get(conversation_key).cloned())
            .ok_or_else(|| AcpError::SessionNotFound(conversation_key.to_string()))?;
        let prompt_key = format!("{engine_id}|{acp_session_id}");
        {
            let mut guards = self.prompt_guards.lock().await;
            if guards.contains_key(&prompt_key) {
                return Err(AcpError::SessionBusy {
                    session: conversation_key.to_string(),
                });
            }
            guards.insert(prompt_key.clone(), ());
        }
        let result = self
            .prompt_inner(engine_id, conversation_key, text, prompt_key.clone())
            .await;
        if result.is_err() {
            self.prompt_guards.lock().await.remove(&prompt_key);
        }
        result
    }

    async fn prompt_inner(
        &self,
        engine_id: &str,
        conversation_key: &str,
        text: String,
        prompt_key: String,
    ) -> AcpResult<()> {
        let running = self.running(engine_id).await?;
        let acp_session_id = {
            let engines = self.engines.read().await;
            engines
                .get(engine_id)
                .and_then(|e| e.by_conversation.get(conversation_key).cloned())
                .ok_or_else(|| AcpError::SessionNotFound(conversation_key.to_string()))?
        };
        let connection = running.shared.connection.read().await.clone();
        let Some(connection) = connection else {
            return Err(AcpError::NotConnected {
                engine: engine_id.to_string(),
                reason: "initialize 尚未完成".into(),
            });
        };
        let (events, cwd) = {
            let sessions = running.shared.sessions.read().await;
            let entry = sessions
                .get(&acp_session_id)
                .ok_or_else(|| AcpError::SessionNotFound(conversation_key.to_string()))?;
            (entry.events.clone(), entry.cwd.clone())
        };
        // ACP 协议不带 usage;Claude 系引擎的 CLI 会把每轮的 token/成本写进
        // 会话转录,所以回合开始前先记下基线(见 `crate::usage`)。
        let tracks_usage = self
            .profile(engine_id)
            .await
            .map(|profile| crate::profile::is_claude_family(&profile))
            .unwrap_or(false);
        let usage_baseline = tracks_usage.then(|| crate::usage::turn_baseline(&cwd, &acp_session_id));
        let guards = self.prompt_guards.clone();
        let request = PromptRequest::new(acp_session_id.clone(), prompt_blocks(text));
        let future = connection.send_request(request).block_task();
        tokio::spawn(async move {
            let outcome = match future.await {
                Ok(response) => Ok(StopReasonKind::from_acp(&response.stop_reason)),
                Err(error) => Err(error.to_string()),
            };
            // 转录偶尔比 stopReason 晚一点点落盘,短暂重试再放弃。
            if let Some(baseline) = usage_baseline {
                let cwd = cwd.clone();
                let session_id = acp_session_id.clone();
                let usage = tokio::task::spawn_blocking(move || {
                    for attempt in 0..3 {
                        if let Some(usage) = crate::usage::turn_usage(&cwd, &session_id, &baseline) {
                            return Some(usage);
                        }
                        if attempt < 2 {
                            std::thread::sleep(std::time::Duration::from_millis(120));
                        }
                    }
                    None
                })
                .await
                .ok()
                .flatten();
                if let Some(usage) = usage {
                    let _ = events.send(AcpSessionEvent::Usage(usage.to_agent_usage_json()));
                }
            }
            guards.lock().await.remove(&prompt_key);
            let _ = events.send(AcpSessionEvent::PromptFinished(outcome));
        });
        Ok(())
    }

    /// 取消会话当前回合。
    pub async fn cancel(&self, engine_id: &str, conversation_key: &str) -> AcpResult<()> {
        let running = self.running(engine_id).await?;
        let acp_session_id = {
            let engines = self.engines.read().await;
            engines
                .get(engine_id)
                .and_then(|e| e.by_conversation.get(conversation_key).cloned())
                .ok_or_else(|| AcpError::SessionNotFound(conversation_key.to_string()))?
        };
        let connection = running.shared.connection.read().await.clone();
        let Some(connection) = connection else {
            return Err(AcpError::NotConnected {
                engine: engine_id.to_string(),
                reason: "initialize 尚未完成".into(),
            });
        };
        connection
            .send_notification(cancel_notification(&acp_session_id))
            .map_err(|error| AcpError::Rpc {
                method: "session/cancel".into(),
                message: error.to_string(),
            })?;
        Ok(())
    }

    /// 设置会话配置选项(模型 / 模式 / 推理档位,§4.2 configOptions)。
    ///
    /// 返回值是引擎回带的权威 `configOptions`(换模型后选项集合可能变),
    /// 调用方可以直接拿来刷新选择器;引擎不回带时返回改过 `currentValue` 的缓存。
    /// 用户回答引擎的权限请求(`PermissionPolicy::Ask` 档)。
    ///
    /// `option_id` 必须是引擎在事件里给过的那个;空字符串表示明确拒绝。
    /// 返回 `false` 说明这个请求已经结束(超时或被自动应答过)。
    pub async fn respond_permission(
        &self,
        engine_id: &str,
        request_id: &str,
        option_id: &str,
    ) -> AcpResult<bool> {
        let running = self.running(engine_id).await?;
        Ok(running.shared.respond_permission(request_id, option_id).await)
    }

    /// 回答引擎的提问。`content` 为 `None` 表示拒绝。
    pub async fn respond_inquiry(
        &self,
        engine_id: &str,
        request_id: &str,
        content: Option<serde_json::Value>,
    ) -> AcpResult<bool> {
        let running = self.running(engine_id).await?;
        Ok(running.shared.respond_inquiry(request_id, content).await)
    }

    /// 切换会话里的一个选项(模型 / 思考强度 / 模式)。
    ///
    /// 引擎常把「换模型」当成一次整体重置:换完模型顺手把思考强度打回默认档,
    /// 用户刚选的 `max` 就没了。所以切完先比对一次,被顺手改掉的其它选项按
    /// 切换前的值再设回去 —— 用户动的是这一个,别的不该跟着变。
    pub async fn set_config_option(
        &self,
        engine_id: &str,
        conversation_key: &str,
        config_id: &str,
        value_id: &str,
    ) -> AcpResult<Vec<serde_json::Value>> {
        let running = self.running(engine_id).await?;
        let acp_session_id = {
            let engines = self.engines.read().await;
            engines
                .get(engine_id)
                .and_then(|e| e.by_conversation.get(conversation_key).cloned())
                .ok_or_else(|| AcpError::SessionNotFound(conversation_key.to_string()))?
        };
        let connection = running.shared.connection.read().await.clone();
        let Some(connection) = connection else {
            return Err(AcpError::NotConnected {
                engine: engine_id.to_string(),
                reason: "initialize 尚未完成".into(),
            });
        };
        let before = {
            let sessions = running.shared.sessions.read().await;
            sessions
                .get(&acp_session_id)
                .map(|entry| entry.config_options.clone())
                .unwrap_or_default()
        };
        let returned =
            apply_config_option(&running, &connection, &acp_session_id, config_id, value_id).await?;
        let mut current = merge_option_change(before.clone(), returned, config_id, value_id);
        for (id, value) in options_to_restore(&before, &current, config_id) {
            match apply_config_option(&running, &connection, &acp_session_id, &id, &value).await {
                Ok(returned) => {
                    current = merge_option_change(current, returned, &id, &value);
                }
                // 还原失败不拦调用方:这一项已经是引擎给的值,只是没保住用户的选择。
                Err(error) => info!(
                    engine = engine_id,
                    option = id.as_str(),
                    %error,
                    "切回原档失败，保留引擎给的默认值"
                ),
            }
        }
        if let Some(entry) = running
            .shared
            .sessions
            .write()
            .await
            .get_mut(&acp_session_id)
        {
            entry.config_options = current.clone();
        }
        Ok(current)
    }

    /// 新会话默认选上厂商配置里声明的模型。
    ///
    /// `claude-code-acp` 的 `default` 会解析成它内置的 `sonnet`,而自建网关
    /// 通常只放行了几个模型,于是新会话第一句话就回 403
    /// `key_model_access_denied`;终端里的 `claude` 读的是 `ANTHROPIC_MODEL`,
    /// 所以终端能跑、这里跑不了。声明了模型就直接选它,省掉手动改一次。
    ///
    /// 声明值可能是网关上的原始模型名(如 `balanced[1m]`),而 CLI 的 `--model`
    /// 只认别名和真实模型 id —— 引擎自己会把原始名当默认值带出来,再在第一句话
    /// 时被拒。所以这里用 [`crate::profile::model_candidates_from_env`] 给的
    /// 别名候选,和引擎返回的模型清单求交,取第一个对得上的。
    async fn apply_declared_model(
        &self,
        engine_id: &str,
        conversation_key: &str,
        acp_session_id: &str,
    ) -> Option<Vec<serde_json::Value>> {
        let profile = self.profile(engine_id).await.ok()?;
        let candidates = crate::profile::model_candidates_from_env(&crate::profile::vendor_env(
            &profile,
        ));
        if candidates.is_empty() {
            return None;
        }
        let (config_id, current, values) = {
            let running = self.running(engine_id).await.ok()?;
            let sessions = running.shared.sessions.read().await;
            let option = sessions
                .get(acp_session_id)?
                .config_options
                .iter()
                .find(|option| {
                    option.get("category").and_then(|value| value.as_str()) == Some("model")
                })?;
            let config_id = option.get("id").and_then(|value| value.as_str())?.to_string();
            let current = option
                .get("currentValue")
                .and_then(|value| value.as_str())
                .map(str::to_string);
            let values: Vec<String> = option
                .get("options")
                .and_then(|value| value.as_array())
                .map(|items| {
                    items
                        .iter()
                        .filter_map(|item| {
                            item.get("value")
                                .and_then(|value| value.as_str())
                                .map(str::to_string)
                        })
                        .collect()
                })
                .unwrap_or_default();
            (config_id, current, values)
        };
        // 按候选顺序取第一个「引擎真的列出来、且不是当前值」的:候选是别名，
        // 清单是引擎自己给的,两边对上才说明这个值它认。
        let declared = candidates
            .into_iter()
            .find(|value| values.contains(value) && current.as_deref() != Some(value.as_str()))?;
        info!(
            engine = engine_id,
            model = declared.as_str(),
            "新会话直接选上厂商配置里的模型"
        );
        self.set_config_option(engine_id, conversation_key, &config_id, &declared)
            .await
            .ok()
    }

    /// 对话使用的引擎绑定(前端引擎不匹配判定用)。
    pub async fn conversation_engine(&self, conversation_key: &str) -> Option<String> {
        let engines = self.engines.read().await;
        for (engine_id, running) in engines.iter() {
            if running.by_conversation.contains_key(conversation_key) {
                return Some(engine_id.clone());
            }
        }
        None
    }

    /// 把预热建好的会话认领给真正要用它的对话 key。
    ///
    /// `/` 菜单在还没发第一条消息的对话里，先按「智能体 + 目录」建一条候选会话，清单是从
    /// 这条会话读出来的。第一条消息不能另建一条 —— 那样预热白做，引擎那边还多出一条空
    /// 会话。这里把绑定换到对话 key 上，随后 `new_session` 会走进复用分支，拿到同一个
    /// ACP session。
    ///
    /// 没有可认领的候选会话（还没预热、已被关掉、或这条对话自己已经连上了）返回 `None`，
    /// 调用方照常新建即可。
    pub async fn adopt_session(
        &self,
        engine_id: &str,
        from_key: &str,
        to_key: &str,
    ) -> Option<String> {
        if from_key == to_key {
            return None;
        }
        let (shared, acp_session_id) = {
            let mut engines = self.engines.write().await;
            let running = engines.get_mut(engine_id)?;
            // 这条对话已经有自己的会话:不复用,免得多出一条空会话互相顶替。
            if running.by_conversation.contains_key(to_key) {
                return None;
            }
            let id = running.by_conversation.remove(from_key)?;
            running.by_conversation.insert(to_key.to_string(), id.clone());
            (running.handle.shared.clone(), id)
        };
        // 会话项里的 key 是映射事件、定位对话用的,跟着一起换,不能留旧值。
        if let Some(entry) = shared.sessions.write().await.get_mut(&acp_session_id) {
            entry.key = to_key.to_string();
        }
        info!(engine = engine_id, session = %acp_session_id, from = from_key, to = to_key, "认领预热会话");
        Some(acp_session_id)
    }

    /// 关闭单个会话(对话被删除时调用)。
    pub async fn close_session(&self, engine_id: &str, conversation_key: &str) {
        let (shared, acp_session_id, supports_close) = {
            let mut engines = self.engines.write().await;
            let Some(running) = engines.get_mut(engine_id) else {
                return;
            };
            let Some(id) = running.by_conversation.remove(conversation_key) else {
                return;
            };
            let supports_close = running
                .handle
                .info
                .raw
                .pointer("/agentCapabilities/sessionCapabilities/close")
                .is_some_and(serde_json::Value::is_object);
            (running.handle.shared.clone(), id, supports_close)
        };
        if supports_close {
            let connection = shared.connection.read().await.clone();
            if let Some(connection) = connection {
                match tokio::time::timeout(
                    std::time::Duration::from_secs(10),
                    send_untyped(
                        &connection,
                        "session/close",
                        serde_json::json!({ "sessionId": &acp_session_id }),
                    ),
                )
                .await
                {
                    Ok(Ok(_)) => {}
                    Ok(Err(error)) => tracing::warn!(%engine_id, %error, "远端会话关闭失败"),
                    Err(_) => tracing::warn!(%engine_id, "远端会话关闭超时"),
                }
            }
        }
        shared.sessions.write().await.remove(&acp_session_id);
    }
}

/// 发一条只关心原始 JSON 的请求。
///
/// 会话类响应里有两处会被类型化结构丢掉:「老式」`models`/`modes` 在 v1 schema
/// 里没有位置,`configOptions` 本身又是可选的。统一走 untyped 通道,取哪一路
/// 交给 `session_config_options` 判断。
/// 把一次切换真正发给引擎。
///
/// 三条通道:标准 `session/set_config_option`;老式 `models` 声明的引擎走
/// `session/set_model`;老式 `modes` 声明的走 `session/set_mode`。后两条不回带
/// 选项集,标记由 `session_config_options` 打在合成选项的 `acpLegacy` 上。
async fn apply_config_option(
    running: &RunningEngineRef,
    connection: &ConnectionTo<Agent>,
    acp_session_id: &str,
    config_id: &str,
    value_id: &str,
) -> AcpResult<Vec<serde_json::Value>> {
    let legacy = {
        let sessions = running.shared.sessions.read().await;
        sessions
            .get(acp_session_id)
            .and_then(|entry| {
                entry.config_options.iter().find(|option| {
                    option.get("id").and_then(|value| value.as_str()) == Some(config_id)
                })
            })
            .and_then(|option| option.get("acpLegacy").and_then(|value| value.as_str()))
            .map(str::to_string)
    };
    match legacy.as_deref() {
        Some("model") => {
            send_untyped(
                connection,
                "session/set_model",
                serde_json::json!({
                    "sessionId": acp_session_id,
                    "modelId": value_id,
                }),
            )
            .await?;
            Ok(Vec::new())
        }
        // 权限模式:引擎只认 `session/set_mode`。换完立刻生效,不重启进程。
        Some("mode") => {
            send_untyped(
                connection,
                "session/set_mode",
                serde_json::json!({
                    "sessionId": acp_session_id,
                    "modeId": value_id,
                }),
            )
            .await?;
            Ok(Vec::new())
        }
        _ => {
            let response = connection
                .send_request(SetSessionConfigOptionRequest::new(
                    acp_session_id.to_string(),
                    config_id.to_string(),
                    SessionConfigOptionValue::from(SessionConfigValueId::new(value_id.to_string())),
                ))
                .block_task()
                .await
                .map_err(|error| AcpError::Rpc {
                    method: "session/set_config_option".into(),
                    message: error.to_string(),
                })?;
            Ok(response
                .config_options
                .iter()
                .map(|option| serde_json::to_value(option).unwrap_or(serde_json::Value::Null))
                .collect())
        }
    }
}

/// 把一次切换的结果并回选项集。
///
/// 引擎回带了完整选项就整体替换;没回带(老式 `set_model` / `set_mode`)只改这
/// 一项的当前值,其余原样留着。
fn merge_option_change(
    mut current: Vec<serde_json::Value>,
    returned: Vec<serde_json::Value>,
    config_id: &str,
    value_id: &str,
) -> Vec<serde_json::Value> {
    if !returned.is_empty() {
        return returned;
    }
    for option in current.iter_mut() {
        if option.get("id").and_then(|value| value.as_str()) != Some(config_id) {
            continue;
        }
        if let Some(object) = option.as_object_mut() {
            object.insert(
                "currentValue".into(),
                serde_json::Value::String(value_id.to_string()),
            );
        }
    }
    current
}

/// 切一个选项之后,被引擎顺手改掉的其它选项。
///
/// 只认三类用户会自己选的用途(`model` / `thought_level` / `mode`);还要求原值
/// 在新清单里仍然提供 —— 换模型后引擎可能真的不再给某个强度,硬设回去只会再
/// 报一次错。
fn options_to_restore(
    before: &[serde_json::Value],
    after: &[serde_json::Value],
    changed_id: &str,
) -> Vec<(String, String)> {
    let mut restores = Vec::new();
    for option in before {
        let Some(id) = option.get("id").and_then(|value| value.as_str()) else {
            continue;
        };
        if id == changed_id {
            continue;
        }
        let category = option
            .get("category")
            .and_then(|value| value.as_str())
            .unwrap_or_default();
        if !matches!(category, "model" | "thought_level" | "mode") {
            continue;
        }
        let Some(wanted) = option.get("currentValue").and_then(|value| value.as_str()) else {
            continue;
        };
        let Some(now) = after
            .iter()
            .find(|candidate| candidate.get("id").and_then(|value| value.as_str()) == Some(id))
        else {
            continue;
        };
        if now.get("currentValue").and_then(|value| value.as_str()) == Some(wanted) {
            continue;
        }
        let still_offered = now
            .get("options")
            .and_then(|value| value.as_array())
            .map(|items| {
                items
                    .iter()
                    .any(|item| item.get("value").and_then(|value| value.as_str()) == Some(wanted))
            })
            .unwrap_or(false);
        if !still_offered {
            continue;
        }
        restores.push((id.to_string(), wanted.to_string()));
    }
    restores
}

async fn send_untyped(
    connection: &ConnectionTo<Agent>,
    method: &str,
    params: serde_json::Value,
) -> AcpResult<serde_json::Value> {
    let message = UntypedMessage::new(method, params).map_err(|error| AcpError::Rpc {
        method: method.to_string(),
        message: format!("构造请求失败: {error}"),
    })?;
    connection
        .send_request(message)
        .block_task()
        .await
        .map_err(|error| AcpError::Rpc {
            method: method.to_string(),
            message: error.to_string(),
        })
}

/// 会话响应里的模型选择器(两条声明路径都认)。
///
/// 新路是 `configOptions`(`category` 标明用途);老路是顶层
/// `models`(`{currentModelId, availableModels}`)。有的引擎只走老路
/// (claude-code-acp 就是),只读 `configOptions` 会让右下角模型选择器恒空。
fn session_config_options(raw: &serde_json::Value) -> Vec<serde_json::Value> {
    let mut options: Vec<serde_json::Value> = raw
        .get("configOptions")
        .and_then(|value| value.as_array())
        .map(|items| {
            items
                .iter()
                .filter(|item| item.is_object())
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    let has_model = options
        .iter()
        .any(|option| option.get("category").and_then(|value| value.as_str()) == Some("model"));
    if !has_model {
        if let Some(option) = legacy_model_option(raw.get("models")) {
            options.push(option);
        }
    }
    let has_mode = options
        .iter()
        .any(|option| option.get("category").and_then(|value| value.as_str()) == Some("mode"));
    if !has_mode {
        if let Some(option) = legacy_mode_option(raw.get("modes")) {
            options.push(option);
        }
    }
    options
}

/// 引擎声明的权限模式 → `category: "mode"` 选择器。
///
/// 形状是 `{currentModeId, availableModes: [{id, name, description}]}`。这一路
/// 和 `models` 一样被 v1 的类型化结构丢掉,所以只能读原始 JSON。
/// `acpLegacy` 标记告诉 setter:换模式走 `session/set_mode`,引擎没有为它开
/// `set_config_option` 通道。
///
/// 模式是引擎自己的语义(claude-code-acp 是 `default` / `acceptEdits` /
/// `plan` / `dontAsk` / `bypassPermissions`),换了立刻生效、不用重启进程 ——
/// 这就是 CLI 里 `/mode` 那件事。
fn legacy_mode_option(modes: Option<&serde_json::Value>) -> Option<serde_json::Value> {
    let modes = modes?;
    let available = modes.get("availableModes")?.as_array()?;
    let choices: Vec<serde_json::Value> = available
        .iter()
        .filter_map(|mode| {
            let value = mode.get("id").and_then(|item| item.as_str())?;
            Some(serde_json::json!({
                "value": value,
                "name": mode.get("name").and_then(|item| item.as_str()).unwrap_or(value),
                "description": mode.get("description").and_then(|item| item.as_str()),
            }))
        })
        .collect();
    if choices.is_empty() {
        return None;
    }
    let current = modes
        .get("currentModeId")
        .and_then(|value| value.as_str())
        .map(str::to_string)
        .or_else(|| {
            choices
                .first()
                .and_then(|choice| choice.get("value"))
                .and_then(|value| value.as_str())
                .map(str::to_string)
        })?;
    Some(serde_json::json!({
        "id": "mode",
        "name": "模式",
        "category": "mode",
        "type": "select",
        "currentValue": current,
        "options": choices,
        "acpLegacy": "mode",
    }))
}

/// 老式 `models` → `category: "model"` 选择器。
///
/// 形状是 `{currentModelId, availableModels: [{modelId, name, description}]}`。
/// `acpLegacy` 是给 `set_config_option` 的标记:这类引擎换模型得走
/// `session/set_model`,没有 `session/set_config_option` 通道。
fn legacy_model_option(models: Option<&serde_json::Value>) -> Option<serde_json::Value> {
    let models = models?;
    let available = models.get("availableModels")?.as_array()?;
    let choices: Vec<serde_json::Value> = available
        .iter()
        .filter_map(|model| {
            let value = model.get("modelId").and_then(|item| item.as_str())?;
            Some(serde_json::json!({
                "value": value,
                "name": model.get("name").and_then(|item| item.as_str()).unwrap_or(value),
                "description": model.get("description").and_then(|item| item.as_str()),
            }))
        })
        .collect();
    if choices.is_empty() {
        return None;
    }
    let current = models
        .get("currentModelId")
        .and_then(|value| value.as_str())
        .map(str::to_string)
        .or_else(|| {
            choices
                .first()
                .and_then(|choice| choice.get("value"))
                .and_then(|value| value.as_str())
                .map(str::to_string)
        })?;
    Some(serde_json::json!({
        "id": "model",
        "name": "模型",
        "category": "model",
        "type": "select",
        "currentValue": current,
        "options": choices,
        "acpLegacy": "model",
    }))
}

/// 运行引擎的轻量引用。
struct RunningEngineRef {
    shared: Arc<EngineShared>,
    info: EngineInfo,
}

#[cfg(test)]
mod tests {
    use super::{merge_option_change, options_to_restore};
    use serde_json::{json, Value};

    fn option(id: &str, category: &str, current: &str, values: &[&str]) -> Value {
        json!({
            "id": id,
            "category": category,
            "currentValue": current,
            "options": values
                .iter()
                .map(|value| json!({ "value": value }))
                .collect::<Vec<_>>(),
        })
    }

    fn pairs(restores: &[(String, String)]) -> Vec<String> {
        restores
            .iter()
            .map(|(id, value)| format!("{id}={value}"))
            .collect()
    }

    #[test]
    fn untouched_options_are_left_alone() {
        let before = vec![
            option("model", "model", "a", &["a", "b"]),
            option("reasoning_effort", "thought_level", "max", &["low", "high", "max"]),
        ];
        let after = vec![
            option("model", "model", "b", &["a", "b"]),
            option("reasoning_effort", "thought_level", "max", &["low", "high", "max"]),
        ];
        assert!(options_to_restore(&before, &after, "model").is_empty());
    }

    #[test]
    fn model_change_that_resets_effort_restores_previous_effort() {
        let before = vec![
            option("model", "model", "a", &["a", "b"]),
            option("reasoning_effort", "thought_level", "max", &["low", "high", "max"]),
        ];
        let after = vec![
            option("model", "model", "b", &["a", "b"]),
            option("reasoning_effort", "thought_level", "high", &["low", "high", "max"]),
        ];
        assert_eq!(
            pairs(&options_to_restore(&before, &after, "model")),
            vec!["reasoning_effort=max".to_string()]
        );
    }

    #[test]
    fn value_the_engine_no_longer_offers_is_not_forced_back() {
        let before = vec![
            option("model", "model", "a", &["a", "b"]),
            option("reasoning_effort", "thought_level", "max", &["low", "high", "max"]),
        ];
        let after = vec![
            option("model", "model", "b", &["a", "b"]),
            option("reasoning_effort", "thought_level", "low", &["low", "high"]),
        ];
        assert!(options_to_restore(&before, &after, "model").is_empty());
    }

    #[test]
    fn changed_option_is_never_restored() {
        let before = vec![option("model", "model", "a", &["a", "b"])];
        let after = vec![option("model", "model", "b", &["a", "b"])];
        assert!(options_to_restore(&before, &after, "model").is_empty());
    }

    #[test]
    fn unknown_category_is_left_to_the_engine() {
        let before = vec![option("agent_config", "custom", "one", &["one", "two"])];
        let after = vec![option("agent_config", "custom", "two", &["one", "two"])];
        assert!(options_to_restore(&before, &after, "model").is_empty());
    }

    #[test]
    fn legacy_reply_patches_current_value_instead_of_replacing_options() {
        let current = vec![
            option("model", "model", "a", &["a", "b"]),
            option("reasoning_effort", "thought_level", "max", &["low", "high", "max"]),
        ];
        let merged = merge_option_change(current, Vec::new(), "model", "b");
        assert_eq!(merged[0]["currentValue"], json!("b"));
        assert_eq!(merged[1]["currentValue"], json!("max"));
    }

    #[test]
    fn engine_reply_replaces_the_whole_option_set() {
        let current = vec![option("model", "model", "a", &["a", "b"])];
        let returned = vec![option("model", "model", "b", &["a", "b"])];
        let merged = merge_option_change(current, returned, "model", "b");
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0]["currentValue"], json!("b"));
    }
}
