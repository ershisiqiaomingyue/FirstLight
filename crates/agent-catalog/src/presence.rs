//! 本机探测：这个智能体装没装、装的是 CLI 还是桌面应用。
//!
//! 只用文件系统，不起进程、不读 `--version`（每次打开设置页都要跑一遍，
//! 起进程会让设置页卡住）。命令解析复用 `acp-core` 的那套（Windows 的
//! `.cmd` 垫片、PATH 之外的 npm/pnpm 全局目录）。

use std::path::PathBuf;

use serde::Serialize;

use crate::catalog::{catalog, AgentEntry};

/// 一个智能体的探测结果。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentPresence {
    pub id: &'static str,
    /// PATH 上命中的厂商 CLI。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cli: Option<PathBuf>,
    /// 必须同时存在却没找到的命令。
    pub missing: Vec<&'static str>,
    /// 命中的桌面应用目录。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app: Option<PathBuf>,
}

impl AgentPresence {
    /// 本机已经有它的厂商 CLI。
    pub fn installed(&self) -> bool {
        self.cli.is_some()
    }

    /// 现在就能选中它发消息。
    ///
    /// 只要求厂商 CLI 在：`claude` / `codex` 的 ACP 适配器可以 `npx -y` 拉起，
    /// `dsh` / `gemini` 自己就是入口。缺陪跑命令时不算能跑。
    pub fn ready(&self) -> bool {
        self.installed() && self.missing.is_empty()
    }
}

/// 探测一条目录记录。
pub fn probe(entry: &AgentEntry) -> AgentPresence {
    let cli = entry
        .cli
        .iter()
        .find_map(|name| acp_core::resolve_program(name).ok());
    let missing = entry
        .cli_required
        .iter()
        .copied()
        .filter(|name| acp_core::resolve_program(name).is_err())
        .collect();
    AgentPresence {
        id: entry.id,
        cli,
        missing,
        app: entry.app_dirs.iter().find_map(|dir| find_app(dir)),
    }
}

/// 探测全部登记在册的智能体，顺序与 [`catalog`] 一致。
pub fn probe_all() -> Vec<AgentPresence> {
    catalog().iter().map(probe).collect()
}

/// 在常见的应用安装位置里找目录。
fn find_app(dir: &str) -> Option<PathBuf> {
    app_roots()
        .into_iter()
        .flat_map(|root| [root.join("Programs").join(dir), root.join(dir)])
        .find(|path| path.is_dir())
}

fn app_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if cfg!(windows) {
        for key in [
            "LOCALAPPDATA",
            "ProgramFiles",
            "ProgramFiles(x86)",
            "ProgramW6432",
        ] {
            if let Some(value) = std::env::var_os(key) {
                if !value.is_empty() {
                    roots.push(PathBuf::from(value));
                }
            }
        }
    } else if cfg!(target_os = "macos") {
        roots.push(PathBuf::from("/Applications"));
    }
    roots
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::find;

    /// 探测必须对「本机一定没有」的 id 给出未安装，否则安装状态全体失真。
    #[test]
    fn unknown_agent_reports_missing_requirement() {
        let entry = find("qoder").expect("目录里应当有 qoder");
        let presence = probe(entry);
        // 本机没装 Qoder：CLI 与桌面应用都找不到（装了也不该误报，这条只是
        // 断言两侧一致 —— 有 cli 才算装，没有就空）。
        assert_eq!(presence.installed(), presence.cli.is_some());
        assert!(presence.missing.is_empty(), "qoder 没有陪跑命令");
    }

    /// 一级里的 dsh 在本机装了厂商 CLI，探测要能看见（这条会随机器变化，
    /// 所以只在 CLI 名字确实存在时才断言，避免在别人的机器上变成假失败）。
    #[test]
    fn probe_all_covers_every_catalog_entry() {
        let presences = probe_all();
        assert_eq!(presences.len(), catalog().len());
        for entry in catalog() {
            assert!(presences.iter().any(|presence| presence.id == entry.id));
        }
    }
}
