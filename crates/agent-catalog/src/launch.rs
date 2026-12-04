//! 一个智能体的对话走哪条启动分支：内置对话，还是它自己的命令行。
//!
//! 对照 Orca 的 `chat | cli`：那边 `cli` 是在终端里起厂商 CLI。FirstLight 还没有终端面板，
//! 所以这里的 `cli` 落在「用本机装的那套命令行起会话」。分支判定放在 Rust：
//! 设置页只记用户选了哪条，能不能跑由这里说清楚，UI 不自己重算一遍。

use crate::{AgentEntry, AgentPresence};

/// 用户给一个智能体选的启动方式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Surface {
    /// 内置对话：由适配器或引擎自带的运行时起会话，本机不需要另装命令行。
    Chat,
    /// 用它自己那套命令行起会话。
    Cli,
}

impl Surface {
    /// 认 `chat` / `cli`；`app` 是旧键，按内置对话读，别让老设置把人卡在「未知」上。
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            // Old conversation records may still carry `cli`. Structured chat now
            // always resolves through the catalog's ACP adapter.
            "chat" | "app" | "cli" => Some(Self::Chat),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Chat => "chat",
            Self::Cli => "cli",
        }
    }
}

/// 选不出启动方式的原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteRefusal {
    /// 这家只有桌面应用，没有能起对话的入口。
    NoChat,
    /// 这家没有单独的命令行可装。
    NoCli,
    /// 命令行是这条分支的前提，本机还没装。
    CliMissing,
}

impl RouteRefusal {
    pub fn message(self, label: &str) -> String {
        match self {
            Self::NoChat => format!("{label}：只有桌面应用，接不了对话"),
            Self::NoCli => format!("{label}：没有单独的命令行，只能走内置对话"),
            Self::CliMissing => format!("{label}：命令行还没装，装上就能用它起会话"),
        }
    }
}

/// 目录里这家有没有可选的命令行。设置页据此决定给不给「命令行」这一项。
pub fn offers_cli(entry: &AgentEntry) -> bool {
    entry.integration.supports_chat() && !entry.cli.is_empty()
}

/// 命令行能选、本机却还没装。设置页据此把「安装」摆出来，而不是把整项藏掉。
pub fn cli_missing(entry: &AgentEntry, presence: &AgentPresence) -> bool {
    offers_cli(entry) && presence.cli.is_none()
}

/// 选定分支：能跑就给走哪条，跑不了就说为什么。
///
/// 只看结构性条件（这家有没有命令行、本机装没装），装没装好由调用方原本的
/// `ready()` 顺带再查一遍，不再在这里重复。
pub fn route(
    entry: &AgentEntry,
    presence: &AgentPresence,
    surface: Surface,
) -> Result<Surface, RouteRefusal> {
    if !entry.integration.supports_chat() {
        return Err(RouteRefusal::NoChat);
    }
    match surface {
        Surface::Chat => Ok(Surface::Chat),
        Surface::Cli => {
            if !offers_cli(entry) {
                return Err(RouteRefusal::NoCli);
            }
            if presence.cli.is_none() {
                return Err(RouteRefusal::CliMissing);
            }
            Ok(Surface::Cli)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn entry(id: &str) -> &'static AgentEntry {
        crate::find(id).expect("目录里有这家")
    }

    /// 只看分支条件，不探本机：字段按需要拼，别让测试跟着机器变。
    fn presence(entry: &AgentEntry, cli: bool, acp: bool, app: bool) -> AgentPresence {
        AgentPresence {
            id: entry.id,
            cli: cli.then(|| PathBuf::from("C:/bin/agent.exe")),
            acp: acp.then(|| PathBuf::from("C:/bin/adapter.exe")),
            missing: Vec::new(),
            app: app.then(|| PathBuf::from("C:/app")),
            app_version: None,
            bundled: app && cli,
        }
    }

    #[test]
    fn chat_surface_runs_without_a_cli() {
        let codex = entry("codex");
        let only_adapter = presence(codex, false, true, true);
        assert_eq!(route(codex, &only_adapter, Surface::Chat), Ok(Surface::Chat));
    }

    #[test]
    fn cli_surface_refuses_until_the_cli_is_installed() {
        let codex = entry("codex");
        let only_adapter = presence(codex, false, true, true);
        assert_eq!(
            route(codex, &only_adapter, Surface::Cli),
            Err(RouteRefusal::CliMissing)
        );
        assert!(cli_missing(codex, &only_adapter));

        let with_cli = presence(codex, true, true, true);
        assert_eq!(route(codex, &with_cli, Surface::Cli), Ok(Surface::Cli));
        assert!(!cli_missing(codex, &with_cli));
    }

    #[test]
    fn app_only_agents_refuse_both_surfaces() {
        let qoder = entry("qoder");
        let installed = presence(qoder, false, false, true);
        assert!(!offers_cli(qoder));
        assert_eq!(
            route(qoder, &installed, Surface::Chat),
            Err(RouteRefusal::NoChat)
        );
        assert_eq!(
            route(qoder, &installed, Surface::Cli),
            Err(RouteRefusal::NoChat)
        );
    }

    #[test]
    fn legacy_app_key_reads_as_chat() {
        assert_eq!(Surface::parse("app"), Some(Surface::Chat));
        assert_eq!(Surface::parse("chat"), Some(Surface::Chat));
        assert_eq!(Surface::parse("cli"), Some(Surface::Chat));
        assert_eq!(Surface::parse(""), None);
        assert_eq!(Surface::Chat.as_str(), "chat");
    }
}
