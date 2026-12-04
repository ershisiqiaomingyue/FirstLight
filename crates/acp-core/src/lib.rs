//! acp-core:ACP(Agent Client Protocol)引擎接入层。
//!
//! 对应 `Android-Toolkit/docs/acp-engine-groups.md` 的引擎层设计:
//! - [`profile`]:引擎档案 + 已知预设(dsh / claude / codex / opencode …)+ PATH 探测
//! - [`store`]:档案持久化(JSON,密钥不落盘)
//! - [`transport`]:进程 spawn + stdio JSON-RPC 连接(vendored 官方 SDK),
//!   `session/update` 路由到会话事件通道
//! - [`map`]:ACP 事件 → 既有 `AgentEvent` 的映射 + StopReason 编解码
//! - [`manager`]:引擎 / 会话生命周期门面(连接、认证、会话、prompt、取消、
//!   configOptions、memoized 关闭)
//!
//! 纪律(文档附录 C):不硬编码引擎;不隐式共享;不留孤儿。

pub mod error;
pub mod manager;
pub mod map;
pub mod npm;
pub mod profile;
pub mod store;
pub mod transport;
pub mod usage;

pub use error::{AcpError, AcpResult};
pub use manager::{EngineManager, SessionView};
pub use map::{map_session_update, MappedEvent, StopReasonKind};
pub use npm::InstalledPackage;
pub use profile::{
    builtin_presets, detect_engines, launch_fallback, launch_via_npx, preset_by_id, resolve_launch,
    resolve_program, resolve_program_with, DetectedEngine, EnginePreset, EngineProfile, LaunchMode,
    NPX_PROGRAM,
};
pub use store::EngineStore;
pub use transport::{AcpSessionEvent, EngineHandle, EngineInfo, PermissionPolicy, SessionEntry};
