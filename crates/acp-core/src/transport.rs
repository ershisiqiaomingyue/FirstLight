//! ACP 引擎进程传输层:spawn 子进程 + JSON-RPC over stdio 连接。
//!
//! 基于 vendored 官方 SDK(`agent-client-protocol`)的客户端连接 API:
//! 一个引擎进程 = 一条 `Client.v1()` 连接;通知 / 请求处理器在连接层
//! 按 session 路由到各会话事件通道。连接前台 await 关闭信号,
//! 保持进程长活,服务多会话(单连接多路复用,§5.2)。

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use agent_client_protocol::schema::ProtocolVersion;
use agent_client_protocol::v1::schema::{
    CancelNotification, ClientCapabilities, ContentBlock, CreateElicitationRequest,
    CreateElicitationResponse, ElicitationAcceptAction, ElicitationAction, ElicitationContentValue,
    ElicitationMode, ElicitationPropertySchema, ElicitationSchema, ElicitationScope,
    InitializeRequest, InitializeResponse, MultiSelectItems,
    PermissionOptionId, PermissionOptionKind, ReadTextFileRequest, ReadTextFileResponse,
    RequestPermissionOutcome, RequestPermissionRequest, RequestPermissionResponse,
    SelectedPermissionOutcome, SessionNotification, SessionUpdate, TextContent,
    WriteTextFileRequest, WriteTextFileResponse,
};
use agent_client_protocol::v1::ConnectionTo;
use agent_client_protocol::{AcpAgent, AcpAgentConfig, Agent, Client, UntypedMessage};
use tokio::sync::{broadcast, oneshot, RwLock};
use tokio_util::sync::CancellationToken;
use tracing::{debug, info, warn};

use crate::error::{AcpError, AcpResult};
use crate::map::{map_session_update, MappedEvent, StopReasonKind};

/// 会话事件:映射后的 AgentEvent JSON + 旁路信息。
#[derive(Debug, Clone)]
pub enum AcpSessionEvent {
    /// 进入既有事件管线的载荷(`AgentEvent` 序列化形态,session_id = 对话 id)。
    Agent(serde_json::Value),
    /// configOptions 更新(模型选择器数据源)。
    ConfigOptions(Vec<serde_json::Value>),
    /// 当前会话模式更新。
    CurrentMode { id: String },
    /// 引擎声明的斜杠指令清单(输入框 `/` 菜单的数据源)。
    Commands(Vec<serde_json::Value>),
    /// 权限自动应答的审计记录(§7.6 一期不打扰人)。
    PermissionDecided { title: String, allowed: bool },
    /// 引擎要人决定能不能用某个工具(交互档,`PermissionPolicy::Ask`)。
    ///
    /// `request_id` 交回去用 [`EngineShared::respond_permission`] 作答;不答就
    /// 按拒绝收场,回合不会挂死。
    PermissionAsked {
        request_id: String,
        title: String,
        /// 引擎给的入参(工具调用内容),界面用来展示「要执行什么」。
        input: Option<serde_json::Value>,
        /// `[{ optionId, name, kind }]` —— 引擎给的可选项原样透传。
        options: Vec<serde_json::Value>,
    },
    /// 引擎用 elicitation 表单向用户提问。字段只保留单选、多选和是否。
    InquiryAsked {
        request_id: String,
        message: String,
        fields: Vec<serde_json::Value>,
    },
    /// 提问已经作答或超时，界面把弹层收掉。
    InquiryFinished { request_id: String },
    /// 回合结束。`usage` 只在引擎厂商留了痕迹时才有(见 [`crate::usage`])。
    PromptFinished(Result<StopReasonKind, String>),
    /// 本回合用量(与 `agent-core::AgentUsage` 同形的 camelCase JSON)。
    ///
    /// ACP 协议不带 usage,这条是厂商侧转录里读出来的;先于
    /// [`AcpSessionEvent::PromptFinished`] 发出,上层可以把它当成回合的尾巴。
    Usage(serde_json::Value),
    /// 引擎进程 / 会话关闭。
    Closed { reason: String },
}

/// 权限应答策略。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PermissionPolicy {
    /// 只读评审:一律拒绝。
    DenyAll,
    /// 批准第一个「允许」选项(优先 AllowOnce)。
    ApproveFirst,
    /// 问人:把引擎给的可选项交给界面,等用户点(超时按拒绝)。
    Ask,
}

/// 等用户作答的最长时间。超时按拒绝 —— 引擎侧的本轮工具调用失败,但回合继续,
/// 不至于让整个对话停在一个没人看的弹窗上。
const PERMISSION_WAIT: Duration = Duration::from_secs(120);

/// 会话登记前最多暂存多少条通知。
///
/// 正常适配器只会在响应前推一两条(指令清单),给到 64 条足够;
/// 无上限的话,一个一直不提登记会话的引擎能把内存吃光。
const EARLY_NOTIFICATION_LIMIT: usize = 64;

