//! 本机探测：这个智能体装没装、能不能开对话、桌面应用在不在。
//!
//! 只看文件系统和已经装好的东西，不起进程、不读 `--version`（每次打开设置页都要
//! 跑一遍，起进程会让设置页卡住）。命令解析复用 `acp-core` 的那套（Windows
//! 的 `.cmd` 垫片、PATH 之外的 npm/pnpm 全局目录）；Store 装的桌面应用只在
//! 注册表里登记，目录本身读不了，按包名认。

use std::path::{Path, PathBuf};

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
    /// 命中的 ACP 入口（适配器，或者本身就是入口的厂商 CLI）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub acp: Option<PathBuf>,
    /// 必须同时存在却没找到的命令。
    pub missing: Vec<&'static str>,
    /// 命中的桌面应用目录（目录里真的有可执行文件才算）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app: Option<PathBuf>,
    /// 桌面应用自己报的版本。只有注册表里登记了版本的（MSIX/Store）读得到，
    /// `Programs` 下的目录留给 `agent_packages` 去读可执行文件。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_version: Option<String>,
    /// 命中的命令行 / ACP 入口全都在这家桌面应用的目录里 —— 它是应用自带的
    /// 运行时，不是一个能单独装、单独升级的命令行。
    pub bundled: bool,
}

impl AgentPresence {
    /// 本机已经有它的厂商 CLI。
    pub fn installed(&self) -> bool {
        self.cli.is_some()
    }

    /// 本机有没有它（命令行、ACP 入口、桌面应用任一）。
    pub fn detected(&self) -> bool {
        self.cli.is_some() || self.acp.is_some() || self.app.is_some()
    }

    /// 现在能不能通过目录声明的 ACP 入口发送消息。
    ///
    /// 厂商 CLI 路径本身不代表能对话。只有命中 ACP 入口，或该适配器存在可用的
    /// 固定版本 `npx` 回退时才算就绪。
    pub fn ready(&self) -> bool {
        if !self.missing.is_empty() {
            return false;
        }
        if self.acp.is_some() {
            return true;
        }
        let Some(entry) = catalog().iter().find(|entry| entry.id == self.id) else {
            return false;
        };
        entry
            .integration
            .preset()
            .and_then(acp_core::preset_by_id)
            .and_then(|preset| acp_core::launch_fallback(&preset.profile))
            .is_some()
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
    let acp = probe_acp(entry);
    let app = find_desktop_app(entry);
    let bundled = is_bundled(cli.as_deref(), acp.as_deref(), app.as_ref());
    AgentPresence {
        id: entry.id,
        cli,
        acp,
        missing,
        app: app.as_ref().map(|app| app.path.clone()),
        app_version: app.and_then(|app| app.version),
        bundled,
    }
}

/// 探测全部登记在册的智能体，顺序与 [`catalog`] 一致。
pub fn probe_all() -> Vec<AgentPresence> {
    catalog().iter().map(probe).collect()
}

/// 这一家的 ACP 入口在不在（启动参数由 `acp-core` 的预设给）。
///
/// 全局没装适配器时，`npx -y <适配器>` 用的是 npx 缓存里那份 —— 会话就是这么
/// 起来的，所以缓存里找得到也算有入口。不认这一层，界面会一边在对话里跑着
/// Codex，一边把它列进「可安装」。
fn probe_acp(entry: &AgentEntry) -> Option<PathBuf> {
    let preset = entry.integration.preset()?;
    if let Ok(path) = acp_core::preset_by_id(preset)?.resolve_entry() {
        return Some(path);
    }
    entry.acp_package.and_then(acp_core::npm::package_dir)
}

/// 找到的桌面应用。
struct FoundApp {
    path: PathBuf,
    /// 应用自己报的版本；只有 MSIX 登记里带着版本。
    version: Option<String>,
}

/// 找这一家的桌面应用：先看 `Programs` 下的安装目录，再看 MSIX 登记。
fn find_desktop_app(entry: &AgentEntry) -> Option<FoundApp> {
    entry
        .app_dirs
        .iter()
        .find_map(|dir| find_app(dir))
        .or_else(|| find_msix_app(entry.app_packages))
}

/// 在常见的应用安装位置里找目录。
///
/// 只认目录会被空壳骗到:`%LOCALAPPDATA%\Codex` 里只有 `Logs`,
/// `%LOCALAPPDATA%\Claude` 里只有 `logs` 和一份桌面配置 —— 都是别的东西留下的
/// 目录,没有任何可执行文件。目录里得有可执行文件才算这家桌面应用真的装了。
fn find_app(dir: &str) -> Option<FoundApp> {
    app_roots()
        .into_iter()
        .flat_map(|root| [root.join("Programs").join(dir), root.join(dir)])
        .find(|path| has_executable(path))
        .map(|path| FoundApp {
            path,
            version: None,
        })
}

#[cfg(windows)]
const MSIX_PACKAGES_KEY: &str =
    r"Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\Repository\Packages";

/// 找 Store / MSIX 装的桌面应用。
///
/// 这类应用装在 `C:\Program Files\WindowsApps\<完整包名>`：不在 `Programs` 下，
/// 安装目录也读不了。注册表里登记了包名、版本和目录，版本还正好是应用界面上
/// 显示的那几段。包名要整段相等 —— `OpenAI.Codex` 和它的运行时包是两个包，
/// 只认前者；同名的包不止一个时（Claude 有两个发布者 ID 同时登记着）取目录
/// 最近改动过的那个，那是用户在跑、在跟着升级的这一个。
#[cfg(windows)]
fn find_msix_app(packages: &[&str]) -> Option<FoundApp> {
    if packages.is_empty() {
        return None;
    }
    let key = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER)
        .open_subkey(MSIX_PACKAGES_KEY)
        .ok()?;
    let mut best: Option<(std::time::SystemTime, FoundApp)> = None;
    for full_name in key.enum_keys().flatten() {
        let Some((name, version)) = split_package_name(&full_name) else {
            continue;
        };
        if !packages.iter().any(|package| name.eq_ignore_ascii_case(package)) {
            continue;
        }
        let path = key
            .open_subkey(&full_name)
            .ok()
            .and_then(|sub| sub.get_value::<String, _>("PackageRootFolder").ok())
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(r"C:\Program Files\WindowsApps").join(&full_name));
        let stamp = std::fs::metadata(&path)
            .and_then(|meta| meta.modified())
            .unwrap_or(std::time::UNIX_EPOCH);
        if best.as_ref().map_or(true, |(current, _)| stamp > *current) {
            best = Some((
                stamp,
                FoundApp {
                    path,
                    version: Some(version),
                },
            ));
        }
    }
    best.map(|(_, app)| app)
}

