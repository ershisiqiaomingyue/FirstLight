use std::{path::Path, process::Output, time::Duration};

use agent_catalog::{AgentEntry, AgentPresence, InstallMethod};
use serde::Serialize;
use tokio::process::Command;

use crate::storage::StoragePaths;

/// 一个 npm 包的版本对：本地装了什么、远端最新是多少。
///
/// 一个智能体最多两个包：厂商 CLI 和 ACP 适配器。两者的版本会各自往前走，
/// 合在一起看就只能看到「有一个包旧了」。
#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PackageVersions {
    package: &'static str,
    /// `cli`（厂商命令行）或 `acp`（对话用的适配器）。
    role: &'static str,
    local: Option<String>,
    remote: Option<String>,
    update_available: bool,
}

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentVersions {
    /// 主要那一个包的本地版本（CLI 优先，没有 CLI 才用适配器）。
    local: Option<String>,
    remote: Option<String>,
    update_available: bool,
    /// npm 通道里每个包各一条；winget 通道为空。
    packages: Vec<PackageVersions>,
    /// 桌面应用自己报的版本。
    ///
    /// 一行只有一个「使用方式」：选命令行看命令行的版本，选应用就看这个。
    /// npm 通道的智能体可能同时装着桌面应用，这时它和上面的包版本是两回事。
    app_version: Option<String>,
}

fn command(program: impl AsRef<std::ffi::OsStr>, paths: &StoragePaths) -> Command {
    let mut command = Command::new(program);
    #[cfg(windows)]
    command.creation_flags(0x08000000);
    let tmp = paths.tmp();
    command
        .current_dir(paths.probe_workspace())
        .envs(os_core::network::child_proxy_environment())
        .env("npm_config_cache", paths.npm_cache())
        .env("TEMP", &tmp)
        .env("TMP", &tmp)
        .env("TMPDIR", &tmp)
        .kill_on_drop(true);
    command
}

async fn output(mut command: Command, seconds: u64) -> Result<Output, String> {
    tokio::time::timeout(Duration::from_secs(seconds), command.output())
        .await
        .map_err(|_| "操作超时，请重试。".to_string())?
        .map_err(|error| error.to_string())
}

fn winget(paths: &StoragePaths, action: &str, id: &str) -> Command {
    let mut command = command("winget.exe", paths);
    command.args([
        action,
        "--id",
        id,
        "--exact",
        "--source",
        "winget",
        "--disable-interactivity",
    ]);
    command
}

fn winget_versions(text: &str, id: &str) -> (Option<String>, Option<String>) {
    for line in text.lines() {
        let mut fields = line.split_whitespace();
        if fields.any(|field| field.eq_ignore_ascii_case(id)) {
            return (
                fields.next().and_then(version_token),
                fields.next().and_then(version_token),
            );
        }
    }
    (None, None)
}

fn version_token(word: &str) -> Option<String> {
    let word = word.trim_matches(|ch: char| matches!(ch, ',' | '(' | ')' | '[' | ']'));
    let word = word.strip_prefix('v').unwrap_or(word);
    version_parts(word).map(|_| word.to_string())
}

/// 桌面应用报的是文件版本，常常多带一段构建号（`4.0.0.10870`），而它自己界面上写的是
/// `4.0.0`。界面上按三段显示，跟用户看到的名牌对得上。
fn short_version(version: String) -> String {
    let (core, rest) = match version.split_once('-') {
        Some((core, rest)) => (core, Some(rest)),
        None => (version.as_str(), None),
    };
    let parts: Vec<&str> = core.split('.').collect();
    if parts.len() <= 3 {
        return version;
    }
    match rest {
        Some(rest) => format!("{}-{}", parts[..3].join("."), rest),
        None => parts[..3].join("."),
    }
}

fn version_parts(version: &str) -> Option<Vec<u64>> {
    let core = version.split(['-', '+']).next()?;
    let mut parts: Vec<u64> = core
        .split('.')
        .map(str::parse)
        .collect::<Result<_, _>>()
        .ok()?;
    if parts.len() < 2 {
        return None;
    }
    while parts.last() == Some(&0) {
        parts.pop();
    }
    Some(parts)
}

