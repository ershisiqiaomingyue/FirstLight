use std::{collections::HashSet, fs, io};

use remote_core::{russh_test_connection, SshConnectionConfig};
use tauri::State;

use crate::storage::StoragePaths;

fn normalize(mut connection: SshConnectionConfig) -> Result<SshConnectionConfig, String> {
    connection.id = connection.id.trim().into();
    connection.name = connection.name.trim().into();
    connection.host = connection.host.trim().into();
    connection.username = connection.username.trim().into();
    if connection.id.is_empty()
        || connection.name.is_empty()
        || connection.host.is_empty()
        || connection.username.is_empty()
        || connection.port == 0
    {
        return Err("请填写名称、主机、端口和用户名".into());
    }
    if connection.host.chars().any(char::is_whitespace)
        || connection.username.chars().any(char::is_whitespace)
    {
        return Err("主机和用户名不能包含空白".into());
    }
    for field in [
        &mut connection.private_key_path,
        &mut connection.known_hosts_path,
        &mut connection.default_root,
    ] {
        *field = field
            .take()
            .map(|path| path.trim().to_string())
            .filter(|path| !path.is_empty());
    }
    connection.strict_host_key = true;
    Ok(connection)
}

#[tauri::command]
pub fn load_ssh_connections(
    paths: State<'_, StoragePaths>,
) -> Result<Vec<SshConnectionConfig>, String> {
    match fs::read(paths.ssh_connections()) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(|error| error.to_string()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error.to_string()),
    }
}

#[tauri::command]
pub fn save_ssh_connections(
    paths: State<'_, StoragePaths>,
    connections: Vec<SshConnectionConfig>,
) -> Result<Vec<SshConnectionConfig>, String> {
    let connections = connections
        .into_iter()
        .map(normalize)
        .collect::<Result<Vec<_>, _>>()?;
    let mut seen = HashSet::new();
    if connections
        .iter()
        .any(|connection| !seen.insert(&connection.id))
    {
        return Err("SSH 主机标识重复".into());
    }
    let bytes = serde_json::to_vec_pretty(&connections).map_err(|error| error.to_string())?;
    fs::write(paths.ssh_connections(), bytes).map_err(|error| error.to_string())?;
    Ok(connections)
}

#[tauri::command]
pub async fn test_ssh_connection(
    connection: SshConnectionConfig,
    password: Option<String>,
) -> Result<(), String> {
    let connection = normalize(connection)?;
    tokio::task::spawn_blocking(move || {
        russh_test_connection(&connection, password.as_deref()).map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| error.to_string())?
}
