//! 本机 npm 包定位：全局 prefix、pnpm 全局目录和 npx 缓存。
//!
//! 适配器问不出自己的版本（它起来就等 stdio 握手，`--version` 不会返回），
//! 所以版本只能读包目录里的 `package.json`。全局没装的时候，
//! `npx -y <包>` 下载的那份留在 npx 缓存里 —— 那就是实际会跑起来的代码，
//! 探测和版本显示都得认它，否则会出现「能对话，但界面说没装」的矛盾。

use std::path::{Path, PathBuf};

/// 本机某个 npm 包的一份安装。
#[derive(Debug, Clone)]
pub struct InstalledPackage {
    /// 包目录本身，即 `<root>\node_modules\<包>`。
    pub dir: PathBuf,
    /// `package.json` 里写的版本。
    pub version: String,
}

/// 找本机装着的 `package`：先看全局，再看 npx 缓存里最新的那份。
///
/// `program` 是这条通道已知的可执行文件（它的同级目录就是一个全局 prefix），
/// 没有就传 `None`，仍然会查 PATH 和已知的全局目录。
pub fn find(package: &str, program: Option<&Path>) -> Option<InstalledPackage> {
    roots(program)
        .into_iter()
        .find_map(|root| read_package(&root, package))
        .or_else(|| {
            // 缓存里留着多个历史版本，取最新的一份当实际会跑的版本。
            npx_roots()
                .into_iter()
                .filter_map(|root| read_package(&root, package))
                .max_by(|left, right| compare(&left.version, &right.version))
        })
}

/// 包目录：只关心「在哪」，不关心版本。
pub fn package_dir(package: &str) -> Option<PathBuf> {
    find(package, None).map(|installed| installed.dir)
}

/// 可能装着这个包的 `node_modules` 上层目录。
fn roots(program: Option<&Path>) -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = Vec::new();
    if let Some(dir) = program.and_then(Path::parent) {
        roots.push(dir.to_path_buf());
    }
    // 适配器自带的依赖就装在自己目录里（`codex-acp` 把 `@openai/codex` 打在
    // 它的 `node_modules` 下），全局没装时只能从这里往下找。
    if let Some(dir) = program.filter(|dir| dir.is_dir()) {
        roots.push(dir.to_path_buf());
    }
    // 命令解析知道 PATH 和 npm / pnpm 的全局目录，直接复用同一套位置。
    roots.extend(crate::profile::probe_dirs());
    if let Some(home) = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")) {
        let home = PathBuf::from(home);
        roots.push(home.join("AppData").join("Roaming").join("npm"));
        roots.push(home.join(".npm-global").join("lib"));
    }
    roots.extend(pnpm_global_dirs());
    roots.dedup();
    roots
}

/// pnpm 的全局包在 `pnpm\global\<版本号>\node_modules`，版本号会变，得扫。
fn pnpm_global_dirs() -> Vec<PathBuf> {
    let Some(local) = std::env::var_os("LOCALAPPDATA") else {
        return Vec::new();
    };
    let global = PathBuf::from(local).join("pnpm").join("global");
    let Ok(entries) = std::fs::read_dir(global) else {
        return Vec::new();
    };
    entries.flatten().map(|entry| entry.path()).collect()
}

/// npx 缓存的每个条目都是一个独立的 `node_modules` 上层目录。
fn npx_roots() -> Vec<PathBuf> {
    let Some(local) = std::env::var_os("LOCALAPPDATA") else {
        return Vec::new();
    };
    let cache = PathBuf::from(local).join("npm-cache").join("_npx");
    let Ok(entries) = std::fs::read_dir(cache) else {
        return Vec::new();
    };
    entries.flatten().map(|entry| entry.path()).collect()
}

/// 从 `<root>\node_modules\<包>\package.json` 读出一份安装。
fn read_package(root: &Path, package: &str) -> Option<InstalledPackage> {
    let dir = root.join("node_modules").join(package);
    let text = std::fs::read_to_string(dir.join("package.json")).ok()?;
    let manifest: serde_json::Value = serde_json::from_str(&text).ok()?;
    // 同名才算：路径拼错时不能把别人的版本当成它的。
    if manifest.get("name").and_then(|name| name.as_str()) != Some(package) {
        return None;
    }
    let version = manifest.get("version")?.as_str()?.trim();
    let version = version.strip_prefix('v').unwrap_or(version);
    if parts(version).is_none() {
        return None;
    }
    Some(InstalledPackage {
        dir,
        version: version.to_string(),
    })
}

/// 版本比较用的数字段：`1.2.3` → `[1, 2, 3]`，预发布尾巴不参与比较。
fn parts(version: &str) -> Option<Vec<u64>> {
    let core = version.split(['-', '+']).next()?;
    let parts: Vec<u64> = core.split('.').map(str::parse).collect::<Result<_, _>>().ok()?;
    if parts.is_empty() {
        return None;
    }
    Some(parts)
}

fn compare(left: &str, right: &str) -> std::cmp::Ordering {
    match (parts(left), parts(right)) {
        (Some(left), Some(right)) => left.cmp(&right),
        _ => std::cmp::Ordering::Equal,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_package(root: &Path, package: &str, version: &str) {
        let dir = root.join("node_modules").join(package);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("package.json"),
            format!(r#"{{"name":"{package}","version":"{version}"}}"#),
        )
        .unwrap();
    }

    #[test]
    fn reads_the_version_from_a_package_manifest() {
        let root = std::env::temp_dir().join(format!("acp-core-npm-read-{}", std::process::id()));
        write_package(&root, "@scope/agent-acp", "1.4.2");
        let installed = read_package(&root, "@scope/agent-acp").unwrap();
        assert_eq!(installed.version, "1.4.2");
        assert_eq!(installed.dir, root.join("node_modules").join("@scope/agent-acp"));
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn ignores_a_directory_that_is_not_the_same_package() {
        let root = std::env::temp_dir().join(format!("acp-core-npm-mismatch-{}", std::process::id()));
        write_package(&root, "other-acp", "1.0.0");
        assert!(read_package(&root, "wanted-acp").is_none());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn newer_version_wins_between_cached_copies() {
        assert_eq!(compare("0.9.0", "0.10.0"), std::cmp::Ordering::Less);
        assert_eq!(compare("2.13.0", "2.13.0-beta.1"), std::cmp::Ordering::Equal);
    }
}
