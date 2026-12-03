use std::path::Path;
use std::time::Duration;

use rusqlite::{params, Connection};

use crate::{busy, Session};

pub struct SessionStore(Connection);

impl SessionStore {
    pub fn open(path: &Path) -> Result<Self, String> {
        let conn = Connection::open(path).map_err(storage_error)?;
        conn.busy_timeout(Duration::from_secs(3))
            .map_err(storage_error)?;
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             CREATE TABLE IF NOT EXISTS conversations (
                id TEXT PRIMARY KEY NOT NULL,
                payload TEXT NOT NULL
             );",
        )
        .map_err(storage_error)?;
        Ok(Self(conn))
    }

    pub fn load(&self) -> Result<Vec<Session>, String> {
        let mut query = self
            .0
            .prepare("SELECT payload FROM conversations ORDER BY rowid DESC")
            .map_err(storage_error)?;
        let rows = query
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(storage_error)?;
        rows.map(|row| {
            let mut session: Session =
                serde_json::from_str(&row.map_err(storage_error)?).map_err(storage_error)?;
            if busy(&session.phase) {
                session.phase = "failed".into();
                session.notice = Some("上次运行在应用关闭时中断。".into());
            }
            session.orb = "breathing".into();
            session.enrich_tools();
            Ok(session)
        })
        .collect()
    }

    pub fn insert(&self, session: &Session) -> Result<(), String> {
        let payload = serde_json::to_string(session).map_err(storage_error)?;
        self.0
            .execute(
                "INSERT INTO conversations(id, payload) VALUES (?1, ?2)",
                params![session.id, payload],
            )
            .map_err(storage_error)?;
        Ok(())
    }

    pub fn save(&self, session: &Session) -> Result<(), String> {
        let payload = serde_json::to_string(session).map_err(storage_error)?;
        let updated = self
            .0
            .execute(
                "UPDATE conversations SET payload = ?2 WHERE id = ?1",
                params![session.id, payload],
            )
            .map_err(storage_error)?;
        if updated == 0 {
            return Err("对话已从本地存储移除。".into());
        }
        Ok(())
    }

    pub fn delete(&self, id: &str) -> Result<(), String> {
        self.0
            .execute("DELETE FROM conversations WHERE id = ?1", [id])
            .map_err(storage_error)?;
        Ok(())
    }
}

fn storage_error(error: impl std::fmt::Display) -> String {
    format!("无法访问本地对话存储：{error}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transaction_history_survives_reopen_and_delete() {
        let directory = std::env::temp_dir().join(format!(
            "firstlight-session-store-{}-{}",
            std::process::id(),
            crate::now_ms(),
        ));
        std::fs::create_dir(&directory).unwrap();
        let path = directory.join("conversations.sqlite3");
        let mut session = Session::new("test".into(), "workspace".into(), "claude".into());
        {
            let store = SessionStore::open(&path).unwrap();
            store.insert(&session).unwrap();
            session.push_message("user", "测试消息");
            session.draft = "未发送草稿".into();
            session.acp_session_id = Some("engine-session".into());
            session.phase = "composing".into();
            session.turn_id = Some("running-turn".into());
            session.connected = true;
            store.save(&session).unwrap();
        }
        {
            let store = SessionStore::open(&path).unwrap();
            let records = store.load().unwrap();
            assert_eq!(records.len(), 1);
            let restored = &records[0];
            assert_eq!(restored.messages[0].text, "测试消息");
            assert_eq!(restored.draft, "未发送草稿");
            assert_eq!(restored.acp_session_id.as_deref(), Some("engine-session"));
            assert_eq!(restored.phase, "failed");
            assert!(restored.turn_id.is_none() && !restored.connected);
            store.delete(&session.id).unwrap();
            assert!(store.save(&session).is_err());
        }
        assert!(SessionStore::open(&path)
            .unwrap()
            .load()
            .unwrap()
            .is_empty());
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(directory).unwrap();
    }
}
