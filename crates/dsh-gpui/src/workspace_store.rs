//! `~/.dsh/storages/workspace.json` 的读写面（与官方端共享同一份文档）。
//!
//! 域版本：官方 0.3 起 [`WORKSPACE_DOMAIN_VERSION`] = 3——工作区行不再带
//! `path`，改以 `defaultEnvironmentId` 指向 `tables.environments` 里的环境
//! 记录（`resources[]` 至少一项、首项为主目录）；v2（`path` 形行）仍可打开
//! （上游 `compatibleVersions: [2]`），官方启动时把每条 v2 行改写成 v3 形。
//!
//! 本模块读两形、写时跟随文档现形：已是 v3 的行保持 v3（成对维护它名下的
//! 环境记录——官方对「行指向的环境不存在」与「两个工作区指向同一环境」
//! 都按域不一致在启动时抛错），v2 行保持 v2（由官方升级）。

use serde_json::{json, Map, Value};

pub const WORKSPACE_DOMAIN_NAME: &str = "workspace";
/// 上游 `workspaceDomainSpec.version`。
pub const WORKSPACE_DOMAIN_VERSION: u64 = 3;
/// 上游 `workspaceDomainSpec.compatibleVersions`。
pub const WORKSPACE_DOMAIN_COMPATIBLE_VERSIONS: &[u64] = &[2];

/// 工作区（`tables.workspaces` 的一行的内存形）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkspaceInfo {
    pub id: String,
    pub title: String,
    pub path: String,
    pub session_ids: Vec<String>,
}

/// 文档不可写的原因。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WorkspaceStoreError {
    /// 单元戳不在本构建认识的版本集内（更新版本官方端写的文档）——不写，
    /// 避免按旧形覆盖不认识的字段。
    ForeignVersion(u64),
}

fn object_mut<'a>(value: &'a mut Value, key: &str) -> Option<&'a mut Map<String, Value>> {
    Some(value.get_mut(key)?.as_object_mut()?)
}