pub(crate) fn has_update(local: &str, remote: &str) -> bool {
    match (version_parts(local), version_parts(remote)) {
        (Some(local_parts), Some(remote_parts)) => {
            remote_parts > local_parts
                || (remote_parts == local_parts && local.contains('-') && !remote.contains('-'))
        }
        _ => false,
    }
}

fn text_version(output: Output) -> Option<String> {
    if !output.status.success() {
        return None;
    }
    [&output.stdout, &output.stderr]
        .into_iter()
        .find_map(|line| {
            String::from_utf8_lossy(line)
                .split_whitespace()
                .find_map(version_token)
        })
}

async fn cli_version(path: &Path, paths: &StoragePaths) -> Option<String> {
    let mut command = command(path, paths);
    command.arg("--version");
    output(command, 6).await.ok().and_then(text_version)
}

async fn desktop_version(path: &Path, paths: &StoragePaths) -> Option<String> {
    if !cfg!(windows) {
        return None;
    }
    let file = app_executable(path)?;
    let mut command = command("powershell.exe", paths);
    command.env("FIRSTLIGHT_VERSION_FILE", file).args([
        "-NoProfile",
        "-NonInteractive",
        "-Command",
        "(Get-Item -LiteralPath $env:FIRSTLIGHT_VERSION_FILE).VersionInfo.ProductVersion",
    ]);
    output(command, 6)
        .await
        .ok()
        .and_then(text_version)
        .map(short_version)
}

/// 应用目录里真正那个可执行文件。
///
/// 各家名字写法不同（`ZCode.exe`、`Qoder.exe`、`Code.exe`），写死名单会漏；先找和
/// 目录同名的，再退回体积最大的那个。卸载、修复、崩溃上报、提权辅助这些也是 exe，
/// 但它们报的版本不是用户在界面上看到的那个。
fn app_executable(path: &Path) -> Option<std::path::PathBuf> {
    const SKIP: [&str; 6] = ["unins", "uninstall", "repair", "elevate", "crash", "setup"];
    let stem = path.file_name()?.to_string_lossy().to_lowercase();
    let mut largest: Option<(u64, std::path::PathBuf)> = None;
    for entry in std::fs::read_dir(path).ok()?.flatten() {
        let file = entry.path();
        if !file
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"))
        {
            continue;
        }
        let name = file
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase();
        if SKIP.iter().any(|skip| name.contains(skip)) {
            continue;
        }
        if name == stem || name.starts_with(&stem) {
            return Some(file);
        }
        let size = entry.metadata().map(|meta| meta.len()).unwrap_or(0);
        if largest.as_ref().map_or(true, |(best, _)| size > *best) {
            largest = Some((size, file));
        }
    }
    largest.map(|(_, file)| file)
}

async fn npm_latest(package: &str) -> Option<String> {
    let client = os_core::network::http_client_builder()
        .ok()?
        .timeout(Duration::from_secs(8))
        .build()
        .ok()?;
    let url = format!(
        "https://registry.npmjs.org/{}/latest",
        package.replace('/', "%2f")
    );
    let metadata = client
        .get(url)
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?
        .json::<serde_json::Value>()
        .await
        .ok()?;
    version_token(metadata.get("version")?.as_str()?)
}

fn channel(entry: &AgentEntry, presence: Option<&AgentPresence>) -> InstallMethod {
    if entry.id == "qoder"
        && presence.is_some_and(|presence| presence.app.is_none() && presence.cli.is_some())
    {
        return InstallMethod::Winget {
            id: "Alibaba.QoderCLI",
        };
    }
    entry.install
}

/// 应用内更新只覆盖命令行。
///
/// winget 通道里带桌面应用的条目升级的是应用本身（Grok、WorkBuddy、Qoder、ZCode），
/// 它有自己的安装包与重启流程，后台静默升级会把用户正在用的应用换掉，交给应用自己更新。
/// npm 通道装的就是命令行；首次安装不受这条限制。
fn updating_cli_only(update: bool, entry: &AgentEntry, presence: Option<&AgentPresence>) -> bool {
    if !update {
        return true;
    }
    match presence {
        // 还没装过就谈不上更新，让安装流程去处理。
        None => true,
        Some(presence) => match channel(entry, Some(presence)) {
            InstallMethod::Npm { .. } => true,
            InstallMethod::Winget { .. } => presence.cli.is_some() && presence.app.is_none(),
        },
    }
}

