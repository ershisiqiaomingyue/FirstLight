//! 引擎接入层：把 `crates/acp-core` 的 `EngineManager` 包成 FirstLight 用的形状。
//!
//! 这一层只管「引擎进程 / 会话 / 事件通道」，不碰界面状态 —— `lib.rs` 负责把 ACP
//! 事件翻译成会话快照再广播给前端。协议细节（initialize、session/new、
//! configOptions、权限请求）都在 `acp-core` 里实现，这里不再写第二遍。

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use acp_core::{
    builtin_presets, AcpError, AcpResult, AcpSessionEvent, EngineInfo, EngineManager, EngineStore,
    PermissionPolicy, SessionView,
};
use serde_json::Value;
use tokio::sync::broadcast;

/// 目录里的智能体 id（`claude`）和 `acp-core` 的入口档案 id（`claude-acp`）不是一套。
///
/// 对话页说的是「哪个智能体」，起进程要的是「哪个 ACP 入口」，换算是 `agent-catalog`
/// 自己的事（目录里每条都写了 `integration.preset`），所以只在这里换一次，别让上层
/// 各调用点各猜一遍 —— 猜错的表现就是「引擎档案不存在: claude」。
pub(crate) fn preset_id(engine_id: &str) -> AcpResult<&'static str> {
    let entry = agent_catalog::find(engine_id)
        .ok_or_else(|| AcpError::ProfileNotFound(engine_id.to_string()))?;
    entry.integration.preset().ok_or_else(|| {
        AcpError::UnsupportedCapability(format!("{} 只有命令行，不能在对话页发消息", entry.label))
    })
}

/// 这次启动该跑哪个程序。
///
/// FirstLight 没有终端面板，所以「命令行」不是另一个界面，而是**另一份可执行文件**：
/// 用它自己装在本机的那套起会话。`acp-core` 在本机找不到入口时会退回 `npx -y` 临时下一份
/// 来跑 —— 那是内置对话的「免装运行」兜底，不该混进用户明确选的命令行分支。所以这里按
/// 选择给出程序：内置对话用预设写的那个名字（解析交给 `acp-core`），命令行只认本机已经
/// 装好的那份绝对路径，找不到就明确拒绝，不偷偷改成临时下载。
pub(crate) fn launch_program(
    engine_id: &str,
    preset: &str,
    surface: agent_catalog::Surface,
) -> AcpResult<String> {
    let Some(entry) = acp_core::preset_by_id(preset) else {
        return Err(AcpError::ProfileNotFound(preset.to_string()));
    };
    match surface {
        agent_catalog::Surface::Chat => Ok(entry.profile.program),
        agent_catalog::Surface::Cli => {
            let program = entry.resolve_entry().map_err(|_| {
                AcpError::UnsupportedCapability(format!(
                    "{}：本机还没装命令行，先装上再用它起会话",
                    agent_catalog::find(engine_id).map_or(engine_id, |found| found.label)
                ))
            })?;
            Ok(program.to_string_lossy().into_owned())
        }
    }
}

/// 供 Debug 展示本次对话实际会使用的 ACP 启动入口。
pub(crate) struct LaunchDiagnostic {
    pub program: String,
    pub args: Vec<String>,
    pub source: &'static str,
    pub version: Option<String>,
}

pub(crate) fn launch_diagnostic(engine_id: &str, preset_id: &str) -> AcpResult<LaunchDiagnostic> {
    let preset = acp_core::preset_by_id(preset_id)
        .ok_or_else(|| AcpError::ProfileNotFound(preset_id.to_string()))?;
    let mut profile = preset.profile.clone();
    profile.program = launch_program(engine_id, preset_id, agent_catalog::Surface::Chat)?;
    let fallback = acp_core::launch_fallback(&profile);
    let profile = fallback.as_ref().unwrap_or(&profile);
    let (program, args) = acp_core::resolve_launch(profile)?;
    let (source, version) = if fallback.is_some() {
        (
            "固定版本 npx 回退",
            package_version(preset.npx_package, Some(&PathBuf::from(&program))),
        )
    } else {
        let version = preset.npx_package.and_then(|package| {
            let (name, _) = split_package_version(package);
            acp_core::npm::find(name, Some(Path::new(&program))).map(|installed| installed.version)
        });
        ("本机 ACP 入口", version)
    };
    Ok(LaunchDiagnostic {
        program,
        args,
        source,
        version,
    })
}