/// 引擎握手信息(initialize 响应的可序列化视图)。
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineInfo {
    pub protocol_version: u32,
    pub agent_name: Option<String>,
    pub agent_version: Option<String>,
    pub supports_load_session: bool,
    /// 是否支持 `session/resume`。
    ///
    /// 和 `load_session` 是两件不同的事:`session/load` 会回放历史(所以客户端要
    /// 能接受重放),`session/resume` 只是把会话装回内存、不回放。DSH 只实现了
    /// 后者 —— 它明确把 `session/load` 报成 `-32601 Method not found`。只看
    /// `loadSession` 会把能续的会话当成不能续。
    pub supports_resume_session: bool,
    pub supports_logout: bool,
    pub auth_methods: Vec<serde_json::Value>,
    pub raw: serde_json::Value,
}

impl EngineInfo {
    /// 能否在进程重启后把某个 ACP session 继续下去(任一种恢复手段都算)。
    pub fn supports_session_restore(&self) -> bool {
        self.supports_load_session || self.supports_resume_session
    }
}

impl EngineInfo {
    /// `raw` 是 initialize 响应的原始 JSON(未经 SDK 类型化往返)。
    ///
    /// 必须传原始 JSON:`schema::AuthMethod` 是 untagged 枚举,`Agent` 变体
    /// 没有任何必填判别字段,所以 `{"type":"env_var",...}` 会被解析成
    /// `AuthMethod::Agent` 并丢掉 `type` / `vars`(见本文件测试)。认证方式的
    /// 三类区别(点一下登录 / 环境变量 / 终端)只存在于线上 JSON 里。
    fn from_response(response: &InitializeResponse, raw: &serde_json::Value) -> Self {
        let auth_methods = raw
            .get("authMethods")
            .and_then(|value| value.as_array())
            .cloned()
            .unwrap_or_else(|| {
                response
                    .auth_methods
                    .iter()
                    .map(|method| serde_json::to_value(method).unwrap_or(serde_json::Value::Null))
                    .collect()
            });
        Self {
            protocol_version: response.protocol_version.to_string().parse().unwrap_or(1),
            agent_name: response.agent_info.as_ref().map(|info| info.name.clone()),
            agent_version: response
                .agent_info
                .as_ref()
                .map(|info| info.version.clone()),
            supports_load_session: response.agent_capabilities.load_session,
            supports_resume_session: response
                .agent_capabilities
                .session_capabilities
                .resume
                .is_some(),
            supports_logout: response.agent_capabilities.auth.logout.is_some(),
            auth_methods,
            raw: raw.clone(),
        }
    }
}

/// 会话注册项:对话归属 + 事件通道 + 策略。
///
/// `key` 是我们侧的对话 id:映射出的 AgentEvent 全部以它为 session_id,
/// 上层(对话 UI / 历史)无须感知 ACP session id。
#[derive(Debug)]
pub struct SessionEntry {
    pub key: String,
    pub events: tokio::sync::broadcast::Sender<AcpSessionEvent>,
    pub permission_policy: PermissionPolicy,
    pub cwd: PathBuf,
    /// 会话首次建立时引擎申报的 configOptions(模型选择器)。
    ///
    /// 复用同一 ACP session 时协议不会再回带一份,缓存下来才能让对话
    /// 切换来回打开时仍有模型清单。
    pub config_options: Vec<serde_json::Value>,
    /// 引擎声明的斜杠指令(`available_commands_update`)。
    ///
    /// 只在会话建立后推一次,而那时前端还没开回合、没人订阅事件,所以
    /// 缓存住这份清单,「刚连上就能用 `/` 菜单」才做得到。
    ///
    /// `None` 与空清单必须分开:前者是「引擎压根没声明」,后者是「声明了但
    /// 现在没有可用指令」,界面上是两种状态。
    pub commands: Option<Vec<serde_json::Value>>,
}

/// 连接层共享状态:会话表 + 连接句柄 + 关闭路径(memoize,§7.7)。
pub struct EngineShared {
    pub engine_id: String,
    /// ACP session id → 注册项。
    pub sessions: RwLock<HashMap<String, SessionEntry>>,
    /// initialize 完成后可用的连接句柄。
    pub connection: RwLock<Option<ConnectionTo<Agent>>>,
    /// 关闭信号(memoized:一次 cancel,后续调用 no-op)。
    pub shutdown: CancellationToken,
    /// 挂起中的权限请求:request_id → 用户选择的通道。
    pending_permissions: RwLock<HashMap<String, oneshot::Sender<String>>>,
    /// 挂起中的提问:request_id → 用户提交的表单；`None` 表示拒绝。
    pending_inquiries: RwLock<HashMap<String, oneshot::Sender<Option<serde_json::Value>>>>,
    /// 会话登记之前就到达的通知。
    ///
    /// 协议不保证 `available_commands_update` 一定排在 `session/new` 响应之后:
    /// 抢在响应前推的适配器,通知到达时本地还没有会话项。这里按 ACP session id
    /// 暂存,`register_session` 登记完立刻按原顺序补投,不能当垃圾丢掉。
    early_notifications: RwLock<HashMap<String, Vec<SessionNotification>>>,
    /// request_id 的序号(引擎级,够用且不重复)。
    permission_seq: AtomicU64,
}