pub async fn versions(
    entry: &AgentEntry,
    presence: Option<&AgentPresence>,
    paths: &StoragePaths,
) -> AgentVersions {
    let cli = presence.and_then(|presence| presence.cli.as_deref());
    let acp = presence.and_then(|presence| presence.acp.as_deref());
    let app = presence.and_then(|presence| presence.app.as_deref());
    // 设为「应用」的那一行看的是应用自己报的版本；npm 通道也可能装着桌面应用，
    // 这时它和包版本是两回事，要分开问。Store 装的在注册表里就带着版本，直接用，
    // 省一次起进程。
    let registered = presence.and_then(|presence| presence.app_version.as_deref());
    let app_version = match (registered, app) {
        (Some(version), _) => Some(short_version(version.to_string())),
        (None, Some(path)) => desktop_version(path, paths).await,
        (None, None) => None,
    };
    match channel(entry, presence) {
        InstallMethod::Npm { .. } => {
            let packages = npm_versions(entry, cli, acp, paths).await;
            // 更新列表只有一行：优先拿「真的有更新」的那个包，其次命令行，最后随便一个。
            let primary = packages
                .iter()
                .find(|package| {
                    package.update_available && package.local.is_some() && package.remote.is_some()
                })
                .or_else(|| packages.iter().find(|package| package.role == "cli"))
                .or_else(|| packages.first());
            AgentVersions {
                local: primary.and_then(|package| package.local.clone()),
                remote: primary.and_then(|package| package.remote.clone()),
                update_available: packages.iter().any(|package| package.update_available),
                packages,
                app_version,
            }
        }
        InstallMethod::Winget { id } if cfg!(windows) => {
            let (local, remote) = winget_pair(id, app_version.clone(), cli, paths).await;
            let update_available = local
                .as_deref()
                .zip(remote.as_deref())
                .is_some_and(|(local, remote)| has_update(local, remote));
            AgentVersions {
                // winget 通道装的就是桌面应用，它报的版本就是这个应用在本机的版本。
                app_version: app_version.or_else(|| local.clone()),
                local,
                remote,
                update_available,
                packages: Vec::new(),
            }
        }
        _ => AgentVersions {
            app_version,
            ..Default::default()
        },
    }
}

/// 装过的桌面应用或命令行报的版本，和 winget 源上的最新版本。
async fn winget_pair(
    id: &str,
    app_version: Option<String>,
    cli: Option<&Path>,
    paths: &StoragePaths,
) -> (Option<String>, Option<String>) {
    let (local, available) = output(winget(paths, "list", id), 12)
        .await
        .ok()
        .filter(|out| out.status.success())
        .map(|out| winget_versions(&String::from_utf8_lossy(&out.stdout), id))
        .unwrap_or_default();
    tokio::join!(
        async {
            match (local, app_version, cli) {
                (Some(local), _, _) => Some(local),
                (_, Some(app_version), _) => Some(app_version),
                (_, _, Some(path)) => cli_version(path, paths).await,
                _ => None,
            }
        },
        async {
            if available.is_some() {
                return available;
            }
            let out = output(winget(paths, "search", id), 12).await.ok()?;
            out.status
                .success()
                .then(|| winget_versions(&String::from_utf8_lossy(&out.stdout), id).0)
                .flatten()
        }
    )
}

