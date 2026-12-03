//! 智能体目录：一条记录 = 一个能在本机装上的智能体。
//!
//! 只有一张表。Orca 把同一批智能体拆成 TUI 表（PTY + 键盘注入）和
//! `ACP_LAUNCH_SPECS`（stdio JSON-RPC）两张，一个智能体走哪条路由「是否出现在
//! ACP 表里」隐式决定 —— 于是 dsh 掉进 TUI 表、聊天路径只好刮终端屏幕。
//! 这里改成显式字段 [`Integration`]：有 ACP 入口就走 ACP，没有就只登记不接话。

use serde::Serialize;

/// 接入优先级 —— 用户定的三档。
///
/// 一级必须有可用路径（本机装不上也要能用 npx 拉起来），二级三级「能被探测到、
/// 能选、能装」即达标，其余走插件或用户自行下载。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Tier {
    Primary,
    Secondary,
    Tertiary,
    /// 不在三档里，但本机有 ACP 入口、顺手就能接。
    Optional,
}

impl Tier {
    pub fn label(self) -> &'static str {
        match self {
            Tier::Primary => "一级",
            Tier::Secondary => "二级",
            Tier::Tertiary => "三级",
            Tier::Optional => "其他",
        }
    }

    pub fn all() -> [Tier; 4] {
        [
            Tier::Primary,
            Tier::Secondary,
            Tier::Tertiary,
            Tier::Optional,
        ]
    }
}

/// 这个智能体怎么跟 FirstLight 接话。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Integration {
    /// stdio 上的 ACP：流式消息、工具事件、权限请求、模型与思考强度都在协议里。
    Acp {
        /// `acp-core` 里的预设 id，启动参数由那边给（不在这里再写一遍命令）。
        preset: &'static str,
    },
    /// 只有厂商 CLI，没有 ACP 入口：能探测、能装、能开终端，对话等插件。
    CliOnly,
    /// 只有桌面应用：只登记安装状态。
    AppOnly,
}

impl Integration {
    /// 能不能在对话页发消息。
    pub fn supports_chat(self) -> bool {
        matches!(self, Integration::Acp { .. })
    }

    pub fn preset(self) -> Option<&'static str> {
        match self {
            Integration::Acp { preset } => Some(preset),
            _ => None,
        }
    }
}

/// 用户点头之后，我们怎么把它装上。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum InstallMethod {
    /// 一条 `npm i -g` 装齐：引擎本体，外加（厂商 CLI 没有 ACP 入口时）它的适配器。
    ///
    /// 拆成两条命令只会让「一键安装」变成两次等待、两个失败点：适配器装上了但
    /// 本体没装，界面上还是「未安装」，用户不知道到底哪一步没成。
    Npm {
        packages: &'static [&'static str],
    },
    /// 只能人工去官网装（Electron 应用、没上 npm 的 CLI）。
    ///
    /// 二级、三级那几家都落在这一档，不是懒得接：2026-12-03 逐个查过 npm 上像那么
    /// 回事的名字——`kimi-cli` 是 0.0.2 的空壳、`zcode` 是 0.0.1、`grok-cli` 挂在
    /// 无关的 whitesmith 名下、`@workbuddy/cli` 也不是官方——把它们写进一键安装，
    /// 用户装到的是别人的包。名字没确认是官方发布之前，这一档不许改成 `Npm`。
    Manual { url: &'static str },
}

impl InstallMethod {
    /// 要装的 npm 包（`Manual` 没有）。
    pub fn packages(self) -> &'static [&'static str] {
        match self {
            InstallMethod::Npm { packages } => packages,
            InstallMethod::Manual { .. } => &[],
        }
    }
}

/// 目录里的一条。
#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentEntry {
    pub id: &'static str,
    pub label: &'static str,
    pub vendor: &'static str,
    pub tier: Tier,
    pub integration: Integration,
    /// PATH 上的探测名（第一个命中即算装了）。
    pub cli: &'static [&'static str],
    /// 必须同时存在的陪跑命令（`dsh-tui` 要 `dsh` 才算能跑）。
    pub cli_required: &'static [&'static str],
    /// 桌面应用的安装目录名，相对 `%LOCALAPPDATA%\Programs` 与 `Program Files`。
    pub app_dirs: &'static [&'static str],
    pub install: InstallMethod,
    pub notes: &'static str,
}

