use serde::Serialize;
use serde_json::Value;
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

const DIR: &str = "dsh-observer";
const PAGE_BYTES: u64 = 512 * 1024;
const MAX_RECORD_BYTES: u64 = 16 * 1024 * 1024;

fn directory(engine_store: &Path) -> PathBuf {
    engine_store.with_file_name(DIR)
}

pub fn has_live_jobs(engine_store: &Path) -> bool {
    fs::metadata(
        directory(engine_store)
            .join("events")
            .join("observer.jobs-active"),
    )
    .and_then(|metadata| metadata.modified())
    .ok()
    .and_then(|modified| modified.elapsed().ok())
    .is_some_and(|elapsed| elapsed < std::time::Duration::from_secs(3))
}

pub fn configure(profile: &mut acp_core::EngineProfile, engine_store: &Path) -> Result<(), String> {
    let dir = directory(engine_store);
    let plugin = dir.join("observer.mjs");
    let patch = dir.join("observer.yml");
    fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
    fs::write(&plugin, include_str!("dsh-observer.mjs")).map_err(|error| error.to_string())?;
    let name = serde_json::to_string(&plugin.to_string_lossy().replace('\\', "/"))
        .map_err(|error| error.to_string())?;
    fs::write(
        &patch,
        format!("- insert:\n    - id: firstlight-observer\n      name: {name}\n"),
    )
    .map_err(|error| error.to_string())?;
    crate::dsh_models::apply_overlay_arg(&mut profile.args, Some(&patch), &patch);
    profile.env.insert(
        "FIRSTLIGHT_DSH_EVENT_DIR".into(),
        dir.join("events").to_string_lossy().into_owned(),
    );
    Ok(())
}

pub fn disable(profile: &mut acp_core::EngineProfile, engine_store: &Path) {
    let patch = directory(engine_store).join("observer.yml");
    crate::dsh_models::apply_overlay_arg(&mut profile.args, None, &patch);
    profile.env.remove("FIRSTLIGHT_DSH_EVENT_DIR");
}

pub fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && !id.eq_ignore_ascii_case("observer")
        && id.as_bytes()[0].is_ascii_alphanumeric()
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}

pub fn verify_owner(engine_store: &Path, root: &str, id: &str) -> Result<(), String> {
    let mut current = id.to_string();
    let events = directory(engine_store).join("events");
    if !valid_id(root) {
        return Err("无效的 Harness 根会话 ID".into());
    }
    for _ in 0..32 {
        if !valid_id(&current) {
            break;
        }
        if current == root {
            return Ok(());
        }
        let Ok(parent) = fs::read_to_string(events.join(format!("{current}.parent"))) else {
            break;
        };
        current = parent;
    }
    Err("该子会话不属于当前对话".into())
}

pub fn request_stop(engine_store: &Path, owner: &str, job: &str) -> Result<(), String> {
    if !valid_id(owner) || !valid_id(job) {
        return Err("无效的 Harness 任务标识".into());
    }
    let events = directory(engine_store).join("events");
    fs::write(events.join(format!("{owner}.{job}.stop")), []).map_err(|error| error.to_string())
}

pub fn request_stop_child(engine_store: &Path, root: &str, child: &str) -> Result<(), String> {
    if root == child {
        return Err("请通过会话的停止按钮停止父会话".into());
    }
    verify_owner(engine_store, root, child)?;
    fs::write(
        directory(engine_store)
            .join("events")
            .join(format!("{child}.child-stop")),
        [],
    )
    .map_err(|error| error.to_string())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Page {
    next: u64,
    more: bool,
    records: Vec<Value>,
}

pub fn read(engine_store: &Path, id: &str, offset: u64) -> Result<Page, String> {
    use std::io::{BufRead, BufReader, ErrorKind};

    if !valid_id(id) {
        return Err("无效的 Harness 会话 ID".into());
    }
    let path = directory(engine_store)
        .join("events")
        .join(format!("{id}.jsonl"));
    let file = match fs::File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return Ok(Page {
                next: offset,
                more: false,
                records: Vec::new(),
            });
        }
        Err(error) => return Err(error.to_string()),
    };
    let length = file.metadata().map_err(|error| error.to_string())?.len();
    if offset > length {
        return Err("Harness 事件游标已失效，请重新打开会话".into());
    }
    let mut file = BufReader::new(file);
    file.seek(SeekFrom::Start(offset))
        .map_err(|error| error.to_string())?;
    let mut next = offset;
    let mut records = Vec::new();
    while next - offset < PAGE_BYTES {
        let mut line = Vec::new();
        (&mut file)
            .take(MAX_RECORD_BYTES + 1)
            .read_until(b'\n', &mut line)
            .map_err(|error| error.to_string())?;
        if line.len() as u64 > MAX_RECORD_BYTES {
            return Err("Harness 原生事件超过单条读取上限".into());
        }
        if line.last() != Some(&b'\n') {
            return Ok(Page {
                next,
                more: false,
                records,
            });
        }
        let record = serde_json::from_slice(&line).map_err(|error| error.to_string())?;
        next += line.len() as u64;
        records.push(record);
    }
    Ok(Page {
        next,
        more: next < length,
        records,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn only_reads_complete_records_and_verifies_child_ancestry() {
        let root =
            std::env::temp_dir().join(format!("firstlight-dsh-reader-{}", std::process::id()));
        let store = root.join("engines.json");
        let events = directory(&store).join("events");
        fs::create_dir_all(&events).unwrap();
        fs::write(events.join("child.parent"), "parent").unwrap();
        fs::write(events.join("parent.parent"), "root").unwrap();
        assert!(verify_owner(&store, "root", "child").is_ok());
        assert!(verify_owner(&store, "other", "child").is_err());
        assert!(verify_owner(&store, "root", "../child").is_err());

        let log = events.join("child.jsonl");
        fs::write(&log, b"{\"kind\":\"event\"}\n{\"kind\":").unwrap();
        let first = read(&store, "child", 0).unwrap();
        assert_eq!(first.records.len(), 1);
        fs::OpenOptions::new()
            .append(true)
            .open(&log)
            .unwrap()
            .write_all(b"\"child\"}\n")
            .unwrap();
        let next = read(&store, "child", first.next).unwrap();
        assert_eq!(next.records, vec![serde_json::json!({ "kind": "child" })]);
        assert!(read(&store, "child", next.next).unwrap().records.is_empty());
    }
}