impl EngineShared {
    pub fn new(engine_id: String) -> Arc<Self> {
        Arc::new(Self {
            engine_id,
            sessions: RwLock::new(HashMap::new()),
            connection: RwLock::new(None),
            shutdown: CancellationToken::new(),
            pending_permissions: RwLock::new(HashMap::new()),
            pending_inquiries: RwLock::new(HashMap::new()),
            early_notifications: RwLock::new(HashMap::new()),
            permission_seq: AtomicU64::new(0),
        })
    }

    /// 用户在界面上作答:把选择交给挂起的权限请求。
    ///
    /// 找不到(已经超时或已被自动应答)返回 `false`,界面可以据此提示
    /// 「这个请求已经结束了」。空字符串表示明确拒绝。
    pub async fn respond_permission(&self, request_id: &str, option_id: &str) -> bool {
        let sender = self.pending_permissions.write().await.remove(request_id);
        match sender {
            Some(sender) => sender.send(option_id.to_string()).is_ok(),
            None => false,
        }
    }

    /// 用户回答引擎的提问。`content` 为 `None` 表示拒绝。
    pub async fn respond_inquiry(&self, request_id: &str, content: Option<serde_json::Value>) -> bool {
        let sender = self.pending_inquiries.write().await.remove(request_id);
        match sender {
            Some(sender) => sender.send(content).is_ok(),
            None => false,
        }
    }

    async fn answer_elicitation(
        &self,
        request: CreateElicitationRequest,
        responder: agent_client_protocol::v1::Responder<CreateElicitationResponse>,
    ) -> AcpResult<()> {
        let ElicitationMode::Form(form) = &request.mode else {
            return respond_elicitation(responder, ElicitationAction::Decline);
        };
        let Some(session_id) = elicitation_session_id(&request) else {
            return respond_elicitation(responder, ElicitationAction::Decline);
        };
        let events = {
            let sessions = self.sessions.read().await;
            sessions.get(&session_id).map(|entry| entry.events.clone())
        };
        let Some(events) = events else {
            return respond_elicitation(responder, ElicitationAction::Decline);
        };
        let Some(fields) = inquiry_fields(&form.requested_schema) else {
            return respond_elicitation(responder, ElicitationAction::Decline);
        };
        let request_id = format!(
            "ask-{}-{}",
            self.engine_id,
            self.permission_seq.fetch_add(1, Ordering::Relaxed)
        );
        let (sender, receiver) = oneshot::channel();
        self.pending_inquiries
            .write()
            .await
            .insert(request_id.clone(), sender);
        let _ = events.send(AcpSessionEvent::InquiryAsked {
            request_id: request_id.clone(),
            message: request.message.clone(),
            fields: fields.clone(),
        });
        let answer = tokio::time::timeout(PERMISSION_WAIT, receiver).await;
        self.pending_inquiries.write().await.remove(&request_id);
        let action = match answer {
            Ok(Ok(Some(content))) => match inquiry_content(&fields, &content) {
                Some(content) => ElicitationAction::Accept(ElicitationAcceptAction::new().content(Some(content))),
                None => ElicitationAction::Decline,
            },
            _ => ElicitationAction::Decline,
        };
        let _ = events.send(AcpSessionEvent::InquiryFinished { request_id });
        respond_elicitation(responder, action)
    }

    pub async fn route_notification(&self, notification: SessionNotification) {
        let acp_session = notification.session_id.to_string();
        let (events, key) = {
            let sessions = self.sessions.read().await;
            match sessions.get(&acp_session) {
                Some(entry) => (entry.events.clone(), entry.key.clone()),
                None => {
                    // 还没登记:多半是抢在 `session/new` 响应前推的清单更新。
                    // 暂存,等 `register_session` 补投,别丢。
                    self.hold_early_notification(acp_session, notification)
                        .await;
                    return;
                }
            }
        };
        self.dispatch_mapped(&acp_session, &key, &events, &notification.update)
            .await;
    }

    /// 会话还没登记时暂存一条通知(有上限,超了丢最旧的并留日志)。
    async fn hold_early_notification(&self, acp_session: String, notification: SessionNotification) {
        let mut early = self.early_notifications.write().await;
        let buffer = early.entry(acp_session.clone()).or_default();
        if buffer.len() >= EARLY_NOTIFICATION_LIMIT {
            warn!(
                engine = %self.engine_id,
                session = %acp_session,
                limit = EARLY_NOTIFICATION_LIMIT,
                "too many pre-registration updates; dropping the oldest"
            );
            buffer.remove(0);
        }
        debug!(
            engine = %self.engine_id,
            session = %acp_session,
            buffered = buffer.len(),
            "session not registered yet; buffering update"
        );
        buffer.push(notification);
    }

    /// 登记完成后把暂存的通知按原顺序补投。
    ///
    /// 由 `EngineManager::register_session` 在会话项写入后调用。这里要读会话表,
    /// 所以调用方必须先放开自己的写锁,否则同一把锁重入会卡住。
    pub async fn flush_early_notifications(&self, acp_session_id: &str) {
        let held = {
            let mut early = self.early_notifications.write().await;
            early.remove(acp_session_id)
        };
        let Some(pending) = held else { return };
        debug!(
            engine = %self.engine_id,
            session = %acp_session_id,
            count = pending.len(),
            "flushing pre-registration updates"
        );
        for notification in pending {
            self.route_notification(notification).await;
        }
    }