fn strings(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

fn text(value: Option<&Value>) -> Option<String> {
    value.and_then(Value::as_str).map(str::to_string)
}

/// 文档的单元戳（`unit.version`）。
pub fn domain_version(doc: &Value) -> Option<u64> {
    doc.get("unit")?.get("version")?.as_u64()
}

/// 文档能否由本构建解释（戳在当前版本或兼容集内）。
pub fn is_supported_version(doc: &Value) -> bool {
    domain_version(doc).is_some_and(|v| {
        v == WORKSPACE_DOMAIN_VERSION || WORKSPACE_DOMAIN_COMPATIBLE_VERSIONS.contains(&v)
    })
}

/// 新环境记录的 id（上游 `EnvironmentStore.newId`：uuid）。
pub fn new_environment_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

/// 空的 workspace 文档（上游当前域形：v3 + `environments` 表）。
pub fn empty_workspace_doc() -> Value {
    json!({
        "unit": { "name": WORKSPACE_DOMAIN_NAME, "version": WORKSPACE_DOMAIN_VERSION },
        "global": { "initialized": true, "workspaceIds": [], "archivedSessionIds": [], "pinnedSessionIds": [] },
        "tables": { "workspaces": {}, "environments": {} },
    })
}

/// 工作区行的主目录：v3 行经 `defaultEnvironmentId` 取环境的首个资源；
/// v2 行直接读 `path`。
pub fn workspace_path(doc: &Value, row: &Value) -> Option<String> {
    if let Some(env_id) = text(row.get("defaultEnvironmentId")) {
        let env = doc
            .get("tables")
            .and_then(|t| t.get("environments"))
            .and_then(|e| e.get(&env_id))?;
        return text(
            env.get("resources")
                .and_then(Value::as_array)
                .and_then(|r| r.first())
                .and_then(|r| r.get("path")),
        );
    }
    text(row.get("path"))
}

/// 按 `global.workspaceIds` 的顺序读出工作区表。
pub fn load_workspaces_from(doc: &Value) -> Vec<WorkspaceInfo> {
    let order = strings(doc.get("global").and_then(|g| g.get("workspaceIds")));
    let table = doc
        .get("tables")
        .and_then(|t| t.get("workspaces"))
        .and_then(Value::as_object);
    order
        .into_iter()
        .filter_map(|id| {
            let row = table?.get(&id)?;
            Some(WorkspaceInfo {
                id,
                title: text(row.get("title")).unwrap_or_default(),
                path: workspace_path(doc, row).unwrap_or_default(),
                session_ids: strings(row.get("sessionIds")),
            })
        })
        .collect()
}

fn put_environment(doc: &mut Value, env_id: &str, path: &str, now: &str) {
    let Some(tables) = object_mut(doc, "tables") else {
        return;
    };
    let environments = tables
        .entry("environments")
        .or_insert_with(|| Value::Object(Map::new()));
    let Some(environments) = environments.as_object_mut() else {
        return;
    };
    let entry = environments
        .entry(env_id.to_string())
        .or_insert_with(|| json!({ "resources": [], "createdAt": now }));
    if let Some(env) = entry.as_object_mut() {
        let resources = env
            .entry("resources")
            .or_insert_with(|| Value::Array(Vec::new()));
        let Some(resources) = resources.as_array_mut() else {
            return;
        };
        // 首个资源是主目录；其余（附加目录）原样保留
        let main = json!({ "kind": "dir", "path": path });
        if resources.is_empty() {
            resources.push(main);
        } else {
            resources[0] = main;
        }
        env.insert("updatedAt".into(), json!(now));
    }
}

/// 把内存工作区树写回文档：更新 `global.workspaceIds` 与
/// `tables.workspaces`，其余字段（归档集、置顶集、待决变更标记等）原样。
///
/// 行形跟随文档：文档是 v3 时新行写 v3 形（成对新建环境记录）；已是 v3
/// 的行保持 v3、已是 v2 的行保持 v2。工作区被移除后不再被任何行引用的
/// 环境记录一并清除（上游 `removeUnownedEnvironments` 同语义）。
pub fn apply_workspaces(
    doc: &mut Value,
    workspaces: &[WorkspaceInfo],
    now: &str,
) -> Result<(), WorkspaceStoreError> {
    let version = match domain_version(doc) {
        Some(v) if v == WORKSPACE_DOMAIN_VERSION || WORKSPACE_DOMAIN_COMPATIBLE_VERSIONS.contains(&v) => v,
        Some(v) => return Err(WorkspaceStoreError::ForeignVersion(v)),
        None => return Err(WorkspaceStoreError::ForeignVersion(0)),
    };
    let old_rows: Map<String, Value> = doc
        .get("tables")
        .and_then(|t| t.get("workspaces"))
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();

    if let Some(global) = object_mut(doc, "global") {
        global.insert(
            "workspaceIds".into(),
            Value::Array(
                workspaces
                    .iter()
                    .map(|w| Value::String(w.id.clone()))
                    .collect(),
            ),
        );
    }

    let mut rows = Map::new();
    let mut owned_environments: Vec<String> = Vec::new();
    for w in workspaces {
        let prev = old_rows.get(&w.id);
        let created_at = prev
            .and_then(|r| text(r.get("createdAt")))
            .unwrap_or_else(|| now.to_string());
        // 已有的行保持原形；新行按文档版本定形
        let v3 = match prev {
            Some(row) => row.get("defaultEnvironmentId").is_some(),
            None => version == WORKSPACE_DOMAIN_VERSION,
        };
        let row = if v3 {
            let env_id = prev
                .and_then(|r| text(r.get("defaultEnvironmentId")))
                .unwrap_or_else(new_environment_id);
            owned_environments.push(env_id.clone());
            put_environment(doc, &env_id, &w.path, now);
            let mut row = Map::new();
            row.insert("title".into(), json!(w.title));
            row.insert("defaultEnvironmentId".into(), json!(env_id));
            row.insert("sessionIds".into(), json!(w.session_ids));
            row.insert("createdAt".into(), json!(created_at));
            row.insert("updatedAt".into(), json!(now));
            row
        } else {
            let mut row = Map::new();
            row.insert("createdAt".into(), json!(created_at));
            row.insert("updatedAt".into(), json!(now));
            row.insert("path".into(), json!(w.path));
            row.insert("title".into(), json!(w.title));
            row.insert("sessionIds".into(), json!(w.session_ids));
            row
        };
        rows.insert(w.id.clone(), Value::Object(row));
    }

    let Some(tables) = object_mut(doc, "tables") else {
        return Ok(());
    };
    tables.insert("workspaces".into(), Value::Object(rows));
    // 清除无人引用的环境记录
    if let Some(environments) = tables.get_mut("environments").and_then(Value::as_object_mut) {
        environments.retain(|id, _| owned_environments.contains(id));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: &str = "2026-12-24T00:00:00.000Z";

    /// 本机官方端写出的 v2 文档形（`path` 行、无 environments 表）。
    fn v2_doc() -> Value {
        json!({
            "unit": { "name": "workspace", "version": 2 },
            "global": {
                "initialized": true,
                "workspaceIds": ["ws-b", "ws-a"],
                "archivedSessionIds": ["session-gone"],
                "pinnedSessionIds": []
            },
            "tables": {
                "workspaces": {
                    "ws-a": {
                        "createdAt": "2026-11-09T04:29:31.931Z",
                        "updatedAt": "2026-11-13T06:03:30.843Z",
                        "path": "E:\\proj\\alpha",
                        "title": "alpha",
                        "sessionIds": ["session-1"]
                    },
                    "ws-b": {
                        "createdAt": "2026-11-10T04:29:31.931Z",
                        "updatedAt": "2026-11-13T06:03:30.843Z",
                        "path": "E:\\proj\\beta",
                        "title": "beta",
                        "sessionIds": []
                    }
                }
            }
        })
    }

    /// 官方 0.3+ 启动改写后的 v3 文档形（`rewriteDirectoryRecords` 的产物）。
    fn v3_doc() -> Value {
        json!({
            "unit": { "name": "workspace", "version": 3 },
            "global": {
                "initialized": true,
                "workspaceIds": ["ws-a"],
                "archivedSessionIds": [],
                "pinnedSessionIds": ["session-1"]
            },
            "tables": {
                "workspaces": {
                    "ws-a": {
                        "title": "alpha",
                        "defaultEnvironmentId": "env-a",
                        "sessionIds": ["session-1", "session-2"],
                        "createdAt": "2026-11-09T04:29:31.931Z",
                        "updatedAt": "2026-11-13T06:03:30.843Z"
                    }
                },
                "environments": {
                    "env-a": {
                        "resources": [
                            { "kind": "dir", "path": "E:\\proj\\alpha" },
                            { "kind": "dir", "path": "E:\\proj\\alpha-sub" }
                        ],
                        "createdAt": "2026-11-09T04:29:31.931Z",
                        "updatedAt": "2026-11-13T06:03:30.843Z"
                    }
                }
            }
        })
    }

    #[test]
    fn reads_v2_rows_by_global_order() {
        let loaded = load_workspaces_from(&v2_doc());
        assert_eq!(
            loaded,
            vec![
                WorkspaceInfo {
                    id: "ws-b".into(),
                    title: "beta".into(),
                    path: "E:\\proj\\beta".into(),
                    session_ids: vec![]
                },
                WorkspaceInfo {
                    id: "ws-a".into(),
                    title: "alpha".into(),
                    path: "E:\\proj\\alpha".into(),
                    session_ids: vec!["session-1".into()]
                },
            ]
        );
    }

    #[test]
    fn reads_v3_rows_through_their_default_environment() {
        // 回归：官方升 v3 后行里没有 `path`——只读 `path` 会得到空路径，
        // 会话按目录归属分组随之失效。
        let loaded = load_workspaces_from(&v3_doc());
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].path, "E:\\proj\\alpha", "main directory is the first resource");
        assert_eq!(loaded[0].session_ids, ["session-1", "session-2"]);
        assert_eq!(
            workspace_path(&v3_doc(), &json!({ "defaultEnvironmentId": "env-missing" })),
            None,
            "a row naming a missing environment has no directory"
        );
    }

    #[test]
    fn writing_a_v3_document_keeps_v3_rows_and_pairs_environments() {
        let mut doc = v3_doc();
        let mut loaded = load_workspaces_from(&doc);
        // 改既有工作区（标题 + 会话）并新建一个工作区
        loaded[0].title = "alpha renamed".into();
        loaded.push(WorkspaceInfo {
            id: "ws-new".into(),
            title: "gamma".into(),
            path: "E:\\proj\\gamma".into(),
            session_ids: vec!["session-9".into()],
        });
        apply_workspaces(&mut doc, &loaded, NOW).unwrap();

        assert_eq!(domain_version(&doc), Some(3));
        // 既有行：保持 v3 形、环境 id 不变、createdAt 不变、无 `path` 键
        let row = &doc["tables"]["workspaces"]["ws-a"];
        assert_eq!(row["defaultEnvironmentId"], "env-a");
        assert_eq!(row["title"], "alpha renamed");
        assert_eq!(row["createdAt"], "2026-11-09T04:29:31.931Z");
        assert!(row.get("path").is_none());
        // 既有环境：主目录与 updatedAt 更新，附加目录保留
        let env = &doc["tables"]["environments"]["env-a"];
        assert_eq!(env["resources"][0], json!({ "kind": "dir", "path": "E:\\proj\\alpha" }));
        assert_eq!(env["resources"][1]["path"], "E:\\proj\\alpha-sub");
        assert_eq!(env["updatedAt"], NOW);
        // 新行：v3 形 + 成对的新环境记录
        let new_row = &doc["tables"]["workspaces"]["ws-new"];
        let new_env_id = text(new_row.get("defaultEnvironmentId")).expect("v3 row names an environment");
        assert!(new_row.get("path").is_none());
        assert_eq!(
            doc["tables"]["environments"][new_env_id.as_str()]["resources"][0]["path"],
            "E:\\proj\\gamma"
        );
        // 其余全局字段原样
        assert_eq!(doc["global"]["pinnedSessionIds"], json!(["session-1"]));
        assert_eq!(doc["global"]["workspaceIds"], json!(["ws-a", "ws-new"]));
        assert_eq!(
            load_workspaces_from(&doc)[1],
            WorkspaceInfo {
                id: "ws-new".into(),
                title: "gamma".into(),
                path: "E:\\proj\\gamma".into(),
                session_ids: vec!["session-9".into()],
            }
        );
    }

    #[test]
    fn writing_a_v2_document_keeps_v2_rows_for_the_official_upgrade() {
        let mut doc = v2_doc();
        let mut loaded = load_workspaces_from(&doc);
        loaded.push(WorkspaceInfo {
            id: "ws-new".into(),
            title: "gamma".into(),
            path: "E:\\proj\\gamma".into(),
            session_ids: vec![],
        });
        apply_workspaces(&mut doc, &loaded, NOW).unwrap();
        assert_eq!(domain_version(&doc), Some(2), "stamp is preserved");
        assert!(doc["tables"].get("environments").is_none(), "no environments table in a v2 unit");
        for id in ["ws-a", "ws-b", "ws-new"] {
            let row = &doc["tables"]["workspaces"][id];
            assert!(row.get("path").is_some() && row.get("defaultEnvironmentId").is_none(), "{id}");
        }
        assert_eq!(doc["tables"]["workspaces"]["ws-a"]["createdAt"], "2026-11-09T04:29:31.931Z");
        assert_eq!(doc["global"]["archivedSessionIds"], json!(["session-gone"]));
    }

    #[test]
    fn removing_a_workspace_drops_its_now_unowned_environment() {
        let mut doc = v3_doc();
        apply_workspaces(&mut doc, &[], NOW).unwrap();
        assert!(doc["tables"]["workspaces"].as_object().unwrap().is_empty());
        assert!(
            doc["tables"]["environments"].as_object().unwrap().is_empty(),
            "upstream removeUnownedEnvironments deletes it at start; keep the unit consistent now"
        );
    }

    #[test]
    fn a_missing_environment_is_recreated_for_a_kept_v3_row() {
        // 域不一致（行指向的环境不存在）官方启动即抛错：写回时成对补齐
        let mut doc = v3_doc();
        doc["tables"]["environments"].as_object_mut().unwrap().clear();
        let loaded = load_workspaces_from(&doc);
        let mut fixed = loaded.clone();
        fixed[0].path = "E:\\proj\\alpha".into();
        apply_workspaces(&mut doc, &fixed, NOW).unwrap();
        assert_eq!(doc["tables"]["environments"]["env-a"]["resources"][0]["path"], "E:\\proj\\alpha");
        let kept_row = doc["tables"]["workspaces"]["ws-a"].clone();
        assert_eq!(workspace_path(&doc, &kept_row).as_deref(), Some("E:\\proj\\alpha"));
    }

    #[test]
    fn a_foreign_stamp_is_refused_not_overwritten() {
        let mut doc = v3_doc();
        doc["unit"]["version"] = json!(9);
        let before = doc.clone();
        let loaded = load_workspaces_from(&doc);
        let err = apply_workspaces(&mut doc, &loaded, NOW).unwrap_err();
        assert_eq!(err, WorkspaceStoreError::ForeignVersion(9));
        assert_eq!(doc, before);
        assert!(!is_supported_version(&doc));
        assert!(is_supported_version(&v2_doc()) && is_supported_version(&v3_doc()));
    }

    #[test]
    fn a_fresh_document_is_the_upstream_v3_unit() {
        let doc = empty_workspace_doc();
        assert!(is_supported_version(&doc));
        assert_eq!(doc["unit"], json!({ "name": "workspace", "version": 3 }));
        assert_eq!(doc["tables"]["environments"], json!({}));
    }
}