/// npm 通道里每个包各算一次版本，远端查询并发跑。
///
/// 一个智能体可能有两个包（厂商 CLI + ACP 适配器），它们的版本各自往前走；
/// 只问第一个包会把适配器一直显示成「没有更新」。
async fn npm_versions(
    entry: &AgentEntry,
    cli: Option<&Path>,
    acp: Option<&Path>,
    paths: &StoragePaths,
) -> Vec<PackageVersions> {
    let rows = entry.npm_packages();
    let remotes: Vec<_> = rows
        .iter()
        .map(|row| {
            let name = row.name;
            tokio::spawn(async move { npm_latest(name).await })
        })
        .collect();
    let mut packages = Vec::with_capacity(rows.len());
    for (row, remote) in rows.into_iter().zip(remotes) {
        // CLI 用 `--version` 问（它自己知道报什么）；适配器是 ACP 服务端，`--version`
        // 会等 stdio 上的握手，只能读包目录里的 `package.json`。
        let local = if row.acp {
            // 适配器自己就是 ACP 服务端，读它包目录里的 package.json。
            npm_package_version(row.name, acp).or_else(|| npm_package_version(row.name, cli))
        } else {
            match cli {
                Some(path) => cli_version(path, paths)
                    .await
                    .or_else(|| npm_package_version(row.name, cli)),
                None => npm_package_version(row.name, cli),
            }
        };
        let remote = remote.await.ok().flatten();
        let update_available = local
            .as_deref()
            .zip(remote.as_deref())
            .is_some_and(|(local, remote)| has_update(local, remote));
        packages.push(PackageVersions {
            package: row.name,
            role: if row.acp { "acp" } else { "cli" },
            local,
            remote,
            update_available,
        });
    }
    packages
}

/// 读某个 npm 包自己的版本。
///
/// 不起进程：包目录里的 `package.json` 就是 npm 认定的版本，读文件既快又不用
/// 猜命令怎么调用。全局没装的适配器通常只在 npx 缓存里，`acp_core::npm` 一起找了。
fn npm_package_version(package: &str, program: Option<&Path>) -> Option<String> {
    acp_core::npm::find(package, program).map(|installed| installed.version)
}
/// 安装通道内的串行锁：npm 写的是同一个全局 prefix，winget 的安装程序本身互斥，
/// 同一条通道里同时跑两次会互相踩。
static NPM_INSTALL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
static WINGET_INSTALL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