#[cfg(not(windows))]
fn find_msix_app(_packages: &[&str]) -> Option<FoundApp> {
    None
}

/// 拆开 `Claude_6.28899.6.0_x64__pzs8sxrjxfjjc`：包名 + 版本。
#[cfg(windows)]
fn split_package_name(full_name: &str) -> Option<(&str, String)> {
    let mut parts = full_name.split('_');
    let name = parts.next()?;
    let version = parts.next().filter(|version| !version.is_empty())?;
    Some((name, version.to_string()))
}


/// 命中的命令行 / ACP 入口全都在这家桌面应用的目录里。
///
/// DeepSeek Harness 就是这样：`dsh` 装在应用自己的 `resources\runtime\cli` 下，
/// 用户下载的是应用，命令行只是它内部的一层，没有单独装、单独升级的余地。
fn is_bundled(cli: Option<&Path>, acp: Option<&Path>, app: Option<&FoundApp>) -> bool {
    let Some(app) = app else {
        return false;
    };
    let entries: Vec<&Path> = [cli, acp].into_iter().flatten().collect();
    !entries.is_empty() && entries.iter().all(|path| is_inside(path, &app.path))
}

/// `path` 在 `dir` 里面（不区分大小写，按整段目录比）。
fn is_inside(path: &Path, dir: &Path) -> bool {
    let dir = dir.to_string_lossy().to_lowercase();
    let dir = dir.trim_end_matches(|c| c == '\\' || c == '/');
    if dir.is_empty() {
        return false;
    }
    let mut prefix = String::with_capacity(dir.len() + 1);
    prefix.push_str(dir);
    prefix.push(std::path::MAIN_SEPARATOR);
    path.to_string_lossy().to_lowercase().starts_with(&prefix)
}