    /// 把一条已映射的更新落进缓存并推给订阅者。
    async fn dispatch_mapped(
        &self,
        acp_session: &str,
        key: &str,
        events: &broadcast::Sender<AcpSessionEvent>,
        update: &SessionUpdate,
    ) {
        for mapped in map_session_update(key, update) {
            let payload = match &mapped {
                MappedEvent::Agent(value) => AcpSessionEvent::Agent(value.clone()),
                MappedEvent::ConfigOptions(options) => {
                    AcpSessionEvent::ConfigOptions(options.clone())
                }
                MappedEvent::CurrentMode { id } => AcpSessionEvent::CurrentMode { id: id.clone() },
                MappedEvent::Commands(commands) => {
                    // 清单先落进会话缓存:它通常在没有任何订阅者的时候到达
                    // (引擎在 `session/new` 响应之后立刻推),丢给广播就没了。
                    let mut sessions = self.sessions.write().await;
                    if let Some(entry) = sessions.get_mut(acp_session) {
                        // 整份替换:引擎每次推的都是全量清单,空数组即清空。
                        entry.commands = Some(commands.clone());
                    }
                    AcpSessionEvent::Commands(commands.clone())
                }
                MappedEvent::PromptFinished(reason) => {
                    AcpSessionEvent::PromptFinished(Ok(reason.clone()))
                }
            };
            if events.send(payload).is_err() {
                continue; // 尚无订阅者:缓存已经更新过,推送丢掉不影响。
            }
        }
    }

    /// 权限自动应答(§7.6):只读档拒绝;写档批准第一个允许选项。
    async fn answer_permission(
        &self,
        request: RequestPermissionRequest,
        responder: agent_client_protocol::v1::Responder<RequestPermissionResponse>,
    ) -> AcpResult<()> {
        let session_id = request.session_id.to_string();
        let (policy, events) = {
            let sessions = self.sessions.read().await;
            match sessions.get(&session_id) {
                Some(entry) => (Some(entry.permission_policy), Some(entry.events.clone())),
                None => (None, None),
            }
        };
        // 交互档:把引擎给的可选项交给界面,等用户点。超时或界面没回应就按
        // 拒绝收场 —— 引擎侧这一轮工具调用失败,但回合能继续。
        if matches!(policy, Some(PermissionPolicy::Ask)) {
            if let Some(events) = &events {
                let request_id = format!(
                    "{}-{}",
                    self.engine_id,
                    self.permission_seq.fetch_add(1, Ordering::Relaxed)
                );
                let title = request.tool_call.fields.title.clone().unwrap_or_default();
                let options: Vec<serde_json::Value> = request
                    .options
                    .iter()
                    .map(|option| {
                        serde_json::json!({
                            "optionId": option.option_id.to_string(),
                            "name": option.name,
                            "kind": serde_json::to_value(&option.kind).unwrap_or(serde_json::Value::Null),
                        })
                    })
                    .collect();
                let (sender, receiver) = oneshot::channel();
                self.pending_permissions
                    .write()
                    .await
                    .insert(request_id.clone(), sender);
                let _ = events.send(AcpSessionEvent::PermissionAsked {
                    request_id: request_id.clone(),
                    title: title.clone(),
                    input: request.tool_call.fields.raw_input.clone(),
                    options,
                });
                let answer = tokio::time::timeout(PERMISSION_WAIT, receiver).await;
                self.pending_permissions.write().await.remove(&request_id);
                let chosen = match answer {
                    Ok(Ok(option_id)) if !option_id.is_empty() => Some(option_id),
                    _ => None,
                };
                let allowed = chosen.as_ref().is_some_and(|id| {
                    request.options.iter().any(|option| {
                        option.option_id.to_string() == *id
                            && matches!(
                                option.kind,
                                PermissionOptionKind::AllowOnce | PermissionOptionKind::AllowAlways
                            )
                    })
                });
                let outcome = match chosen {
                    Some(option_id) => RequestPermissionOutcome::Selected(
                        SelectedPermissionOutcome::new(PermissionOptionId::new(option_id)),
                    ),
                    None => RequestPermissionOutcome::Cancelled,
                };
                let _ = events.send(AcpSessionEvent::PermissionDecided { title, allowed });
                return responder
                    .respond(RequestPermissionResponse::new(outcome))
                    .map_err(|error| AcpError::Rpc {
                        method: "session/request_permission".into(),
                        message: error.to_string(),
                    });
            }
        }
        let allow = matches!(policy, Some(PermissionPolicy::ApproveFirst));
        let option_id = if allow {
            request.options.iter().find_map(|option| {
                matches!(
                    option.kind,
                    PermissionOptionKind::AllowOnce | PermissionOptionKind::AllowAlways
                )
                .then(|| option.option_id.clone())
            })
        } else {
            None
        };
        let allowed = option_id.is_some();
        let title = request.tool_call.fields.title.clone().unwrap_or_default();
        let outcome = match option_id {
            Some(option_id) => {
                RequestPermissionOutcome::Selected(SelectedPermissionOutcome::new(option_id))
            }
            None => RequestPermissionOutcome::Cancelled,
        };
        if let Some(events) = events {
            let _ = events.send(AcpSessionEvent::PermissionDecided { title, allowed });
        }
        responder
            .respond(RequestPermissionResponse::new(outcome))
            .map_err(|error| AcpError::Rpc {
                method: "session/request_permission".into(),
                message: error.to_string(),
            })
    }
}

