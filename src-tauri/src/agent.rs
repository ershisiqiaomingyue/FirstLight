//! 引擎接入层：把 `crates/acp-core` 的 `EngineManager` 包成 FirstLight 用的形状。
//!
//! 这一层只管「引擎进程 / 会话 / 事件通道」，不碰界面状态 —— `lib.rs` 负责把 ACP
//! 事件翻译成会话快照再广播给前端。协议细节（initialize、session/new、
//! configOptions、权限请求）都在 `acp-core` 里实现，这里不再写第二遍。

use std::path::{Path, PathBuf};

use acp_core::{
    AcpResult, AcpSessionEvent, EngineInfo, EngineManager, EngineStore, PermissionPolicy,
    SessionView,
};
use serde_json::Value;
use tokio::sync::broadcast;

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
    use super::ordered_prefs;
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
    fn an_empty_pref_set_sends_nothing() {
        assert!(ordered_prefs(&options(), &HashMap::new()).is_empty());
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

/// 所有引擎共用的一个管理入口（内部按 engine id 分桶）。
pub struct AgentBackend {
    manager: EngineManager,
}

impl AgentBackend {
    /// `store_path` 是引擎配置落盘的位置，放用户 appdata，不写安装目录。
    pub fn new(store_path: PathBuf) -> Self {
        Self {
            manager: EngineManager::new(EngineStore::new(store_path)),
        }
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
    ) -> AcpResult<Opened> {
        let info = self.manager.connect(engine_id).await?;
        let view = self
            .manager
            .new_session(engine_id, conversation_key, cwd.to_path_buf(), policy)
            .await?;
        let events = self.manager.subscribe(engine_id, conversation_key).await?;
        Ok(Opened { info, view, events })
    }

    pub async fn prompt(
        &self,
        engine_id: &str,
        conversation_key: &str,
        text: String,
    ) -> AcpResult<()> {
        self.manager.prompt(engine_id, conversation_key, text).await
    }

    pub async fn cancel(&self, engine_id: &str, conversation_key: &str) -> AcpResult<()> {
        self.manager.cancel(engine_id, conversation_key).await
    }

    /// 回答权限请求。`option_id` 必须是引擎在请求里给过的那一个（空串表示拒绝）。
    pub async fn answer(
        &self,
        engine_id: &str,
        request_id: &str,
        option_id: &str,
    ) -> AcpResult<bool> {
        self.manager
            .respond_permission(engine_id, request_id, option_id)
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
        self.manager
            .set_config_option(engine_id, conversation_key, option_id, value_id)
            .await
    }

    /// 退出前把所有引擎子进程收掉。不做这一步的话，`npm` / `dsh` / `gemini`
    /// 这些子进程会留在后台变成孤儿。
    pub async fn shutdown(&self) {
        self.manager.shutdown_all().await;
    }
}
