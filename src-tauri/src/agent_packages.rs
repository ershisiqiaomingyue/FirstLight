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

pub async fn install(
    entry: &AgentEntry,
    presence: Option<&AgentPresence>,
    paths: &StoragePaths,
    update: bool,
) -> Result<(), String> {
    static INSTALL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
    let _guard = INSTALL
        .try_lock()
        .map_err(|_| "已有智能体安装或更新正在进行。".to_string())?;
    let command = match channel(entry, presence) {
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
    use super::{has_update, winget_versions};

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
}
