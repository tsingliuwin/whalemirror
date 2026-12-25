//! 上游浏览器端「client store」的文件等价物。
//!
//! 上游 web 客户端把若干界面状态各自整份 JSON 存进 localStorage（键名即
//! store 名，如 `dsh.sidebar-files.workspace-search.v1`），不落盘。rustdsh
//! 没有浏览器，把同一个键空间放进一个文件：
//! `{DSH_HOME|~/.dsh}/storages/client-store.json`——一个 JSON 对象，键是 store
//! 名（与上游相同），值是该 store 的整份 JSON 状态。读不回来（文件不存在、
//! 不是 JSON、不是对象）时一律当空文档，各 store 自己取默认值。

use std::io::Write as _;
use std::path::{Path, PathBuf};

use serde_json::Value;

/// 文件名（在 harness home 的 `storages/` 下）。
pub const CLIENT_STORE_FILE: &str = "client-store.json";

/// 文件页搜索偏好的 store 键（上游 `SEARCH_PREFERENCES_KEY`）：每个工作区根
/// 一个条目，见 [`crate::search_rules::SearchPreferenceBook`]。
pub const SIDEBAR_FILES_SEARCH_KEY: &str = "dsh.sidebar-files.workspace-search.v1";

/// 读整份文档。文件不存在、读不了、不是 JSON 或不是对象时返回空对象。
pub fn load_client_store(path: &Path) -> Value {
    let Ok(text) = std::fs::read_to_string(path) else {
        return Value::Object(serde_json::Map::new());
    };
    match serde_json::from_str::<Value>(&text) {
        Ok(value) if value.is_object() => value,
        _ => Value::Object(serde_json::Map::new()),
    }
}

/// 写整份文档：先写同目录下的临时文件再改名替换，免得写一半中断留下坏文件。
/// 父目录不存在时一并建。
pub fn save_client_store(path: &Path, document: &Value) -> std::io::Result<()> {
    let dir = path.parent().ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidInput, "no parent dir"))?;
    std::fs::create_dir_all(dir)?;
    let tmp = path.with_extension("json.tmp");
    {
        let mut file = std::fs::File::create(&tmp)?;
        let mut text = serde_json::to_string_pretty(document)?;
        text.push('\n');
        file.write_all(text.as_bytes())?;
        file.sync_all().ok();
    }
    std::fs::rename(&tmp, path)
}

/// 整份 client store 文档在内存里的持有者：某个 store 改了就整体写回。
#[derive(Debug)]
pub struct ClientStore {
    path: PathBuf,
    document: Value,
}

impl ClientStore {
    /// 打开 harness home 下的 `storages/client-store.json`（上游没有对应的
    /// 文件：那些状态只在浏览器的 localStorage 里）。
    pub fn open(home: &Path) -> Self {
        let path = home.join("storages").join(CLIENT_STORE_FILE);
        let document = load_client_store(&path);
        Self { path, document }
    }

    /// 整份文档（键是 store 名）。各 store 自己认领自己的键。
    pub fn document(&self) -> &Value {
        &self.document
    }

    /// 整份文档的可变借用：store 改完自己的键后调 [`Self::save`]。
    pub fn document_mut(&mut self) -> &mut Value {
        &mut self.document
    }

    /// 写回磁盘。失败只返回错误——改动已经在内存里生效，下次改动时再写。
    pub fn save(&self) -> std::io::Result<()> {
        save_client_store(&self.path, &self.document)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn missing_or_broken_files_load_as_an_empty_document() {
        let dir = std::env::temp_dir().join(format!("dsh-client-store-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join(CLIENT_STORE_FILE);
        assert_eq!(load_client_store(&path), json!({}));

        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&path, b"{ not json").unwrap();
        assert_eq!(load_client_store(&path), json!({}));
        std::fs::write(&path, b"[1, 2]").unwrap();
        assert_eq!(load_client_store(&path), json!({}), "不是对象的文档当空");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn documents_round_trip_through_the_file() {
        let dir = std::env::temp_dir().join(format!("dsh-client-store-save-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("nested").join(CLIENT_STORE_FILE);
        let doc = json!({ SIDEBAR_FILES_SEARCH_KEY: { "E:\\a": { "showHidden": true } }, "n": null });
        save_client_store(&path, &doc).unwrap();
        assert_eq!(load_client_store(&path), doc, "保存时建父目录");

        // 覆盖写：旧键不留、临时文件不留
        save_client_store(&path, &json!({ "x": 1 })).unwrap();
        assert_eq!(load_client_store(&path), json!({ "x": 1 }));
        assert!(!path.with_extension("json.tmp").exists());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_holder_reloads_what_it_saved_under_the_home() {
        let home = std::env::temp_dir().join(format!("dsh-client-store-home-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        let mut store = ClientStore::open(&home);
        assert_eq!(store.document(), &json!({}), "新装没有文件");

        store
            .document_mut()
            .as_object_mut()
            .unwrap()
            .insert("dsh.example.v1".into(), json!({ "a": [1, 2] }));
        store.save().unwrap();
        assert!(
            home.join("storages").join(CLIENT_STORE_FILE).is_file(),
            "落在 harness home 的 storages/ 下"
        );
        assert_eq!(ClientStore::open(&home).document(), store.document());
        let _ = std::fs::remove_dir_all(&home);
    }
}