/// 已启动的引擎连接句柄。
pub struct EngineHandle {
    pub engine_id: String,
    pub info: EngineInfo,
    pub shared: Arc<EngineShared>,
}

/// 启动引擎进程并完成 `initialize` 握手。
///
/// 返回 (握手结果接收端, 共享状态, 连接任务)。任务随连接生灭:连接结束
/// (进程退出 / 关闭信号)后任务完成,负责把所有会话标记为 Closed。
pub(crate) async fn spawn_engine(
    profile: &crate::profile::EngineProfile,
) -> AcpResult<(
    oneshot::Receiver<AcpResult<EngineInfo>>,
    Arc<EngineShared>,
    tokio::task::JoinHandle<()>,
)> {
    let (program, args) = crate::profile::resolve_launch(profile)?;
    let mut config = AcpAgentConfig::new(program.clone());
    for arg in &args {
        config = config.arg(arg.clone());
    }
    for (key, value) in &profile.env {
        if value.is_empty() {
            continue; // 预设里的空 env 表示「沿用引擎自身配置」。
        }
        config = config.env(key.clone(), value.clone());
    }
    for (key, value) in os_core::network::child_proxy_environment() {
        config = config.env(key, value);
    }
    let engine_id = profile.id.clone();
    let agent = AcpAgent::new(config).with_debug(move |line, direction| {
        tracing::trace!(engine = %engine_id, ?direction, "acp line: {line}");
    });

    let shared = EngineShared::new(profile.id.clone());
    let (ready_tx, ready_rx) = oneshot::channel();
    // 投递端留在闭包外的槽里:`connect_with` 失败(spawn 失败 / initialize 被拒)
    // 时闭包可能根本没跑完,槽里的投递端就还在——由连接结束时统一把真实原因
    // 回传,避免上层只看到「启动超时」而把「没装 / 起不来」说成「超时」。
    let ready_slot = Arc::new(tokio::sync::Mutex::new(Some(ready_tx)));
    let handshake_slot = ready_slot.clone();

    let notification_shared = shared.clone();
    let permission_shared = shared.clone();
    let read_fs_shared = shared.clone();
    let write_fs_shared = shared.clone();
    let foreground_shared = shared.clone();

    let elicitation_shared = shared.clone();
    let settle_shared = shared.clone();
    let task = tokio::spawn(async move {
        let result = Client
            .v1()
            .on_receive_notification(
                async move |notification: SessionNotification, _cx| {
                    notification_shared.route_notification(notification).await;
                    Ok(())
                },
                agent_client_protocol::on_receive_notification!(),
            )
            .on_receive_request(
                async move |request: RequestPermissionRequest,
                            responder,
                            _connection: ConnectionTo<Agent>| {
                    if let Err(error) = permission_shared
                        .answer_permission(request, responder)
                        .await
                    {
                        warn!(%error, "failed to answer permission request");
                        return Err(agent_client_protocol::Error::internal_error()
                            .data(error.to_string()));
                    }
                    Ok(())
                },
                agent_client_protocol::on_receive_request!(),
            )
            .on_receive_request(
                async move |request: CreateElicitationRequest,
                            responder,
                            _connection: ConnectionTo<Agent>| {
                    if let Err(error) = elicitation_shared.answer_elicitation(request, responder).await {
                        warn!(%error, "failed to answer elicitation");
                        return Err(agent_client_protocol::Error::internal_error()
                            .data(error.to_string()));
                    }
                    Ok(())
                },
                agent_client_protocol::on_receive_request!(),
            )
            .on_receive_request(
                async move |request: ReadTextFileRequest,
                            responder,
                            _connection: ConnectionTo<Agent>| {
                    match serve_read_text_file(&read_fs_shared, &request).await {
                        Ok(content) => {
                            responder
                                .respond(ReadTextFileResponse::new(content))
                                .map_err(|error| {
                                    agent_client_protocol::Error::internal_error()
                                        .data(error.to_string())
                                })?;
                        }
                        Err(error) => {
                            return Err(agent_client_protocol::Error::internal_error()
                                .data(error.to_string()));
                        }
                    }
                    Ok(())
                },
                agent_client_protocol::on_receive_request!(),
            )
            .on_receive_request(
                async move |request: WriteTextFileRequest,
                            responder,
                            _connection: ConnectionTo<Agent>| {
                    match serve_write_text_file(&write_fs_shared, &request).await {
                        Ok(()) => {
                            responder
                                .respond(WriteTextFileResponse::new())
                                .map_err(|error| {
                                    agent_client_protocol::Error::internal_error()
                                        .data(error.to_string())
                                })?;
                        }
                        Err(error) => {
                            return Err(agent_client_protocol::Error::internal_error()
                                .data(error.to_string()));
                        }
                    }
                    Ok(())
                },
                agent_client_protocol::on_receive_request!(),
            )
            .connect_with(agent, async move |connection: ConnectionTo<Agent>| {
                // initialize 握手(协议 v1)。请求走 untyped 通道:
                // 我们需要响应的原始 JSON(见 `EngineInfo::from_response`)。
                let mut request = InitializeRequest::new(ProtocolVersion::V1);
                let mut capabilities = ClientCapabilities::default();
                capabilities.fs.read_text_file = true;
                capabilities.fs.write_text_file = true;
                request.client_capabilities = capabilities;
                let params = serde_json::to_value(&request).map_err(|error| {
                    agent_client_protocol::Error::internal_error()
                        .data(format!("initialize params: {error}"))
                })?;
                let untyped = UntypedMessage::new("initialize", params).map_err(|error| {
                    agent_client_protocol::Error::internal_error()
                        .data(format!("initialize message: {error}"))
                })?;
                let raw = connection
                    .send_request(untyped)
                    .block_task()
                    .await
                    .map_err(|error| {
                        agent_client_protocol::Error::internal_error()
                            .data(format!("initialize failed: {error}"))
                    })?;
                let response: InitializeResponse =
                    serde_json::from_value(raw.clone()).map_err(|error| {
                        agent_client_protocol::Error::internal_error()
                            .data(format!("initialize response: {error}"))
                    })?;
                let info = EngineInfo::from_response(&response, &raw);
                info!(engine = %foreground_shared.engine_id, name = ?info.agent_name, "ACP initialize ok");
                *foreground_shared.connection.write().await = Some(connection);
                if let Some(ready) = handshake_slot.lock().await.take() {
                    let _ = ready.send(Ok(info));
                }
                // 保持连接长活,直到显式关闭。
                foreground_shared.shutdown.cancelled().await;
                debug!(engine = %foreground_shared.engine_id, "ACP connection shutting down");
                Ok(())
            })
            .await;

        // 连接结束(优雅关闭 / 进程退出 / 传输错误):结算所有会话(§7.7)。
        let reason = match &result {
            Ok(()) => "connection closed".to_string(),
            Err(error) => format!("connection error: {error}"),
        };
        // 还没交付握手结果:把真实原因回传,别让上层只看到超时。
        if let Some(ready) = ready_slot.lock().await.take() {
            let detail = match &result {
                Ok(()) => "引擎在完成 initialize 握手前就退出了(常见原因:程序在 PATH 上找不到,或该 CLI 不支持 ACP 协议)".to_string(),
                Err(error) => format!("{error}"),
            };
            let _ = ready.send(Err(AcpError::Initialize(detail)));
        }
        if let Err(error) = &result {
            warn!(engine = %settle_shared.engine_id, %error, "ACP engine connection ended with error");
        } else {
            info!(engine = %settle_shared.engine_id, "ACP engine connection closed");
        }
        settle_shared.shutdown.cancel();
        // 连接没了,暂存的通知也不会有人来登记会话了,一起清掉。
        settle_shared.early_notifications.write().await.clear();
        let mut sessions = settle_shared.sessions.write().await;
        for (_, entry) in sessions.drain() {
            let _ = entry.events.send(AcpSessionEvent::Closed {
                reason: reason.clone(),
            });
        }
    });

    // 等待握手结果。spawn 失败 / initialize 失败都已由连接任务写进 ready_rx;
    // 只有真的没动静才算超时。
    //
    // 超时按启动方式分档:`npx -y <包>` 第一次会先下载包(几十 MB),30s 不够;
    // 本地已装好的 CLI 则不该等太久 —— 等太久只会把「不是 ACP 引擎」说成「卡住」。
    let via_npx = profile
        .program
        .trim()
        .eq_ignore_ascii_case(crate::profile::NPX_PROGRAM);
    // 档案写了就用档案的(慢网络想放宽时改这里),否则按启动方式取默认。
    let startup_timeout = match profile.startup_timeout_secs {
        Some(secs) => std::time::Duration::from_secs(secs.max(1)),
        None if via_npx => std::time::Duration::from_secs(180),
        None => std::time::Duration::from_secs(30),
    };
    let timeout_secs = startup_timeout.as_secs();
    let info = match tokio::time::timeout(startup_timeout, ready_rx).await {
        Ok(Ok(result)) => result?,
        Ok(Err(_)) => {
            shared.shutdown.cancel();
            return Err(AcpError::Initialize(format!(
                "引擎 {program} 的连接任务提前结束,未能完成 initialize 握手"
            )));
        }
        Err(_) => {
            shared.shutdown.cancel();
            // 超时意味着连接任务还卡在 `connect_with` 里等引擎回话,`shutdown`
            // 取消传不进去(闭包里那句 `shutdown.cancelled().await` 还没轮到)。
            // 必须 abort 掉任务,让连接被 drop:ACP crate 在 drop 活动连接时会立即
            // 杀掉子进程(见 agent-client-protocol 的 `AcpAgent` Shutdown 一节)。
            // 否则每次超时都在本机留下一个仍占着 stdio 的引擎进程,重试几次就攒
            // 出一串孤儿,还得手工去任务管理器里收拾。
            // abort 只是登记取消,任务要等运行时下一次调度才被 drop;这里把句柄
            // await 掉,保证返回错误的那一刻子进程已经收干净(测试里进程还在,
            // 就是这半步没等的缘故)。
            task.abort();
            let _ = task.await;
            let hint = if via_npx {
                "npx 首次运行需要下载包(可能几十 MB),网络慢时会超时;建议先全局安装对应 CLI"
            } else {
                "可能不是 ACP 引擎,或启动时卡在交互提示"
            };
            return Err(AcpError::Initialize(format!(
                "引擎 {program} 未在 {timeout_secs}s 内完成 initialize 握手({hint})"
            )));
        }
    };
    Ok((
        {
            let (tx, rx) = oneshot::channel();
            let _ = tx.send(Ok(info.clone()));
            rx
        },
        shared,
        task,
    ))
}