fn package_version(package: Option<&str>, program: Option<&Path>) -> Option<String> {
    let (name, pinned) = split_package_version(package?);
    acp_core::npm::find(name, program)
        .map(|installed| installed.version)
        .or_else(|| pinned.map(str::to_string))
}

fn split_package_version(package: &str) -> (&str, Option<&str>) {
    let Some(at) = package.rfind('@') else {
        return (package, None);
    };
    if at == 0 || package[..at].rfind('/').is_some_and(|slash| slash > at) {
        return (package, None);
    }
    (&package[..at], Some(&package[at + 1..]))
}

fn same_program(left: &str, right: &str) -> bool {
    fn normalized(program: &str) -> Option<PathBuf> {
        let path = acp_core::resolve_program(program).ok()?;
        Some(path.canonicalize().unwrap_or(path))
    }
    let (Some(left), Some(right)) = (normalized(left), normalized(right)) else {
        return false;
    };
    #[cfg(windows)]
    {
        left.to_string_lossy()
            .eq_ignore_ascii_case(&right.to_string_lossy())
    }
    #[cfg(not(windows))]
    {
        left == right
    }
}
/// 把「用户上次的选择」按引擎自己声明的顺序排成待下发的 `(option id, 取值)`。
///
/// 顺序不是随便排的：有的引擎换模式会把模型重置回默认档，先切模式再切模型才不会被
/// 覆盖；而 `session/new` 回的 `configOptions` 顺序正是引擎推荐的顺序。认不出的选项
/// 一律丢掉 —— 引擎这版没这个档位，硬发过去只会拿到一个报错。
pub fn ordered_prefs(
    options: &[Value],
    prefs: &std::collections::HashMap<String, String>,
) -> Vec<(String, String)> {
    options
        .iter()
        .filter_map(|option| {
            let id = option.get("id").and_then(|value| value.as_str())?;
            let value = prefs.get(id)?;
            Some((id.to_string(), value.clone()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{ordered_prefs, preset_id};
    use serde_json::json;
    use std::collections::HashMap;

    fn options() -> Vec<serde_json::Value> {
        vec![
            json!({ "id": "model", "category": "model" }),
            json!({ "id": "reasoning_effort", "category": "thought_level" }),
            json!({ "id": "mode", "category": "mode" }),
        ]
    }

    #[test]
    fn prefs_follow_the_engine_order_not_the_map_order() {
        let prefs = HashMap::from([
            ("mode".to_string(), "plan".to_string()),
            ("model".to_string(), "opus".to_string()),
        ]);
        assert_eq!(
            ordered_prefs(&options(), &prefs),
            vec![
                ("model".to_string(), "opus".to_string()),
                ("mode".to_string(), "plan".to_string()),
            ]
        );
    }

    #[test]
    fn prefs_the_engine_does_not_offer_are_dropped() {
        let prefs = HashMap::from([
            ("fastMode".to_string(), "on".to_string()),
            ("reasoning_effort".to_string(), "high".to_string()),
        ]);
        assert_eq!(
            ordered_prefs(&options(), &prefs),
            vec![("reasoning_effort".to_string(), "high".to_string())]
        );
    }

    #[test]
    fn the_chat_surface_leaves_the_preset_program_alone() {
        // 内置对话交给 `acp-core` 自己解析：本机装了就用本机的，没有才 `npx -y` 免装运行。
        assert_eq!(
            super::launch_program("claude", "claude-acp", agent_catalog::Surface::Chat)
                .expect("claude-acp 是内置预设"),
            "claude-agent-acp"
        );
    }

    #[test]
    fn the_cli_surface_only_accepts_a_program_that_is_already_installed() {
        // 命令行分支不许退回 `npx -y`：要么是本机真实存在的绝对路径，要么就说清没装。
        match super::launch_program("claude", "claude-acp", agent_catalog::Surface::Cli) {
            Ok(program) => assert!(
                std::path::Path::new(&program).is_absolute(),
                "命令行分支必须是本机已装的绝对路径，实际是 {program}"
            ),
            Err(acp_core::AcpError::UnsupportedCapability(message)) => assert!(
                message.contains("命令行"),
                "拒绝理由要说清是命令行没装：{message}"
            ),
            Err(other) => panic!("意外的失败：{other}"),
        }
    }

    #[test]
    fn an_unknown_preset_has_no_launch_program_to_guess() {
        assert!(matches!(
            super::launch_program("claude", "no-such-preset", agent_catalog::Surface::Chat),
            Err(acp_core::AcpError::ProfileNotFound(_))
        ));
    }
    #[test]
    fn an_empty_pref_set_sends_nothing() {
        assert!(ordered_prefs(&options(), &HashMap::new()).is_empty());
    }

    #[test]
    fn catalog_ids_map_to_the_acp_preset_that_can_actually_be_launched() {
        assert_eq!(preset_id("claude").unwrap(), "claude-acp");
        assert_eq!(preset_id("codex").unwrap(), "codex-acp");
        // 自家引擎没有适配层，目录 id 和预设 id 同名。
        assert_eq!(preset_id("dsh").unwrap(), "dsh");
    }

    #[test]
    fn catalog_entries_without_an_acp_entry_are_rejected_instead_of_guessed() {
        assert!(preset_id("grok").is_err());
        assert!(preset_id("no-such-agent").is_err());
    }
}

/// 打开一次会话的结果。
pub struct Opened {
    /// 对端信息（协议版本、名字、支持哪些恢复方式）。
    pub info: EngineInfo,
    /// 会话视图（ACP session id、configOptions）。
    pub view: SessionView,
    /// 这一会话的事件流。调用方负责起泵把它读干净，否则通道会被填满。
    pub events: broadcast::Receiver<AcpSessionEvent>,
}

/// 临时探针会话：单独一个 `EngineManager` + 临时存档文件，读完就整份关掉。
///
/// 只用于「重新读一遍智能体选项」：那件事要的就是一个没被当前对话改过的干净进程。
/// 指令清单不走这条路 —— 清单要从这条对话自己的会话里读。
struct Probe {
    manager: EngineManager,
    preset: String,
    key: String,
    store_path: PathBuf,
}

impl Probe {
    async fn finish(self) {
        self.manager.close_session(&self.preset, &self.key).await;
        self.manager.shutdown_all().await;
        let _ = std::fs::remove_file(&self.store_path);
    }
}

/// 所有引擎共用的一个管理入口（内部按 engine id 分桶）。
pub struct AgentBackend {
    manager: EngineManager,
    store_path: PathBuf,
    /// 当前 DeepSeek 进程启动时用的权限。空表示进程还没由这次启动记录，按官方默认档比较。
    dsh_running_permission: std::sync::Mutex<Option<String>>,
}

impl AgentBackend {
    pub fn dsh_has_live_jobs(&self) -> bool {
        crate::dsh_observer::has_live_jobs(&self.store_path)
    }

    /// `store_path` 是引擎配置落盘的位置，放用户 appdata，不写安装目录。
    pub fn new(store_path: PathBuf) -> Result<Self, String> {
        let overlay_path = crate::dsh_models::overlay_path(&store_path);
        let overlay = crate::dsh_models::sync_overlay(&store_path)?;
        let store = EngineStore::new(&store_path);
        let mut saved = store.load().map_err(|error| error.to_string())?;
        let saved_index = saved.iter().position(|profile| profile.id == "dsh");
        let mut profile = saved_index
            .and_then(|index| saved.get(index).cloned())
            .or_else(|| {
                builtin_presets()
                    .into_iter()
                    .find(|preset| preset.profile.id == "dsh")
                    .map(|preset| preset.profile)
            });
        if let Some(profile) = profile.as_mut() {
            let previous_args = profile.args.clone();
            let previous_env = profile.env.clone();
            crate::dsh_models::apply_overlay_arg(
                &mut profile.args,
                overlay.as_deref(),
                &overlay_path,
            );
            crate::dsh_observer::configure(profile, &store_path)?;
            if profile.args != previous_args || profile.env != previous_env || saved_index.is_none()
            {
                if let Some(index) = saved_index {
                    saved[index] = profile.clone();
                } else {
                    saved.push(profile.clone());
                }
                store.save(&saved).map_err(|error| error.to_string())?;
            }
        }
        Ok(Self {
            manager: EngineManager::new(store),
            store_path,
            dsh_running_permission: std::sync::Mutex::new(None),
        })
    }

    /// 官方 ACP 不接收权限档。把选择写进 `DSH_PERMISSION_MODE`，需要时关掉已启动的进程。
    ///
    /// 返回是否已经关掉进程。调用方要把 DeepSeek 会话标成未连接，下一条消息才会重新拉起。
    pub async fn align_dsh_permission(&self, mode: &str, restart: bool) -> Result<bool, String> {
        let preset = preset_id("dsh").map_err(|error| error.to_string())?;
        let mut profile = self
            .manager
            .profile(preset)
            .await
            .map_err(|error| error.to_string())?;
        if profile.env.get("DSH_PERMISSION_MODE").map(String::as_str) != Some(mode) {
            profile
                .env
                .insert("DSH_PERMISSION_MODE".into(), mode.to_string());
            self.manager
                .upsert_profile(profile)
                .await
                .map_err(|error| error.to_string())?;
        }
        if !restart {
            return Ok(false);
        }
        self.manager.shutdown_engine(preset).await;
        self.dsh_running_permission
            .lock()
            .expect("dsh permission")
            .take();
        Ok(true)
    }

    pub async fn dsh_permission_restart_required(&self, mode: &str) -> bool {
        if self.manager.connected_info("dsh").await.is_none() {
            return false;
        }
        let running = self
            .dsh_running_permission
            .lock()
            .expect("dsh permission")
            .clone()
            .unwrap_or_else(|| "workspace-write".into());
        running != mode
    }

    /// 把档案钉到这次要用的那份程序上。程序真的变了先把旧进程收掉，下一条消息用新程序重起。
    async fn pin_launch(
        &self,
        engine_id: &str,
        preset: &str,
        surface: agent_catalog::Surface,
    ) -> AcpResult<()> {
        let desired = launch_program(engine_id, preset, surface)?;
        // 读生效档案而不是 `profile()`：后者会把厂商 CLI 的环境变量补进去，
        // 这里只是比对程序，别把这些注入顺手写回档案。
        let mut profile = self
            .manager
            .effective_profiles()
            .await
            .into_iter()
            .find(|saved| saved.id == preset)
            .ok_or_else(|| AcpError::ProfileNotFound(preset.to_string()))?;
        let default_args = acp_core::preset_by_id(preset)
            .map(|entry| entry.profile.args)
            .unwrap_or_default();
        if same_program(&profile.program, &desired) && profile.args == default_args {
            return Ok(());
        }
        profile.program = desired;
        // 参数跟着预设走：临时下载那份的 argv 只属于被换掉的那个程序。
        profile.args = default_args;
        self.manager.upsert_profile(profile).await?;
        self.manager.shutdown_engine(preset).await;
        Ok(())
    }

    async fn connect_engine(
        &self,
        engine_id: &str,
        preset: &str,
        surface: agent_catalog::Surface,
    ) -> AcpResult<EngineInfo> {
        self.pin_launch(engine_id, preset, surface).await?;
        let already = self.manager.connected_info(preset).await.is_some();
        let info = self.manager.connect(preset).await?;
        if engine_id == "dsh" && !already {
            let mode = self
                .manager
                .profile(preset)
                .await
                .ok()
                .and_then(|profile| profile.env.get("DSH_PERMISSION_MODE").cloned())
                .unwrap_or_else(|| "workspace-write".into());
            *self.dsh_running_permission.lock().expect("dsh permission") = Some(mode);
        }
        Ok(info)
    }

    /// 连上引擎 → 拿到（或复用）会话 → 订阅它的事件。
    ///
    /// 同一 `conversation_key` 第二次调用是幂等的：`acp-core` 会复用已经建好的
    /// ACP session，不会每轮都新建一个对端会话。
    pub async fn open(
        &self,
        engine_id: &str,
        conversation_key: &str,
        cwd: &Path,
        policy: PermissionPolicy,
        surface: agent_catalog::Surface,
    ) -> AcpResult<Opened> {
        let preset = preset_id(engine_id)?;
        let info = self.connect_engine(engine_id, preset, surface).await?;
        let mut view = self
            .manager
            .new_session(preset, conversation_key, cwd.to_path_buf(), policy)
            .await?;
        if engine_id == "dsh" {
            crate::dsh_models::filter_options(&mut view.config_options);
        }
        let events = self.manager.subscribe(preset, conversation_key).await?;
        Ok(Opened { info, view, events })
    }

    /// 在隔离的 ACP 进程里重新读取智能体选项，避免复用正在运行的旧进程缓存，
    /// 也不影响用户当前的对话会话。
    pub async fn refresh_options(&self, engine_id: &str, cwd: &Path) -> AcpResult<Vec<Value>> {
        let (probe, view) = self.probe_session(engine_id, cwd).await?;
        let mut options = view.config_options;
        if engine_id == "dsh" {
            crate::dsh_models::filter_options(&mut options);
        }
        probe.finish().await;
        Ok(options)
    }

    /// 起一个隔离的 ACP 进程并建临时会话，把「引擎在 `session/new` 之后才声明的
    /// 东西」读出来。调用方读完必须 `Probe::finish()`。
    async fn probe_session(&self, engine_id: &str, cwd: &Path) -> AcpResult<(Probe, SessionView)> {
        let preset = preset_id(engine_id)?;
        let mut profile = self.manager.profile(preset).await?;
        if engine_id == "dsh" {
            crate::dsh_observer::disable(&mut profile, &self.store_path);
            let overlay = crate::dsh_models::sync_overlay(&self.store_path).map_err(|reason| {
                AcpError::InvalidProfile {
                    profile: "dsh".into(),
                    reason,
                }
            })?;
            crate::dsh_models::apply_overlay_arg(
                &mut profile.args,
                overlay.as_deref(),
                &crate::dsh_models::overlay_path(&self.store_path),
            );
        }
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or_default();
        let store_path = std::env::temp_dir().join(format!(
            "firstlight-options-{}-{nonce}.json",
            std::process::id()
        ));
        let manager = EngineManager::new(EngineStore::new(&store_path));
        manager.upsert_profile(profile).await?;
        let key = format!("options-{}-{nonce}", std::process::id());
        let probe = Probe {
            manager,
            preset: preset.to_string(),
            key: key.clone(),
            store_path,
        };
        probe.manager.connect(preset).await?;
        match probe
            .manager
            .new_session(preset, &key, cwd.to_path_buf(), PermissionPolicy::DenyAll)
            .await
        {
            Ok(view) => Ok((probe, view)),
            Err(error) => {
                probe.finish().await;
                Err(error)
            }
        }
    }

    /// 当前对话自己的 ACP 会话里已经缓存的指令清单。
    ///
    /// `None` = 引擎压根没申报（这个智能体没有 `/` 指令）；`Some(vec![])` = 申报了
    /// 但当前没有可用指令。两者在界面上是不同的话术，不能合并成「空」。
    pub async fn declared_commands(
        &self,
        engine_id: &str,
        conversation_key: &str,
    ) -> AcpResult<Option<Vec<Value>>> {
        let preset = preset_id(engine_id)?;
        Ok(self
            .manager
            .declared_commands(preset, conversation_key)
            .await)
    }

    /// 等这个会话的指令清单。引擎在 `session/new` 响应之后才推，订阅者接上去的
    /// 那一刻清单往往还没到。
    pub async fn wait_for_commands(
        &self,
        engine_id: &str,
        conversation_key: &str,
        timeout: Duration,
    ) -> AcpResult<Option<Vec<Value>>> {
        let preset = preset_id(engine_id)?;
        Ok(self
            .manager
            .wait_for_commands(preset, conversation_key, timeout)
            .await)
    }

    /// 预热会话的对话键：按「智能体 + 目录」定。
    ///
    /// 还没发第一条消息的对话没有对话 id，`/` 菜单先按这个键建一条候选会话；
    /// 第一条消息发出时 `lib.rs::submit_turn` 调 `adopt` 把它认领给对话 id，所以
    /// 不会为同一条对话多建一条空会话。
    pub fn warm_key(engine_id: &str, cwd: &Path) -> String {
        format!("warm|{engine_id}|{}", cwd.to_string_lossy())
    }

    /// 给「还没发第一条消息的对话」预热一条会话：`/` 菜单的清单从这条会话读。
    ///
    /// 这条会话是**真的**会话，不是临时探针 —— 第一条消息会把它认领过去接着用，
    /// 所以预热不会白做，引擎那边也不会多出一条空会话。同一个「智能体 + 目录」
    /// 反复预热只会复用同一条（`new_session` 的复用分支）。
    pub async fn warm(
        &self,
        engine_id: &str,
        cwd: &Path,
        surface: agent_catalog::Surface,
    ) -> AcpResult<Opened> {
        let key = Self::warm_key(engine_id, cwd);
        self.open(engine_id, &key, cwd, PermissionPolicy::Ask, surface)
            .await
    }

    /// 把预热会话认领给 `conversation_key`，返回它原来的 ACP session id。
    ///
    /// 没有可认领的预热会话时返回 `None`，调用方照常新建。
    pub async fn adopt(
        &self,
        engine_id: &str,
        cwd: &Path,
        conversation_key: &str,
    ) -> Option<String> {
        let preset = preset_id(engine_id).ok()?;
        let from = Self::warm_key(engine_id, cwd);
        self.manager
            .adopt_session(preset, &from, conversation_key)
            .await
    }

    pub async fn prompt(
        &self,
        engine_id: &str,
        conversation_key: &str,
        text: String,
    ) -> AcpResult<()> {
        let preset = preset_id(engine_id)?;
        self.manager.prompt(preset, conversation_key, text).await
    }

    pub async fn resume(
        &self,
        engine_id: &str,
        conversation_key: &str,
        acp_session_id: &str,
        cwd: &Path,
        surface: agent_catalog::Surface,
    ) -> AcpResult<Opened> {
        let preset = preset_id(engine_id)?;
        let info = self.connect_engine(engine_id, preset, surface).await?;
        let mut view = self
            .manager
            .resume_session(
                preset,
                conversation_key,
                acp_session_id,
                cwd.to_path_buf(),
                PermissionPolicy::Ask,
            )
            .await?;
        if engine_id == "dsh" {
            crate::dsh_models::filter_options(&mut view.config_options);
        }
        let events = self.manager.subscribe(preset, conversation_key).await?;
        Ok(Opened { info, view, events })
    }

    pub async fn cancel(&self, engine_id: &str, conversation_key: &str) -> AcpResult<()> {
        let preset = preset_id(engine_id)?;
        self.manager.cancel(preset, conversation_key).await
    }

    /// 回答权限请求。`option_id` 必须是引擎在请求里给过的那一个（空串表示拒绝）。
    pub async fn answer(
        &self,
        engine_id: &str,
        request_id: &str,
        option_id: &str,
    ) -> AcpResult<bool> {
        let preset = preset_id(engine_id)?;
        self.manager
            .respond_permission(preset, request_id, option_id)
            .await
    }

    /// 回答引擎的结构化提问。`content` 为 `None` 表示拒绝。
    pub async fn answer_inquiry(
        &self,
        engine_id: &str,
        request_id: &str,
        content: Option<serde_json::Value>,
    ) -> AcpResult<bool> {
        let preset = preset_id(engine_id)?;
        self.manager
            .respond_inquiry(preset, request_id, content)
            .await
    }

    /// 换模型 / 思考强度 / 模式，返回引擎回带的权威 `configOptions`。
    pub async fn set_option(
        &self,
        engine_id: &str,
        conversation_key: &str,
        option_id: &str,
        value_id: &str,
    ) -> AcpResult<Vec<Value>> {
        let preset = preset_id(engine_id)?;
        self.manager
            .set_config_option(preset, conversation_key, option_id, value_id)
            .await
    }

    /// 关掉一个临时会话，不碰同一引擎上的其它会话。
    ///
    /// 新建会话前探档位走的就是这条路：开一个只活几秒的会话读 `configOptions`，读完关掉。
    /// 引擎进程本身由 manager 复用，这里不杀。
    pub async fn close(&self, engine_id: &str, conversation_key: &str) {
        let Ok(preset) = preset_id(engine_id) else {
            return;
        };
        self.manager.close_session(preset, conversation_key).await;
    }

    /// 退出前把所有引擎子进程收掉。不做这一步的话，`npm` / `dsh` / `gemini`
    /// 这些子进程会留在后台变成孤儿。
    pub async fn shutdown(&self) {
        self.manager.shutdown_all().await;
    }
}
