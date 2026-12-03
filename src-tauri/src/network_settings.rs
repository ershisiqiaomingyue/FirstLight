use std::{fs, io};

use os_core::network::{
    detect_local_proxies, set_http_proxy_settings, HttpProxySettings, LocalProxyCandidate,
};
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::storage::StoragePaths;

#[derive(Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkSettings {
    enabled: bool,
    proxy_url: String,
}

fn read(paths: &StoragePaths) -> Result<NetworkSettings, String> {
    match fs::read(paths.network_settings()) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(|error| error.to_string()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(NetworkSettings::default()),
        Err(error) => Err(error.to_string()),
    }
}

fn proxy_config(settings: &NetworkSettings) -> Result<HttpProxySettings, String> {
    HttpProxySettings::new(Some(settings.proxy_url.clone()), settings.enabled, true)
}

pub fn initialize(paths: &StoragePaths) -> Result<(), String> {
    set_http_proxy_settings(proxy_config(&read(paths)?)?)
}

#[tauri::command]
pub fn load_network_settings(paths: State<'_, StoragePaths>) -> Result<NetworkSettings, String> {
    read(&paths)
}

#[tauri::command]
pub async fn detect_network_proxies() -> Result<Vec<LocalProxyCandidate>, String> {
    let candidates = tokio::task::spawn_blocking(detect_local_proxies);
    #[cfg(windows)]
    let (candidates, clash_ports) = tokio::join!(candidates, windows_clash_ports());
    #[cfg(not(windows))]
    let candidates = candidates.await;
    let candidates = candidates.map_err(|error| error.to_string())?;
    #[cfg(windows)]
    let candidates = candidates
        .into_iter()
        .map(|mut candidate| {
            if let Ok(url) = tauri::Url::parse(&candidate.url) {
                let local = matches!(url.host_str(), Some("127.0.0.1" | "localhost" | "[::1]"));
                if let Some(name) = url
                    .port()
                    .and_then(|port| clash_ports.get(&port))
                    .filter(|_| local)
                {
                    candidate.label = format!("{name} · {}", candidate.label);
                }
            }
            candidate
        })
        .collect();
    Ok(candidates)
}

#[cfg(windows)]
async fn windows_clash_ports() -> std::collections::HashMap<u16, String> {
    let mut command = tokio::process::Command::new("powershell.exe");
    command.creation_flags(0x08000000).kill_on_drop(true).args([
        "-NoProfile", "-NonInteractive", "-Command",
        r#"
        $owners = @{}
        Get-Process -Name verge-mihomo,clash-verge,clash,mihomo -ErrorAction SilentlyContinue | ForEach-Object {
            $owners[[string]$_.Id] = switch ($_.ProcessName) {
                'verge-mihomo' { 'Clash Verge' }
                'clash-verge'  { 'Clash Verge' }
                'clash'        { 'Clash' }
                'mihomo'       { 'mihomo' }
            }
        }
        if ($owners.Count) {
            netstat.exe -ano -p TCP | ForEach-Object {
                if ($_ -match '^\s*TCP\s+(?:127\.0\.0\.1|0\.0\.0\.0|\[::1\]|\[::\]):(\d+)\s+\S+:0\s+\S+\s+(\d+)\s*$') {
                    $owner = $owners[$Matches[2]]
                    if ($owner) { "$($Matches[1])|$owner" }
                }
            }
        }
        "#,
    ]);
    let Ok(Ok(output)) =
        tokio::time::timeout(std::time::Duration::from_secs(5), command.output()).await
    else {
        return Default::default();
    };
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| {
            let (port, name) = line.split_once('|')?;
            Some((port.parse().ok()?, name.to_string()))
        })
        .collect()
}

#[tauri::command]
pub fn save_network_settings(
    paths: State<'_, StoragePaths>,
    mut settings: NetworkSettings,
) -> Result<NetworkSettings, String> {
    settings.proxy_url = settings.proxy_url.trim().to_string();
    let config = proxy_config(&settings)?;
    let bytes = serde_json::to_vec_pretty(&settings).map_err(|error| error.to_string())?;
    fs::write(paths.network_settings(), bytes).map_err(|error| error.to_string())?;
    set_http_proxy_settings(config)?;
    Ok(settings)
}
