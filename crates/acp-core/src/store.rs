//! 引擎档案持久化。
//!
//! 存储格式为纯 JSON;密钥不落明文(§6.3):env 里只允许非敏感覆盖,
//! 认证一律走引擎自身配置 / 环境变量 / 协议 `authenticate`。

use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::profile::EngineProfile;

const STORE_VERSION: u32 = 1;

#[derive(Debug, Serialize, Deserialize)]
struct StoredEngines {
    version: u32,
    engines: Vec<EngineProfile>,
}

/// 基于文件的引擎档案存储。
pub struct EngineStore {
    path: PathBuf,
}

impl EngineStore {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// 读取全部档案;文件缺失视为空表。
    pub fn load(&self) -> io::Result<Vec<EngineProfile>> {
        match std::fs::read(&self.path) {
            Ok(bytes) => {
                let stored: StoredEngines = serde_json::from_slice(&bytes).map_err(|error| {
                    io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("engines.json 解析失败: {error}"),
                    )
                })?;
                Ok(stored.engines)
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(error) => Err(error),
        }
    }

    /// 原子写入全量档案(先写临时文件再 rename)。
    pub fn save(&self, engines: &[EngineProfile]) -> io::Result<()> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let stored = StoredEngines {
            version: STORE_VERSION,
            engines: engines.to_vec(),
        };
        let bytes = serde_json::to_vec_pretty(&stored)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error.to_string()))?;
        let tmp = self.path.with_extension("json.tmp");
        std::fs::write(&tmp, &bytes)?;
        // Windows 上 rename 目标存在会失败,先移除旧文件。
        if self.path.exists() {
            let _ = std::fs::remove_file(&self.path);
        }
        std::fs::rename(&tmp, &self.path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::EngineProfile;

    #[test]
    fn round_trips_profiles() {
        let dir = tempfile_dir();
        let path = dir.join("engines.json");
        let store = EngineStore::new(&path);
        assert!(store.load().unwrap().is_empty());

        let mut profile = EngineProfile::new("dsh", "DSH", r"C:\bin\dsh.cmd").with_args(&["--profile", "acp"]);
        profile.workspace_root = Some(r"D:\ws".into());
        store.save(&[profile.clone()]).unwrap();

        let loaded = store.load().unwrap();
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0], profile);
        assert_eq!(loaded[0].args, vec!["--profile", "acp"]);
        cleanup(dir);
    }

    fn tempfile_dir() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("acp-core-store-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn cleanup(dir: PathBuf) {
        let _ = std::fs::remove_dir_all(dir);
    }
}