pub async fn install(
    entry: &AgentEntry,
    presence: Option<&AgentPresence>,
    paths: &StoragePaths,
    update: bool,
) -> Result<(), String> {
    // 只更新命令行。桌面应用有自己的升级流程（重新拉安装包、签名校验、重启），
    // 在后台静默跑一遍 winget 会把用户正在用的应用换掉，所以这里直接挡回去。
    if !updating_cli_only(update, entry, presence) {
        return Err("这是桌面应用，请在它自己的界面里更新。".into());
    }
    // 锁按通道分：同通道排队，两条通道之间并行。这里等锁而不是拒绝，
    // 一次点好几个更新时第二个只会排队，不会报错。
    let method = channel(entry, presence);
    if matches!(method, InstallMethod::Winget { .. }) && !cfg!(windows) {
        return Err("这个智能体的应用内安装需要 Windows 和 WinGet。".into());
    }
    let queue = match method {
        InstallMethod::Npm { .. } => &NPM_INSTALL,
        InstallMethod::Winget { .. } => &WINGET_INSTALL,
    };
    let _guard = queue.lock().await;
    let command = match method {
        InstallMethod::Npm { packages } => {
            let npm =
                acp_core::resolve_program("npm").map_err(|_| "找不到 npm，请先安装 Node.js。")?;
            let mut command = command(npm, paths);
            command.args(["install", "--global", "--no-audit", "--no-fund"]);
            command.args(packages.iter().map(|package| format!("{package}@latest")));
            command
        }
        InstallMethod::Winget { id } if cfg!(windows) => {
            let mut command = winget(paths, if update { "upgrade" } else { "install" }, id);
            command.args([
                "--silent",
                "--accept-package-agreements",
                "--accept-source-agreements",
            ]);
            command
        }
        InstallMethod::Winget { .. } => {
            return Err("这个智能体的应用内安装需要 Windows 和 WinGet。".into())
        }
    };
    let out = output(command, 600).await?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let stdout = String::from_utf8_lossy(&out.stdout);
        let detail = [stderr.as_ref(), stdout.as_ref()]
            .into_iter()
            .find_map(|text| text.lines().rev().find(|line| !line.trim().is_empty()))
            .unwrap_or("安装程序没有返回详细信息");
        return Err(format!(
            "{}失败：{}",
            if update { "更新" } else { "安装" },
            crate::clip(detail, 250)
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{has_update, updating_cli_only, winget_versions};
    use std::path::PathBuf;

    use agent_catalog::{find as find_entry, AgentPresence};

    fn presence(cli: Option<&str>, app: Option<&str>) -> AgentPresence {
        AgentPresence {
            id: "probe",
            cli: cli.map(PathBuf::from),
            acp: None,
            missing: Vec::new(),
            app: app.map(PathBuf::from),
            app_version: None,
            bundled: false,
        }
    }

    #[test]
    fn zcode_uses_the_exact_winget_package_and_its_available_version() {
        let listing = "Name   Id                 Version  Available Source\n\
                       ZCode  ZhipuAI.ZCode.Beta  5.0.0    5.1.0    winget\n\
                       ZCode  ZhipuAI.ZCode       4.0.0    4.1.2    winget";
        assert_eq!(
            winget_versions(listing, "ZhipuAI.ZCode"),
            (Some("4.0.0".into()), Some("4.1.2".into()))
        );
        assert_eq!(
            winget_versions("ZCode  ZhipuAI.ZCode  4.1.2  winget", "ZhipuAI.ZCode"),
            (Some("4.1.2".into()), None)
        );
    }

    #[test]
    fn update_does_not_offer_older_or_equivalent_versions() {
        assert!(has_update("4.0.0", "4.1.2"));
        assert!(has_update("4.1.2-beta.1", "4.1.2"));
        assert!(!has_update("4.1.2", "4.0.0"));
        assert!(!has_update("4.1.2.0", "4.1.2"));
    }

    #[test]
    fn only_command_lines_are_updated_in_app() {
        let zcode = find_entry("zcode").expect("zcode 在目录里");
        let codex = find_entry("codex").expect("codex 在目录里");
        let qoder = find_entry("qoder").expect("qoder 在目录里");
        let app = presence(None, Some(r"C:\Users\me\AppData\Local\Programs\ZCode"));
        let cli = presence(Some(r"C:\nvm4w\nodejs\codex.cmd"), None);

        // 桌面应用：首次安装照旧，更新交回应用自己。
        assert!(updating_cli_only(false, zcode, Some(&app)));
        assert!(!updating_cli_only(true, zcode, Some(&app)));
        // 命令行：照常更新。
        assert!(updating_cli_only(true, codex, Some(&cli)));
        // Qoder 只有命令行时走 QoderCLI 包；装上桌面应用后同样交回应用。
        assert!(updating_cli_only(true, qoder, Some(&cli)));
        assert!(!updating_cli_only(
            true,
            qoder,
            Some(&presence(
                Some(r"C:\nvm4w\nodejs\qoder.cmd"),
                Some(r"C:\Users\me\AppData\Local\Programs\Qoder"),
            ))
        ));
        // 什么也没检测到时没有「更新」可谈，不挡安装流程。
        assert!(updating_cli_only(true, zcode, None));
    }

    #[test]
    fn the_app_executable_skips_helpers() {
        let dir = std::env::temp_dir().join(format!("firstlight-app-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("resources")).expect("建临时目录");
        for file in ["Uninstall Qoder.exe", "resources\\elevate.exe", "Qoder.exe"] {
            std::fs::write(dir.join(file), b"").expect("写临时文件");
        }
        let found = super::app_executable(&dir).expect("找到主程序");
        assert_eq!(found.file_name().unwrap(), "Qoder.exe");

        // 名字对不上时退回体积最大的那个，仍然不把卸载程序当成应用。
        let other = dir.join("Other");
        std::fs::create_dir_all(&other).expect("建子目录");
        std::fs::write(other.join("Crash Reporter.exe"), b"1234567890").expect("写文件");
        std::fs::write(other.join("Code.exe"), b"1").expect("写文件");
        assert_eq!(
            super::app_executable(&other)
                .expect("找到主程序")
                .file_name()
                .unwrap(),
            "Code.exe"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn app_version_shows_what_the_app_shows() {
        // 文件版本多带一段构建号，应用自己的界面上只写三段。
        assert_eq!(super::short_version("4.0.0.10870".into()), "4.0.0");
        assert_eq!(super::short_version("0.6.1.0".into()), "0.6.1");
        // 本来就是三段的原样保留，别把 2.1.335 截成 2.1.3。
        assert_eq!(super::short_version("2.1.335".into()), "2.1.335");
        assert_eq!(super::short_version("1.2.3-beta.4".into()), "1.2.3-beta.4");
    }
}
