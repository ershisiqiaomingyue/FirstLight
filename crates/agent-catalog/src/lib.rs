//! FirstLight 的智能体目录层。
//!
//! 三件事：登记「有哪些智能体、走哪条传输、怎么装」（[`catalog`]）、
//! 在本机看见它们（[`presence`]）、把会话里的模型与思考强度摊给 UI（[`options`]）。
//!
//! 与 `acp-core` 的分工：那边是协议与进程（怎么起、怎么说 ACP），这边是产品
//! 决定（接谁、优先谁、装在哪）。所以本 crate 只产出数据，不持有连接、不碰 Tauri。

mod catalog;
mod launch;
mod options;
mod presence;

pub use catalog::{
    by_tier, catalog, find, AgentEntry, InstallMethod, Integration, NpmPackage, Tier,
};
pub use options::{
    controls_from_options, OptionChoice, OptionKind, SessionControls, SessionOption,
};
pub use launch::{cli_missing, offers_cli, route, RouteRefusal, Surface};
pub use presence::{probe, probe_all, AgentPresence};