/// `fs/read_text_file`:路径必须落在会话工作区内(每会话一个写根,§5.2)。
async fn serve_read_text_file(
    shared: &EngineShared,
    request: &ReadTextFileRequest,
) -> AcpResult<String> {
    let root = {
        let sessions = shared.sessions.read().await;
        let entry = sessions
            .get(&request.session_id.to_string())
            .ok_or_else(|| AcpError::SessionNotFound(request.session_id.to_string()))?;
        entry.cwd.clone()
    };
    let path = resolve_session_path(&root, &request.path)?;
    let bytes = tokio::fs::read(&path)
        .await
        .map_err(|error| AcpError::Rpc {
            method: "fs/read_text_file".into(),
            message: format!("{}: {error}", path.display()),
        })?;
    let content = String::from_utf8_lossy(&bytes).into_owned();
    if let Some(line) = request.line {
        let start = line.saturating_sub(1) as usize;
        let lines: Vec<&str> = content.lines().collect();
        let end = match request.limit {
            Some(limit) => (start + limit as usize).min(lines.len()),
            None => lines.len(),
        };
        if start >= lines.len() {
            return Ok(String::new());
        }
        return Ok(lines[start..end].join("\n"));
    }
    Ok(content)
}

/// `fs/write_text_file`:路径必须落在会话工作区内。
async fn serve_write_text_file(
    shared: &EngineShared,
    request: &WriteTextFileRequest,
) -> AcpResult<()> {
    let root = {
        let sessions = shared.sessions.read().await;
        let entry = sessions
            .get(&request.session_id.to_string())
            .ok_or_else(|| AcpError::SessionNotFound(request.session_id.to_string()))?;
        entry.cwd.clone()
    };
    let path = resolve_session_path(&root, &request.path)?;
    if let Some(parent) = path.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|error| AcpError::Rpc {
                method: "fs/write_text_file".into(),
                message: error.to_string(),
            })?;
    }
    tokio::fs::write(&path, request.content.as_bytes())
        .await
        .map_err(|error| AcpError::Rpc {
            method: "fs/write_text_file".into(),
            message: format!("{}: {error}", path.display()),
        })
}