/// 全部登记在册的智能体。顺序即设置页的展示顺序（一级在前）。
pub fn catalog() -> &'static [AgentEntry] {
    &CATALOG
}

/// 按 id 取一条。
pub fn find(id: &str) -> Option<&'static AgentEntry> {
    CATALOG.iter().find(|entry| entry.id == id)
}

/// 按档位取，保持目录里的顺序。
pub fn by_tier(tier: Tier) -> Vec<&'static AgentEntry> {
    CATALOG.iter().filter(|entry| entry.tier == tier).collect()
}

static CATALOG: [AgentEntry; 10] = [
    AgentEntry {
        id: "claude",
        label: "Claude Code",
        vendor: "Anthropic",
        tier: Tier::Primary,
        integration: Integration::Acp {
            preset: "claude-acp",
        },
        cli: &["claude"],
        cli_required: &[],
        app_dirs: &["AnthropicClaude", "Claude"],
        install: InstallMethod::Npm {
            packages: &["@anthropic-ai/claude-code", "@agentclientprotocol/claude-agent-acp"],
        },
        notes: "通过 Claude Agent SDK 的 ACP 适配器接入，支持会话内切换思考强度。",
    },
    AgentEntry {
        id: "codex",
        label: "Codex",
        vendor: "OpenAI",
        tier: Tier::Primary,
        integration: Integration::Acp {
            preset: "codex-acp",
        },
        cli: &["codex"],
        cli_required: &[],
        app_dirs: &["Codex"],
        install: InstallMethod::Npm {
            packages: &["@openai/codex", "@agentclientprotocol/codex-acp"],
        },
        notes: "通过基于 Codex App Server 的 ACP 适配器接入。",
    },
    AgentEntry {
        id: "dsh",
        label: "DeepSeek Harness",
        vendor: "DeepSeek",
        tier: Tier::Primary,
        integration: Integration::Acp { preset: "dsh" },
        cli: &["dsh", "dsh-tui", "dst"],
        cli_required: &[],
        app_dirs: &["DeepSeek Harness"],
        install: InstallMethod::Npm {
            packages: &["@deepseek-ai/dsh"],
        },
        notes: "原生 ACP：`dsh --profile acp` 在 stdio 上服务，模型与思考强度在建会话时协商。",
    },
    AgentEntry {
        id: "grok",
        label: "Grok CLI",
        vendor: "xAI",
        tier: Tier::Secondary,
        integration: Integration::CliOnly,
        cli: &["grok"],
        cli_required: &[],
        app_dirs: &[],
        install: InstallMethod::Manual {
            url: "https://x.ai/cli",
        },
        notes: "本机未安装，入口命令还没核实，先只登记。",
    },
    AgentEntry {
        id: "workbuddy",
        label: "WorkBuddy",
        vendor: "WorkBuddy",
        tier: Tier::Secondary,
        integration: Integration::CliOnly,
        cli: &["workbuddy"],
        cli_required: &[],
        app_dirs: &["WorkBuddy"],
        install: InstallMethod::Manual {
            url: "https://workbuddy.ai",
        },
        notes: "本机未安装，入口命令还没核实，先只登记。",
    },
    AgentEntry {
        id: "kimi",
        label: "Kimi CLI",
        vendor: "Moonshot",
        tier: Tier::Tertiary,
        integration: Integration::CliOnly,
        cli: &["kimi"],
        cli_required: &[],
        app_dirs: &["Kimi"],
        install: InstallMethod::Manual {
            url: "https://kimi.moonshot.cn",
        },
        notes: "本机未安装，入口命令还没核实，先只登记。",
    },
    AgentEntry {
        id: "qoder",
        label: "Qoder",
        vendor: "Alibaba",
        tier: Tier::Tertiary,
        integration: Integration::AppOnly,
        cli: &["qoder"],
        cli_required: &[],
        app_dirs: &["Qoder"],
        install: InstallMethod::Manual {
            url: "https://qoder.com",
        },
        notes: "以桌面应用为主，本机未安装。",
    },
    AgentEntry {
        id: "zcode",
        label: "ZCode",
        vendor: "Zhipu",
        tier: Tier::Tertiary,
        integration: Integration::CliOnly,
        cli: &["zcode"],
        cli_required: &[],
        app_dirs: &[],
        install: InstallMethod::Manual {
            url: "https://z.ai",
        },
        notes: "本机未安装，入口命令还没核实，先只登记。",
    },
    AgentEntry {
        id: "gemini",
        label: "Gemini CLI",
        vendor: "Google",
        tier: Tier::Optional,
        integration: Integration::Acp { preset: "gemini" },
        cli: &["gemini"],
        cli_required: &[],
        app_dirs: &[],
        install: InstallMethod::Npm {
            packages: &["@google/gemini-cli"],
        },
        notes: "`gemini --acp` 是它自己的 ACP 模式（`--experimental-acp` 是旧别名）。",
    },
    AgentEntry {
        id: "opencode",
        label: "opencode",
        vendor: "SST",
        tier: Tier::Optional,
        integration: Integration::Acp {
            preset: "opencode",
        },
        cli: &["opencode"],
        cli_required: &[],
        app_dirs: &[],
        install: InstallMethod::Npm {
            packages: &["opencode-ai"],
        },
        notes: "`opencode acp` 直接是 ACP 服务端。",
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    /// 目录里声明的 ACP 预设必须在 acp-core 里真实存在 —— 否则那一档会在
    /// 运行期才炸，而且炸在启动引擎时（用户已经点了发送）。
    #[test]
    fn every_acp_entry_points_at_a_real_preset() {
        let presets = acp_core::builtin_presets();
        let presets: Vec<&str> = presets
            .iter()
            .map(|preset| preset.profile.id.as_str())
            .collect();
        for entry in catalog() {
            if let Some(preset) = entry.integration.preset() {
                assert!(
                    presets.contains(&preset),
                    "{} 指向的预设 {preset} 不在 acp-core 的预设表里：{presets:?}",
                    entry.id
                );
            }
        }
    }

    /// 一级必须有对话路径。这条守住用户定的硬要求：一级不许退化成「只能探测」。
    #[test]
    fn primary_tier_all_speak_chat() {
        let primary = by_tier(Tier::Primary);
        assert_eq!(primary.len(), 3, "一级应当有 claude / codex / dsh 三个");
        for entry in primary {
            assert!(
                entry.integration.supports_chat(),
                "{} 是一级，但没有对话路径",
                entry.id
            );
        }
    }

    /// id 唯一且都可查 —— 前端按 id 记忆用户的选择。
    #[test]
    fn ids_are_unique_and_resolvable() {
        for entry in catalog() {
            assert_eq!(find(entry.id).map(|found| found.id), Some(entry.id));
        }
        let mut ids: Vec<&str> = catalog().iter().map(|entry| entry.id).collect();
        let total = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), total, "目录里有重复的 id");
    }

    /// 能在对话页发消息的引擎必须一键可装 —— 这是「我们帮用户装上，不像 Orca
    /// 让人自己去官网下」的具体落点。退化成 `Manual` 就等于把这一步还给了用户。
    #[test]
    fn chat_capable_engines_are_one_click_installable() {
        for entry in catalog() {
            if !entry.integration.supports_chat() {
                continue;
            }
            assert!(
                !entry.install.packages().is_empty(),
                "{} 能对话却不能一键安装",
                entry.id
            );
        }
    }

    /// 包名不能是空串或带空格的串：它们会被原样拼进 `npm i -g` 的 argv，
    /// 一个手滑的空串会让整条安装命令变成装 npm 自己。
    #[test]
    fn install_packages_are_well_formed() {
        for entry in catalog() {
            for package in entry.install.packages() {
                assert!(
                    !package.trim().is_empty() && !package.contains(' '),
                    "{} 的安装包名不合法：{package:?}",
                    entry.id
                );
            }
            if let InstallMethod::Manual { url } = entry.install {
                assert!(
                    url.starts_with("http"),
                    "{} 声明了手动安装却没给链接：{url:?}",
                    entry.id
                );
            }
        }
    }
}
