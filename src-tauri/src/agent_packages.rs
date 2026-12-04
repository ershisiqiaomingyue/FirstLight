use std::{path::Path, process::Output, time::Duration};

use agent_catalog::{AgentEntry, AgentPresence, InstallMethod};
use serde::Serialize;
use tokio::process::Command;

use crate::storage::StoragePaths;

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentVersions {
    local: Option<String>,
    remote: Option<String>,
    update_available: bool,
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
    let file = ["ZCode.exe", "WorkBuddy.exe", "Qoder.exe", "Qoder IDE.exe"]
        .into_iter()
        .map(|file| path.join(file))
        .find(|file| file.is_file())?;
    let mut command = command("powershell.exe", paths);
    command.env("FIRSTLIGHT_VERSION_FILE", file).args([
        "-NoProfile",
        "-NonInteractive",
        "-Command",
        "(Get-Item -LiteralPath $env:FIRSTLIGHT_VERSION_FILE).VersionInfo.ProductVersion",
    ]);
    output(command, 6).await.ok().and_then(text_version)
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
    let app = presence.and_then(|presence| presence.app.as_deref());
    let (local, remote) = match channel(entry, presence) {
        InstallMethod::Npm {
            packages: [package, ..],
        } => tokio::join!(
            async {
                match cli {
                    Some(path) => cli_version(path, paths).await,
                    None => None,
                }
            },
            npm_latest(package)
        ),
        InstallMethod::Winget { id } if cfg!(windows) => {
            let (local, available) = output(winget(paths, "list", id), 12)
                .await
                .ok()
                .filter(|out| out.status.success())
                .map(|out| winget_versions(&String::from_utf8_lossy(&out.stdout), id))
                .unwrap_or_default();
            tokio::join!(
                async {
                    match (local, app, cli) {
                        (Some(local), _, _) => Some(local),
                        (_, Some(path), _) => desktop_version(path, paths).await,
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
        _ => (None, None),
    };
    let update_available = local
        .as_deref()
        .zip(remote.as_deref())
        .is_some_and(|(local, remote)| has_update(local, remote));
    AgentVersions {
        local,
        remote,
        update_available,
    }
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
            missing: Vec::new(),
            app: app.map(PathBuf::from),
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
        assert!(!updating_cli_only(true, qoder, Some(&presence(
            Some(r"C:\nvm4w\nodejs\qoder.cmd"),
            Some(r"C:\Users\me\AppData\Local\Programs\Qoder"),
        ))));
        // 什么也没检测到时没有「更新」可谈，不挡安装流程。
        assert!(updating_cli_only(true, zcode, None));
    }
}