/// 解析会话内相对/绝对路径,拒绝越出工作区根。
pub(crate) fn resolve_session_path(root: &Path, path: &Path) -> AcpResult<PathBuf> {
    if path.is_relative() {
        return Ok(root.join(path));
    }
    if path.starts_with(root) {
        return Ok(path.to_path_buf());
    }
    // 绝对路径但不在根内:前置拒绝并给出原因(§5.4)。
    Err(AcpError::PathEscape {
        path: path.to_path_buf(),
        root: root.to_path_buf(),
    })
}

/// 组装文本 prompt。
pub(crate) fn prompt_blocks(text: String) -> Vec<ContentBlock> {
    vec![ContentBlock::Text(TextContent::new(text))]
}

/// 发送会话取消通知。
pub(crate) fn cancel_notification(session_id: &str) -> CancelNotification {
    CancelNotification::new(session_id.to_string())
}

#[allow(dead_code)]
fn _assert_send_sync() {
    fn assert<T: Send + Sync>() {}
    assert::<EngineShared>();
}

fn respond_elicitation(
    responder: agent_client_protocol::v1::Responder<CreateElicitationResponse>,
    action: ElicitationAction,
) -> AcpResult<()> {
    responder
        .respond(CreateElicitationResponse::new(action))
        .map_err(|error| AcpError::Rpc {
            method: "elicitation/create".into(),
            message: error.to_string(),
        })
}

fn elicitation_session_id(request: &CreateElicitationRequest) -> Option<String> {
    match request.scope() {
        ElicitationScope::Session(scope) => Some(scope.session_id.to_string()),
        _ => None,
    }
}

fn inquiry_fields(schema: &ElicitationSchema) -> Option<Vec<serde_json::Value>> {
    let mut fields = Vec::new();
    for (name, property) in &schema.properties {
        match inquiry_field(name, property) {
            Some(field) => fields.push(field),
            None if schema.required.as_ref().is_some_and(|names| names.iter().any(|item| item == name)) => {
                return None;
            }
            None => {}
        }
    }
    if fields.is_empty() { None } else { Some(fields) }
}

