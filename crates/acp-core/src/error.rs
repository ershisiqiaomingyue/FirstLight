//! ACP 引擎层错误。
//!
//! 对应 `docs/acp-engine-groups.md` 附录 A 的失败分层:spawn / initialize /
//! 会话创建失败在启动前被拒绝;连接建立后的传输 / RPC 失败以错误结算,
//! 本地取消后为「已取消」。

use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum AcpError {
    #[error("引擎档案不存在: {0}")]
    ProfileNotFound(String),

    #[error("引擎 {engine} 不在连接状态,请先连接: {reason}")]
    NotConnected { engine: String, reason: String },

    #[error("引擎正在关闭或已关闭: {0}")]
    ShuttingDown(String),

    #[error("启动引擎进程失败 ({program}): {source}")]
    Spawn {
        program: String,
        source: std::io::Error,
    },

    #[error("找不到程序 {program}:请确认已安装该 CLI 并把它放进 PATH,或在设置里改成绝对路径")]
    ProgramMissing { program: String },

    #[error("ACP initialize 握手失败: {0}")]
    Initialize(String),

    #[error("ACP 认证失败: {0}")]
    Auth(String),

    #[error("会话不存在: {0}")]
    SessionNotFound(String),

    #[error("会话 {session} 仍有进行中的回合,不能开始新的回合")]
    SessionBusy { session: String },

    #[error("引擎不支持该能力: {0}")]
    UnsupportedCapability(String),

    #[error("RPC 调用失败 ({method}): {message}")]
    Rpc { method: String, message: String },

    #[error("无效的引擎档案 {profile}: {reason}")]
    InvalidProfile { profile: String, reason: String },

    #[error("路径越界: {path} 不在会话工作区 {root} 内")]
    PathEscape { path: PathBuf, root: PathBuf },

    #[error("存储引擎档案失败: {0}")]
    Store(String),
}

impl AcpError {
    /// 对外展示的错误文案(去掉内部细节)。
    pub fn display(&self) -> String {
        self.to_string()
    }

    /// 稳定的诊断类别，供 Debug 与回归记录使用；不包含错误消息中的用户数据。
    pub fn category(&self) -> &'static str {
        match self {
            Self::ProfileNotFound(_) | Self::ProgramMissing { .. } => "missing_entry",
            Self::Spawn { .. } => "spawn_failed",
            Self::Initialize(_) => "handshake_failed",
            Self::Auth(_) => "authentication_failed",
            Self::SessionNotFound(_) => "session_not_found",
            Self::SessionBusy { .. } => "session_busy",
            Self::NotConnected { .. } | Self::ShuttingDown(_) => "connection_unavailable",
            Self::UnsupportedCapability(_) => "unsupported_capability",
            Self::Rpc { method, .. } if method == "session/resume" || method == "session/load" => {
                "session_restore_failed"
            }
            Self::Rpc { method, .. } if method == "session/new" => "session_create_failed",
            Self::Rpc { method, .. } if method == "session/prompt" => "prompt_failed",
            Self::Rpc { .. } => "rpc_failed",
            Self::InvalidProfile { .. } => "invalid_profile",
            Self::PathEscape { .. } => "path_rejected",
            Self::Store(_) => "storage_failed",
        }
    }
}

pub type AcpResult<T> = Result<T, AcpError>;