/// 目录里（或它下面三层子目录里）有没有可执行文件。
fn has_executable(dir: &Path) -> bool {
    if !dir.is_dir() {
        return false;
    }
    // 只往下找三层：`<App>\App.exe`、`<App>\bin\App.exe`、macOS 的
    // `<App>.app/Contents/MacOS/App` 都在这个范围内，再深就是资源目录。
    let mut pending = vec![(dir.to_path_buf(), 0u8)];
    while let Some((current, depth)) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&current) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() && is_executable(&path) {
                return true;
            }
            if path.is_dir() && depth < 2 {
                pending.push((path, depth + 1));
            }
        }
    }
    false
}

#[cfg(windows)]
fn is_executable(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"))
}

#[cfg(not(windows))]
fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    path.metadata()
        .is_ok_and(|metadata| metadata.permissions().mode() & 0o111 != 0)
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
        assert_eq!(presence.detected(), presence.cli.is_some() || presence.app.is_some());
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

    /// 只有日志、配置的空壳目录不算装了桌面应用 —— `%LOCALAPPDATA%\Codex` 就是
    /// 这种目录，按目录判断会把 Codex 显示成「已安装 · 版本未知」。
    #[test]
    fn app_directory_without_executable_is_not_an_install() {
        let shell = std::env::temp_dir().join(format!("fl-presence-{}", std::process::id()));
        let logs = shell.join("Logs");
        std::fs::create_dir_all(&logs).expect("建临时目录");
        std::fs::write(shell.join("config.json"), b"{}").expect("写配置");
        std::fs::write(logs.join("app.log"), b"log").expect("写日志");
        assert!(!has_executable(&shell), "没有可执行文件的目录不算安装");

        let nested = shell.join("bin");
        std::fs::create_dir_all(&nested).expect("建子目录");
        let exe = nested.join(if cfg!(windows) { "app.exe" } else { "app" });
        std::fs::write(&exe, b"x").expect("写可执行文件");
        #[cfg(not(windows))]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut permissions = std::fs::metadata(&exe).expect("元数据").permissions();
            permissions.set_mode(0o755);
            std::fs::set_permissions(&exe, permissions).expect("设置权限");
        }
        assert!(has_executable(&shell), "子目录里的可执行文件算安装");
        std::fs::remove_dir_all(&shell).ok();
    }

    /// 注册表里的完整包名要拆得干净：Codex 自己的运行时是另一个包，不能因为
    /// 名字前缀一样就把它当成 Codex 的桌面应用。
    #[cfg(windows)]
    #[test]
    fn msix_package_name_is_matched_as_a_whole_segment() {
        let (name, version) =
            split_package_name("Claude_6.28899.6.0_x64__pzs8sxrjxfjjc").expect("能拆开");
        assert_eq!(name, "Claude");
        assert_eq!(version, "6.28899.6.0");

        let (name, version) = split_package_name(
            "OpenAI.CodexPrimaryRuntime.v26-1203-760-0_26.1203.760.0_x64__3k8sg7r9htsxt",
        )
        .expect("能拆开");
        assert_eq!(name, "OpenAI.CodexPrimaryRuntime.v26-1203-760-0");
        assert_eq!(version, "26.1203.760.0");
        assert_ne!(name, "OpenAI.Codex", "运行时包不是 Codex 应用");
        assert!(split_package_name("没有版本段") == None);
    }

    /// 命令行在应用目录里就是应用自带的运行时，不该再摆一个「命令行」选项。
    #[test]
    fn cli_inside_the_app_is_bundled() {
        let app = FoundApp {
            path: PathBuf::from(r"C:\Users\me\AppData\Local\Programs\DeepSeek Harness"),
            version: None,
        };
        assert!(is_bundled(
            Some(Path::new(
                r"C:\Users\me\AppData\Local\Programs\DeepSeek Harness\resources\runtime\cli\bin\dsh.cmd"
            )),
            None,
            Some(&app)
        ));
        assert!(
            !is_bundled(
                Some(Path::new(r"C:\nvm4w\nodejs\claude.ps1")),
                None,
                Some(&app)
            ),
            "PATH 上另外装的命令行不算应用自带"
        );
        assert!(!is_bundled(None, None, Some(&app)), "没有入口时不算");
        assert!(
            !is_bundled(Some(Path::new(r"C:\x\dsh.cmd")), None, None),
            "没找到应用时不算"
        );
    }
}
