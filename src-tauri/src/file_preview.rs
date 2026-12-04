//! 只读当前工作区里的一个文件，给对话右侧预览用。
//! 路径先规范化，再确认落在工作区里面，避免 `..` 读到外面。

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Serialize;

const MAX_TEXT_BYTES: usize = 256 * 1024;
const MAX_IMAGE_BYTES: usize = 1024 * 1024;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceFilePreview {
    pub path: String,
    pub name: String,
    pub kind: String,
    pub text: Option<String>,
    pub data_url: Option<String>,
    pub truncated: bool,
}

pub fn contained_file(workspace: &Path, requested: &str) -> Result<PathBuf, String> {
    let root = workspace
        .canonicalize()
        .map_err(|_| "工作区不存在".to_string())?;
    let raw = PathBuf::from(requested.trim());
    if raw.as_os_str().is_empty() {
        return Err("没有文件路径".into());
    }
    let joined = if raw.is_absolute() {
        raw
    } else {
        root.join(raw)
    };
    let file = joined
        .canonicalize()
        .map_err(|_| "找不到这个文件".to_string())?;
    if !file.starts_with(&root) {
        return Err("只能预览当前工作区里的文件".into());
    }
    if !file.is_file() {
        return Err("这不是文件".into());
    }
    Ok(file)
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceEntry {
    pub name: String,
    pub path: String,
    pub kind: String,
}

fn contained_directory(root: &Path, requested: &str) -> Result<PathBuf, String> {
    let trimmed = requested.trim();
    let target = if trimmed.is_empty() {
        root.to_path_buf()
    } else {
        let raw = PathBuf::from(trimmed);
        let joined = if raw.is_absolute() {
            raw
        } else {
            root.join(raw)
        };
        joined
            .canonicalize()
            .map_err(|_| "找不到这个位置".to_string())?
    };
    if !target.starts_with(root) {
        return Err("只能查看当前工作区里的位置".into());
    }
    if !target.is_dir() {
        return Err("这不是文件夹".into());
    }
    Ok(target)
}

pub fn list_entries(workspace: &Path, requested: &str) -> Result<Vec<WorkspaceEntry>, String> {
    let root = workspace
        .canonicalize()
        .map_err(|_| "工作区不存在".to_string())?;
    let dir = contained_directory(&root, requested)?;
    let mut entries = Vec::new();
    for item in fs::read_dir(&dir).map_err(|error| format!("打不开这个位置：{error}"))? {
        let item = match item {
            Ok(item) => item,
            Err(_) => continue,
        };
        let canonical = match item.path().canonicalize() {
            Ok(path) => path,
            Err(_) => continue,
        };
        if !canonical.starts_with(&root) {
            continue;
        }
        let kind = if canonical.is_dir() {
            "dir"
        } else if canonical.is_file() {
            "file"
        } else {
            continue;
        };
        let path = canonical
            .strip_prefix(&root)
            .unwrap_or(canonical.as_path())
            .components()
            .map(|component| component.as_os_str().to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("/");
        entries.push(WorkspaceEntry {
            name: item.file_name().to_string_lossy().into_owned(),
            path,
            kind: kind.into(),
        });
        if entries.len() >= 400 {
            break;
        }
    }
    entries.sort_by(|left, right| {
        let rank = |kind: &str| if kind == "dir" { 0 } else { 1 };
        rank(&left.kind)
            .cmp(&rank(&right.kind))
            .then_with(|| left.name.to_lowercase().cmp(&right.name.to_lowercase()))
    });
    Ok(entries)
}

#[tauri::command]
pub fn list_workspace_entries(
    workspace: String,
    path: String,
) -> Result<Vec<WorkspaceEntry>, String> {
    list_entries(Path::new(&workspace), &path)
}

pub fn read_preview(workspace: &Path, requested: &str) -> Result<WorkspaceFilePreview, String> {
    let file = contained_file(workspace, requested)?;
    let name = file
        .file_name()
        .map(|value| value.to_string_lossy().into_owned())
        .unwrap_or_else(|| "文件".into());
    let path = file.to_string_lossy().into_owned();
    let extension = file
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if let Some(mime) = image_mime(&extension) {
        let bytes = fs::read(&file).map_err(|error| format!("读取失败：{error}"))?;
        if bytes.len() > MAX_IMAGE_BYTES {
            return Ok(WorkspaceFilePreview {
                path,
                name,
                kind: "image".into(),
                text: None,
                data_url: None,
                truncated: true,
            });
        }
        return Ok(WorkspaceFilePreview {
            path,
            name,
            kind: "image".into(),
            text: None,
            data_url: Some(format!("data:{mime};base64,{}", base64(&bytes))),
            truncated: false,
        });
    }
    if extension == "pdf" {
        return Ok(WorkspaceFilePreview {
            path,
            name,
            kind: "pdf".into(),
            text: None,
            data_url: None,
            truncated: false,
        });
    }
    if media_extension(&extension) {
        return Ok(WorkspaceFilePreview {
            path,
            name,
            kind: "media".into(),
            text: None,
            data_url: None,
            truncated: false,
        });
    }
    let bytes = fs::read(&file).map_err(|error| format!("读取失败：{error}"))?;
    if bytes.contains(&0) {
        return Ok(WorkspaceFilePreview {
            path,
            name,
            kind: "binary".into(),
            text: None,
            data_url: None,
            truncated: false,
        });
    }
    let truncated = bytes.len() > MAX_TEXT_BYTES;
    let kept = if truncated {
        &bytes[..MAX_TEXT_BYTES]
    } else {
        bytes.as_slice()
    };
    let text = String::from_utf8_lossy(kept).into_owned();
    Ok(WorkspaceFilePreview {
        path,
        name,
        kind: "text".into(),
        text: Some(text),
        data_url: None,
        truncated,
    })
}

fn image_mime(extension: &str) -> Option<&'static str> {
    Some(match extension {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "bmp" => "image/bmp",
        "svg" => "image/svg+xml",
        "ico" => "image/x-icon",
        "avif" => "image/avif",
        _ => return None,
    })
}

fn media_extension(extension: &str) -> bool {
    matches!(
        extension,
        "mp3"
            | "wav"
            | "m4a"
            | "aac"
            | "ogg"
            | "oga"
            | "flac"
            | "opus"
            | "mp4"
            | "m4v"
            | "mov"
            | "webm"
    )
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileOpener {
    pub id: String,
    pub label: String,
    pub icon_data_url: Option<String>,
}

struct InstalledOpener {
    id: &'static str,
    label: &'static str,
    executable: PathBuf,
}

fn push_file(
    found: &mut Vec<InstalledOpener>,
    id: &'static str,
    label: &'static str,
    path: PathBuf,
) {
    if path.is_file() {
        found.push(InstalledOpener {
            id,
            label,
            executable: path,
        });
    }
}

fn first_jetbrains(root: &Path, folder_prefix: &str, exe: &str) -> Option<PathBuf> {
    let jetbrains = root.join("JetBrains");
    let entries = fs::read_dir(jetbrains).ok()?;
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if !name
            .to_ascii_lowercase()
            .starts_with(&folder_prefix.to_ascii_lowercase())
        {
            continue;
        }
        let candidate = entry.path().join("bin").join(exe);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

pub fn installed_openers() -> Vec<FileOpener> {
    let openers = locate_openers();
    let icons = extract_opener_icons(&openers);
    openers
        .into_iter()
        .map(|opener| FileOpener {
            id: opener.id.into(),
            label: opener.label.into(),
            icon_data_url: icons.get(opener.id).cloned(),
        })
        .collect()
}

fn extract_opener_icons(openers: &[InstalledOpener]) -> HashMap<String, String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;

        let paths: Vec<_> = openers
            .iter()
            .map(|opener| {
                serde_json::json!({
                    "id": opener.id,
                    "path": opener.executable.to_string_lossy(),
                })
            })
            .collect();
        let Ok(paths) = serde_json::to_string(&paths) else {
            return HashMap::new();
        };
        let script = r#"
            $ErrorActionPreference = 'Stop'
            Add-Type -AssemblyName System.Drawing
            $items = ConvertFrom-Json -InputObject $env:FL_OPENER_ICONS
            $result = @()
            foreach ($item in $items) {
              try {
                $icon = [System.Drawing.Icon]::ExtractAssociatedIcon($item.path)
                if ($null -eq $icon) { continue }
                $stream = [System.IO.MemoryStream]::new()
                $icon.ToBitmap().Save($stream, [System.Drawing.Imaging.ImageFormat]::Png)
                $result += @{ id = $item.id; iconDataUrl = 'data:image/png;base64,' + [Convert]::ToBase64String($stream.ToArray()) }
                $stream.Dispose()
                $icon.Dispose()
              } catch {}
            }
            ConvertTo-Json -InputObject @($result) -Compress
        "#;
        let Ok(output) = Command::new("powershell.exe")
            .args([
                "-NoLogo",
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                script,
            ])
            .env("FL_OPENER_ICONS", paths)
            .creation_flags(0x08000000)
            .output()
        else {
            return HashMap::new();
        };
        if !output.status.success() {
            return HashMap::new();
        }
        let Ok(items) = serde_json::from_slice::<Vec<serde_json::Value>>(&output.stdout) else {
            return HashMap::new();
        };
        return items
            .into_iter()
            .filter_map(|item| {
                Some((
                    item.get("id")?.as_str()?.to_string(),
                    item.get("iconDataUrl")?.as_str()?.to_string(),
                ))
            })
            .collect();
    }
    #[cfg(not(windows))]
    {
        let _ = openers;
        HashMap::new()
    }
}

fn locate_openers() -> Vec<InstalledOpener> {
    let mut found = Vec::new();
    let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    let program_files = std::env::var_os("ProgramFiles").map(PathBuf::from);
    if let Some(root) = local.as_ref() {
        push_file(
            &mut found,
            "cursor",
            "Cursor",
            root.join(r"Programs\cursor\Cursor.exe"),
        );
        push_file(&mut found, "zed", "Zed", root.join(r"Programs\Zed\zed.exe"));
    }
    if let Some(root) = program_files.as_ref() {
        if let Some(path) = first_jetbrains(root, "IntelliJ IDEA", "idea64.exe") {
            push_file(&mut found, "idea", "IntelliJ IDEA", path);
        }
        if let Some(path) = first_jetbrains(root, "PyCharm", "pycharm64.exe") {
            push_file(&mut found, "pycharm", "PyCharm", path);
        }
        if let Some(path) = first_jetbrains(root, "WebStorm", "webstorm64.exe") {
            push_file(&mut found, "webstorm", "WebStorm", path);
        }
        push_file(
            &mut found,
            "studio",
            "Android Studio",
            root.join(r"Android\Android Studio\bin\studio64.exe"),
        );
        push_file(
            &mut found,
            "bash",
            "Git Bash",
            root.join(r"Git\git-bash.exe"),
        );
    }
    found
}

fn opener_executable(id: &str) -> Option<PathBuf> {
    locate_openers()
        .into_iter()
        .find(|opener| opener.id == id)
        .map(|opener| opener.executable)
}

#[tauri::command]
pub fn list_file_openers() -> Vec<FileOpener> {
    installed_openers()
}

#[tauri::command]
pub fn open_workspace_file(workspace: String, path: String, opener: String) -> Result<(), String> {
    let file = contained_file(Path::new(&workspace), &path)?;
    let file_text = file.to_string_lossy().to_string();
    let mut command = match opener.as_str() {
        "reveal" => {
            let parent = file
                .parent()
                .ok_or_else(|| "找不到文件所在文件夹".to_string())?;
            let mut cmd = std::process::Command::new("explorer");
            cmd.arg(parent);
            cmd
        }
        "default" => {
            let mut cmd = std::process::Command::new("cmd");
            cmd.arg("/C");
            cmd.arg(format!("start \"\" \"{file_text}\""));
            cmd
        }
        other => {
            let exe = opener_executable(other).ok_or_else(|| "没有找到这个程序".to_string())?;
            let mut cmd = std::process::Command::new(exe);
            cmd.arg(&file);
            cmd
        }
    };
    command
        .spawn()
        .map_err(|error| format!("打开失败：{error}"))?;
    Ok(())
}

#[tauri::command]
pub async fn preview_workspace_file(
    workspace: String,
    path: String,
) -> Result<WorkspaceFilePreview, String> {
    tokio::task::spawn_blocking(move || read_preview(std::path::Path::new(&workspace), &path))
        .await
        .map_err(|_| "读取文件失败".to_string())?
}

fn base64(bytes: &[u8]) -> String {
    const TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = chunk.get(1).copied().unwrap_or(0) as u32;
        let b2 = chunk.get(2).copied().unwrap_or(0) as u32;
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 63) as usize] as char);
        out.push(TABLE[((triple >> 12) & 63) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((triple >> 6) & 63) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(triple & 63) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{contained_file, list_entries};
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn preview_stays_inside_the_workspace() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!("firstlight-preview-{stamp}"));
        let nested = root.join("src");
        let outside = std::env::temp_dir().join(format!("firstlight-preview-out-{stamp}"));
        fs::create_dir_all(&nested).unwrap();
        fs::create_dir_all(&outside).unwrap();
        fs::write(nested.join("note.md"), "hello").unwrap();
        fs::write(outside.join("secret.txt"), "nope").unwrap();

        let inside = contained_file(&root, "src/note.md").unwrap();
        assert!(inside.ends_with("note.md"));
        assert!(contained_file(&root, &outside.join("secret.txt").to_string_lossy()).is_err());
        assert!(contained_file(&root, "src/../../secret.txt").is_err());

        let listed = list_entries(&root, "").unwrap();
        assert!(listed
            .iter()
            .any(|entry| entry.name == "src" && entry.kind == "dir"));
        let nested = list_entries(&root, "src").unwrap();
        assert!(nested
            .iter()
            .any(|entry| entry.name == "note.md" && entry.kind == "file"));
        assert!(list_entries(&root, "../").is_err());
        assert!(list_entries(&root, &outside.join("secret.txt").to_string_lossy()).is_err());

        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&outside);
    }
}