fn inquiry_field(name: &str, property: &ElicitationPropertySchema) -> Option<serde_json::Value> {
    match property {
        ElicitationPropertySchema::String(schema) => {
            let options = if let Some(one_of) = &schema.one_of {
                one_of.iter().map(|option| serde_json::json!({
                    "value": option.value, "label": option.title, "detail": option.description,
                })).collect::<Vec<_>>()
            } else {
                schema.enum_values.as_ref()?.iter().map(|value| serde_json::json!({
                    "value": value, "label": value,
                })).collect()
            };
            if options.is_empty() { return None; }
            Some(serde_json::json!({
                "id": name,
                "label": schema.title.clone().unwrap_or_else(|| name.to_string()),
                "detail": schema.description,
                "mode": "single",
                "options": options,
            }))
        }
        ElicitationPropertySchema::Array(schema) => {
            let options = match &schema.items {
                MultiSelectItems::String(items) => items.values.iter().map(|value| serde_json::json!({
                    "value": value, "label": value,
                })).collect::<Vec<_>>(),
                MultiSelectItems::Titled(items) => items.options.iter().map(|option| serde_json::json!({
                    "value": option.value, "label": option.title, "detail": option.description,
                })).collect(),
                MultiSelectItems::Other(_) | _ => return None,
            };
            if options.is_empty() { return None; }
            Some(serde_json::json!({
                "id": name,
                "label": schema.title.clone().unwrap_or_else(|| name.to_string()),
                "detail": schema.description,
                "mode": "multiple",
                "min": schema.min_items.unwrap_or(0),
                "max": schema.max_items,
                "options": options,
            }))
        }
        ElicitationPropertySchema::Boolean(schema) => Some(serde_json::json!({
            "id": name,
            "label": schema.title.clone().unwrap_or_else(|| name.to_string()),
            "detail": schema.description,
            "mode": "boolean",
            "options": [
                { "value": "true", "label": "是" },
                { "value": "false", "label": "否" },
            ],
        })),
        _ => None,
    }
}

fn inquiry_content(
    fields: &[serde_json::Value],
    content: &serde_json::Value,
) -> Option<BTreeMap<String, ElicitationContentValue>> {
    let object = content.as_object()?;
    let mut out = BTreeMap::new();
    for field in fields {
        let id = field.get("id")?.as_str()?;
        let mode = field.get("mode")?.as_str()?;
        let allowed: Vec<&str> = field.get("options")?.as_array()?.iter()
            .filter_map(|option| option.get("value").and_then(|value| value.as_str()))
            .collect();
        let value = object.get(id)?;
        let converted = match mode {
            "single" => {
                let text = value.as_str()?;
                if !allowed.iter().any(|item| *item == text) { return None; }
                ElicitationContentValue::String(text.to_string())
            }
            "boolean" => ElicitationContentValue::Boolean(value.as_str()? == "true"),
            "multiple" => {
                let mut chosen = Vec::new();
                for item in value.as_array()? {
                    let text = item.as_str()?;
                    if !allowed.iter().any(|option| *option == text) { return None; }
                    chosen.push(text.to_string());
                }
                let min = field.get("min").and_then(|value| value.as_u64()).unwrap_or(0);
                let max = field.get("max").and_then(|value| value.as_u64());
                if (chosen.len() as u64) < min || max.is_some_and(|limit| chosen.len() as u64 > limit) {
                    return None;
                }
                ElicitationContentValue::StringArray(chosen)
            }
            _ => return None,
        };
        out.insert(id.to_string(), converted);
    }
    Some(out)
}

#[cfg(test)]
mod auth_method_json_tests {
    use agent_client_protocol::v1::schema::AuthMethod;

    /// 回归锚点:SDK 的类型化往返会丢掉认证方式的判别字段。
    ///
    /// `schema::AuthMethod` 是 untagged 枚举,`Agent` 变体没有必填判别字段,
    /// 于是 `{"type":"env_var",...}` 被解析成 `AuthMethod::Agent`,`type` 与
    /// `vars` 都没了(`terminal` 变体自带 `type` 常量,所以那个反而保住了)。
    /// 这正是 initialize 走 untyped 通道、`EngineInfo` 只认原始 JSON 的原因。
    ///
    /// 如果这条断言将来失败,说明 SDK 修好了,可以改回 typed initialize。
    #[test]
    fn sdk_loses_env_var_discriminator() {
        let wire = serde_json::json!([
            {
                "id": "codex-api-key",
                "name": "Use CODEX_API_KEY",
                "description": "Set the env var",
                "type": "env_var",
                "vars": [{ "name": "CODEX_API_KEY" }]
            },
            { "id": "chatgpt", "name": "Login with ChatGPT" }
        ]);
        let methods: Vec<AuthMethod> = serde_json::from_value(wire).expect("解析线上 authMethods");
        let back = serde_json::to_value(&methods).expect("序列化 authMethods");
        assert!(
            back[0].get("type").is_none(),
            "env_var 的判别字段居然保住了:{back}"
        );
        assert!(
            back[0].get("vars").is_none(),
            "env_var 的 vars 居然保住了:{back}"
        );
        assert_eq!(back[1]["name"], "Login with ChatGPT");
    }
}
