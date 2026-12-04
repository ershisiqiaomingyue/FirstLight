use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::AppHandle;

const RELEASE_API: &str =
    "https://api.github.com/repos/ershisiqiaomingyue/FirstLight/releases/latest";
const RELEASE_PAGE: &str = "https://github.com/ershisiqiaomingyue/FirstLight/releases/latest";

#[derive(Deserialize)]
struct Release {
    tag_name: String,
}

#[derive(Serialize)]
pub(crate) struct AppUpdate {
    local: String,
    remote: String,
}

#[tauri::command]
pub(crate) async fn check_app_update(app: AppHandle) -> Option<AppUpdate> {
    let client = os_core::network::http_client_builder()
        .ok()?
        .user_agent("FirstLight")
        .timeout(Duration::from_secs(8))
        .build()
        .ok()?;
    let release = client
        .get(RELEASE_API)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?
        .json::<Release>()
        .await
        .ok()?;
    let local = app.package_info().version.to_string();
    let remote = release.tag_name.trim_start_matches('v');
    crate::agent_packages::has_update(&local, remote).then(|| AppUpdate {
        local,
        remote: remote.into(),
    })
}

#[tauri::command]
pub(crate) fn open_app_release_page() -> Result<(), String> {
    #[cfg(target_os = "windows")]
    let mut command = {
        let mut command = std::process::Command::new("explorer.exe");
        command.arg(RELEASE_PAGE);
        command
    };
    #[cfg(target_os = "macos")]
    let mut command = {
        let mut command = std::process::Command::new("open");
        command.arg(RELEASE_PAGE);
        command
    };
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let mut command = {
        let mut command = std::process::Command::new("xdg-open");
        command.arg(RELEASE_PAGE);
        command
    };
    command.spawn().map_err(|error| error.to_string())?;
    Ok(())
}
