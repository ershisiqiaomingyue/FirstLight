use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// FirstLight 管理的目录都从同一个发行通道根目录派生。
pub struct StoragePaths {
    root: PathBuf,
}

impl StoragePaths {
    pub fn initialize(home: &Path, development: bool) -> io::Result<Self> {
        let channel = if development { "dev" } else { "release" };
        let paths = Self {
            root: home.join(".fl").join(channel),
        };
        for dir in [
            paths.root.join("config"),
            paths.root.join("sessions"),
            paths.root.join("plugins"),
            paths.root.join("artifacts"),
            paths.default_workspace(),
            paths.probe_workspace(),
            paths.webview_profile(),
            paths.npm_cache(),
            paths.tmp(),
            paths.root.join("logs"),
        ] {
            fs::create_dir_all(&dir).map_err(|error| {
                io::Error::new(error.kind(), format!("无法创建 {}：{error}", dir.display()))
            })?;
        }
        Ok(paths)
    }

    pub fn engine_store(&self) -> PathBuf {
        self.root.join("config").join("engines.json")
    }

    pub fn network_settings(&self) -> PathBuf {
        self.root.join("config").join("network.json")
    }

    pub fn ssh_connections(&self) -> PathBuf {
        self.root.join("config").join("ssh.json")
    }

    pub fn session_store(&self) -> PathBuf {
        self.root.join("sessions").join("conversations.sqlite3")
    }

    pub fn webview_profile(&self) -> PathBuf {
        self.root.join("webview")
    }

    pub fn default_workspace(&self) -> PathBuf {
        self.root.join("workspaces").join("default")
    }

    pub fn probe_workspace(&self) -> PathBuf {
        self.root.join("run").join("probes")
    }

    pub fn npm_cache(&self) -> PathBuf {
        self.root.join("cache").join("npm")
    }

    pub fn tmp(&self) -> PathBuf {
        self.root.join("tmp")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn development_and_release_have_independent_storage() -> io::Result<()> {
        let home = std::env::temp_dir().join(format!("firstlight-storage-{}", std::process::id()));
        fs::create_dir(&home)?;
        let result = (|| {
            let dev = StoragePaths::initialize(&home, true)?;
            let release = StoragePaths::initialize(&home, false)?;
            assert_eq!(dev.root, home.join(".fl/dev"));
            assert_eq!(release.root, home.join(".fl/release"));
            for paths in [&dev, &release] {
                for dir in [
                    "sessions",
                    "plugins",
                    "artifacts",
                    "webview",
                    "workspaces/default",
                    "run/probes",
                    "cache/npm",
                    "tmp",
                    "logs",
                ] {
                    assert!(paths.root.join(dir).is_dir(), "目录缺失：{dir}");
                }
            }
            fs::write(dev.engine_store(), b"development only")?;
            let reopened = StoragePaths::initialize(&home, true)?;
            assert_eq!(fs::read(reopened.engine_store())?, b"development only");
            assert!(!release.engine_store().exists());
            Ok(())
        })();
        fs::remove_dir_all(&home)?;
        result
    }
}
