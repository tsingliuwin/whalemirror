//! 文件页搜索的排除规则与工作区偏好（上游 `ui-sidebar-files` 的
//! `search-rules.ts` 与 `search-preferences.ts` 的等价纯函数）。
//!
//! - 一条排除规则是「名字或工作区相对路径 + 是否启用」：不含 `/` 的规则排除
//!   任意深度上所有同名的文件或目录，含 `/` 的规则排除那一个路径（排除目录
//!   时其内容一并排除）；
//! - 偏好（`SearchPreferences`）= 规则表（最新的在前）+ 是否显示隐藏项 +
//!   是否尊重忽略文件，**按工作区根分别保存**；
//! - 上游把这些放在浏览器 localStorage 里的一份 store
//!   （`dsh.sidebar-files.workspace-search.v1`），每个工作区一个条目、只存与
//!   默认值不同的字段。本仓的文件等价物是 `~/.dsh/storages/client-store.json`
//!   （见 `client_store`），这里只管条目表的读写语义。
//!
//! 排除规则只收窄搜索，从不影响文件树。

use std::collections::BTreeMap;

use serde_json::{Value, json};

/// 一条排除规则：名字或以 `/` 分隔的工作区相对路径，以及现在是否生效。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExclusionRule {
    pub path: String,
    pub enabled: bool,
}

/// 输入的规则路径被拒绝的原因（上游 `RuleInvalidReason`）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleInvalidReason {
    Empty,
    Nul,
    Absolute,
    Parent,
    Glob,
}

/// 拒绝原因对应的说明行（上游 `settings.invalid.*` 的 zh 文案）。
pub fn rule_invalid_line(reason: RuleInvalidReason) -> &'static str {
    match reason {
        RuleInvalidReason::Empty => "请输入名称或相对路径。",
        RuleInvalidReason::Nul => "路径不能包含 NUL 字符。",
        RuleInvalidReason::Absolute => "请使用相对于工作区的路径。",
        RuleInvalidReason::Parent => "路径不能包含 . 或 .. 段。",
        RuleInvalidReason::Glob => "路径不能包含通配符 * ? [ ] { } !。",
    }
}

/// 默认排除表（上游 `DEFAULT_EXCLUDED_PATHS`，还原时也按这个顺序）：版本
/// 控制、包管理器与构建产物目录，然后是 macOS 与 Windows 写进目录和卷的
/// 元数据。
pub const DEFAULT_EXCLUDED_PATHS: &[&str] = &[
    ".git",
    ".hg",
    ".next",
    ".pnpm-store",
    ".svn",
    ".turbo",
    ".yarn",
    "build",
    "coverage",
    "dist",
    "node_modules",
    ".DS_Store",
    ".Spotlight-V100",
    ".Trashes",
    ".fseventsd",
    "Thumbs.db",
    "desktop.ini",
    "$RECYCLE.BIN",
    "System Volume Information",
];

/// 会让字面路径被当成模式的字符。
const GLOB: &[char] = &['*', '?', '[', ']', '{', '}', '!'];

/// 归一化输入的规则路径：去首尾空白、`\` 换成 `/`、合并连续的 `/`、去掉开头
/// 的 `./` 与空白、去掉结尾的 `/` 与空白；中间的空白保持原样。
///
/// 拒绝：空路径、含 NUL、绝对路径（开头是 `/`、盘符如 `C:` 或 `~`——包括去掉
/// 开头的 `./` 与空白之后才露出来的）、含 `.` 或 `..` 段、含通配符
/// （`* ? [ ] { } !`）。其余字符（如 `$` 与空格）按字面保留。
pub fn normalize_rule_path(input: &str) -> Result<String, RuleInvalidReason> {
    let slashed = input.trim().replace('\\', "/");
    if slashed.is_empty() {
        return Err(RuleInvalidReason::Empty);
    }
    if slashed.contains('\0') {
        return Err(RuleInvalidReason::Nul);
    }
    // 合并连续的 `/`
    let mut merged = String::with_capacity(slashed.len());
    let mut prev_slash = false;
    for c in slashed.chars() {
        if c == '/' {
            if !prev_slash {
                merged.push(c);
            }
            prev_slash = true;
        } else {
            merged.push(c);
            prev_slash = false;
        }
    }
    // 开头的空白与 `./` 反复去掉
    let mut relative: &str = &merged;
    loop {
        let after_space = relative.trim_start_matches(char::is_whitespace);
        if after_space.len() != relative.len() {
            relative = after_space;
            continue;
        }
        match relative.strip_prefix("./") {
            Some(rest) => relative = rest,
            None => break,
        }
    }
    let has_drive = |s: &str| {
        let b = s.as_bytes();
        b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':'
    };
    if slashed.starts_with('/')
        || relative.starts_with('/')
        || relative.starts_with('~')
        || has_drive(relative)
    {
        return Err(RuleInvalidReason::Absolute);
    }
    // 结尾的空白与 `/` 去掉（到最后一个既非空白也非 `/` 的字符为止）
    let path = relative.trim_end_matches(|c: char| c == '/' || c.is_whitespace());
    if GLOB.iter().any(|g| path.contains(*g)) {
        return Err(RuleInvalidReason::Glob);
    }
    if path.is_empty() {
        return Err(RuleInvalidReason::Empty);
    }
    if path.split('/').any(|segment| segment == "." || segment == "..") {
        return Err(RuleInvalidReason::Parent);
    }
    Ok(path.to_string())
}

/// 默认规则表，每条都启用。
pub fn default_rules() -> Vec<ExclusionRule> {
    DEFAULT_EXCLUDED_PATHS
        .iter()
        .map(|path| ExclusionRule { path: (*path).to_string(), enabled: true })
        .collect()
}

/// 一个工作区的搜索偏好（上游 `WorkspaceSearchPreferences`）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchPreferences {
    /// 排除规则，最新的在前。
    pub rules: Vec<ExclusionRule>,
    /// 结果里是否包含隐藏项。
    pub show_hidden: bool,
    /// 是否略过被工作区 `.gitignore` 等忽略文件忽略的条目。
    pub respect_gitignore: bool,
}

/// 读者改动任何东西之前的偏好：默认规则表、不显示隐藏项、尊重忽略文件。
pub fn default_search_preferences() -> SearchPreferences {
    SearchPreferences {
        rules: default_rules(),
        show_hidden: false,
        respect_gitignore: true,
    }
}

/// 把输入的规则加到表的最前面并启用。归一化后的路径已经在表里（不论是否
/// 启用）时，改为启用并挪到最前，不重复列出；路径按字面比较。
pub fn add_rule(
    rules: &[ExclusionRule],
    input: &str,
) -> Result<Vec<ExclusionRule>, RuleInvalidReason> {
    let path = normalize_rule_path(input)?;
    let mut out = Vec::with_capacity(rules.len() + 1);
    out.push(ExclusionRule { path: path.clone(), enabled: true });
    out.extend(rules.iter().filter(|rule| rule.path != path).cloned());
    Ok(out)
}

/// 删掉一条规则；路径不在表里时原样返回。
pub fn remove_rule(rules: &[ExclusionRule], path: &str) -> Vec<ExclusionRule> {
    rules.iter().filter(|rule| rule.path != path).cloned().collect()
}

/// 就地启用或停用一条规则；路径不在表里时原样返回。
pub fn set_rule_enabled(rules: &[ExclusionRule], path: &str, enabled: bool) -> Vec<ExclusionRule> {
    rules
        .iter()
        .map(|rule| {
            if rule.path == path && rule.enabled != enabled {
                ExclusionRule { path: path.to_string(), enabled }
            } else {
                rule.clone()
            }
        })
        .collect()
}

/// 搜索略过的路径：启用的规则，按表里的顺序。
pub fn enabled_paths(rules: &[ExclusionRule]) -> Vec<&str> {
    rules.iter().filter(|rule| rule.enabled).map(|rule| rule.path.as_str()).collect()
}

/// 规则表是否与默认表相同：同样的路径、同样的顺序、每条都启用。
pub fn is_default_rules(rules: &[ExclusionRule]) -> bool {
    rules.len() == DEFAULT_EXCLUDED_PATHS.len()
        && rules
            .iter()
            .enumerate()
            .all(|(i, rule)| Some(rule.path.as_str()) == DEFAULT_EXCLUDED_PATHS.get(i).copied() && rule.enabled)
}

/// 规则表相等（路径、顺序与启用状态都相同）。
pub fn same_rules(a: &[ExclusionRule], b: &[ExclusionRule]) -> bool {
    a == b
}

fn rule_to_json(rule: &ExclusionRule) -> Value {
    json!({ "path": rule.path, "enabled": rule.enabled })
}

fn rules_to_json(rules: &[ExclusionRule]) -> Value {
    Value::Array(rules.iter().map(rule_to_json).collect())
}

/// 存储里的规则表 → 规则：每条都要是带字符串 `path` 与布尔 `enabled` 的对象，
/// 归一化被拒的、与前面重复的都丢掉，其余按存储顺序保留。
fn read_rules(rules: &[Value]) -> Vec<ExclusionRule> {
    let mut parsed: Vec<ExclusionRule> = Vec::new();
    for rule in rules {
        let (Some(path), Some(enabled)) = (
            rule.get("path").and_then(Value::as_str),
            rule.get("enabled").and_then(Value::as_bool),
        ) else {
            continue;
        };
        let Ok(path) = normalize_rule_path(path) else { continue };
        if parsed.iter().any(|kept| kept.path == path) {
            continue;
        }
        parsed.push(ExclusionRule { path, enabled });
    }
    parsed
}

/// 从存储里的值读回偏好。每个字段单独读：缺失或类型不对的 `rules` /
/// `showHidden` / `respectGitignore` 取当前默认值，所以只存了读者改过的字段的
/// 条目照样能用。值不是对象时整体取默认。
pub fn read_search_preferences(value: &Value) -> SearchPreferences {
    let defaults = default_search_preferences();
    let Some(object) = value.as_object() else {
        return defaults;
    };
    let field = |name: &str| object.get(name);
    let rules = match field("rules") {
        Some(Value::Array(rules)) => read_rules(rules),
        _ => defaults.rules,
    };
    SearchPreferences {
        rules,
        show_hidden: field("showHidden").and_then(Value::as_bool).unwrap_or(defaults.show_hidden),
        respect_gitignore: field("respectGitignore")
            .and_then(Value::as_bool)
            .unwrap_or(defaults.respect_gitignore),
    }
}

/// 偏好里与默认值不同的字段，按存储的形状：与默认相同的字段不存，让以后
/// 版本的默认值能生效。全都没变时返回 `None`。
pub fn changed_search_preferences(preferences: &SearchPreferences) -> Option<Value> {
    let defaults = default_search_preferences();
    let mut changed = serde_json::Map::new();
    if !is_default_rules(&preferences.rules) {
        changed.insert("rules".into(), rules_to_json(&preferences.rules));
    }
    if preferences.show_hidden != defaults.show_hidden {
        changed.insert("showHidden".into(), Value::Bool(preferences.show_hidden));
    }
    if preferences.respect_gitignore != defaults.respect_gitignore {
        changed.insert("respectGitignore".into(), Value::Bool(preferences.respect_gitignore));
    }
    (!changed.is_empty()).then_some(Value::Object(changed))
}

/// 对一个工作区的偏好改动：patch 点名的字段替换该工作区当前偏好里的对应
/// 字段（上游 `update(cwd, patch)`）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SearchPreferencePatch {
    Rules(Vec<ExclusionRule>),
    ShowHidden(bool),
    RespectGitignore(bool),
}

/// 一个工作区根的存储键（上游 `workspaceKey`）：去掉结尾的 `/` 与 `\`，但
/// 保留构成文件系统根的那一个（`/`、`C:\`、`C:/`）。大小写与分隔符其余照旧，
/// 所以同一个目录的两种写法各存各的。
pub fn workspace_key(cwd: &str) -> String {
    let trimmed = cwd.trim_end_matches(['/', '\\']);
    if trimmed.is_empty() {
        return cwd.chars().next().map(String::from).unwrap_or_default();
    }
    let is_drive = {
        let b = trimmed.as_bytes();
        b.len() == 2 && b[0].is_ascii_alphabetic() && b[1] == b':'
    };
    if is_drive && cwd.len() > trimmed.len() {
        // `C:\` / `C:/`：保留盘符后的那一个分隔符
        return cwd.chars().take(3).collect();
    }
    trimmed.to_string()
}

/// 所有工作区根的搜索偏好条目表（上游 `createSearchPreferenceBook` 的存储
/// 部分）：键是 [`workspace_key`]，值是该根与默认不同的字段。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SearchPreferenceBook {
    entries: BTreeMap<String, Value>,
}

impl SearchPreferenceBook {
    /// 从整份 client-store 文档里取出本 store 的条目表。文档或该键下不是对象
    /// 时当作空表。
    pub fn from_document(document: &Value) -> Self {
        let entries = document
            .get(crate::client_store::SIDEBAR_FILES_SEARCH_KEY)
            .and_then(Value::as_object)
            .map(|map| map.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
            .unwrap_or_default();
        Self { entries }
    }

    /// 写回整份文档：只替换本 store 的键，别的 store 原样保留。
    pub fn write_into_document(&self, document: &mut Value) {
        if !document.is_object() {
            *document = Value::Object(serde_json::Map::new());
        }
        let map = document.as_object_mut().expect("刚保证过是对象");
        map.insert(crate::client_store::SIDEBAR_FILES_SEARCH_KEY.into(), self.to_value());
    }

    /// 条目表的存储形状（没有条目时是空对象）。
    pub fn to_value(&self) -> Value {
        Value::Object(self.entries.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
    }

    /// 条目数。
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// 是否没有条目。
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// 一个根当前的偏好：没存过、或存的是别的类型时取默认值。
    pub fn get(&self, cwd: &str) -> SearchPreferences {
        match self.entries.get(&workspace_key(cwd)) {
            Some(value) if value.is_object() => read_search_preferences(value),
            _ => default_search_preferences(),
        }
    }

    /// 改一个根的偏好：patch 点名的字段替换当前偏好里的对应字段；条目只留
    /// 与默认不同的字段，全都不再不同时删掉条目。
    pub fn update(&mut self, cwd: &str, patch: SearchPreferencePatch) {
        let mut preferences = self.get(cwd);
        match patch {
            SearchPreferencePatch::Rules(rules) => preferences.rules = rules,
            SearchPreferencePatch::ShowHidden(show_hidden) => preferences.show_hidden = show_hidden,
            SearchPreferencePatch::RespectGitignore(respect_gitignore) => {
                preferences.respect_gitignore = respect_gitignore;
            }
        }
        let key = workspace_key(cwd);
        match changed_search_preferences(&preferences) {
            Some(changed) => {
                self.entries.insert(key, changed);
            }
            None => {
                self.entries.remove(&key);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(path: &str, enabled: bool) -> ExclusionRule {
        ExclusionRule { path: path.into(), enabled }
    }

    #[test]
    fn rule_paths_are_normalized() {
        assert_eq!(normalize_rule_path("  node_modules  ").as_deref(), Ok("node_modules"));
        assert_eq!(normalize_rule_path(" ./a//b/\\c/ ").as_deref(), Ok("a/b/c"));
        // 中间的空白与特殊字符按字面保留；结尾的空白去掉
        assert_eq!(normalize_rule_path("my dir/$x ").as_deref(), Ok("my dir/$x"));
        assert_eq!(normalize_rule_path("a//b").as_deref(), Ok("a/b"));
    }

    #[test]
    fn rule_paths_are_refused_with_a_reason() {
        for (input, reason) in [
            ("", RuleInvalidReason::Empty),
            ("   ", RuleInvalidReason::Empty),
            ("./", RuleInvalidReason::Empty),
            ("a\0b", RuleInvalidReason::Nul),
            ("/etc", RuleInvalidReason::Absolute),
            (" //etc", RuleInvalidReason::Absolute),
            ("./C:\\x", RuleInvalidReason::Absolute),
            ("c:/x", RuleInvalidReason::Absolute),
            ("~/.ssh", RuleInvalidReason::Absolute),
            (" ./~/.ssh", RuleInvalidReason::Absolute),
            ("a/../b", RuleInvalidReason::Parent),
            ("./a/./b", RuleInvalidReason::Parent),
            ("*.log", RuleInvalidReason::Glob),
            ("a[0]", RuleInvalidReason::Glob),
            ("src/{x}", RuleInvalidReason::Glob),
            ("!keep", RuleInvalidReason::Glob),
        ] {
            assert_eq!(normalize_rule_path(input), Err(reason), "{input:?}");
        }
        // 只在开头或结尾的 `./` 不是 `.` 段
        assert_eq!(normalize_rule_path("./.git/").as_deref(), Ok(".git"));
        // 归一化是幂等的
        let once = normalize_rule_path(" ./a//b/ ").unwrap();
        assert_eq!(normalize_rule_path(&once).as_deref(), Ok(once.as_str()));
    }

    #[test]
    fn adding_puts_the_rule_first_and_dedupes() {
        let rules = vec![rule("a", true), rule("b", false)];
        let added = add_rule(&rules, " c/ ").unwrap();
        assert_eq!(added, vec![rule("c", true), rule("a", true), rule("b", false)]);
        // 已在表里：启用并挪到最前
        let again = add_rule(&added, "b").unwrap();
        assert_eq!(again, vec![rule("b", true), rule("c", true), rule("a", true)]);
        // 被拒绝时原表不动
        assert_eq!(add_rule(&rules, "/abs"), Err(RuleInvalidReason::Absolute));
    }

    #[test]
    fn rules_are_removed_and_toggled_in_place() {
        let rules = vec![rule("a", true), rule("b", false)];
        assert_eq!(remove_rule(&rules, "a"), vec![rule("b", false)]);
        assert_eq!(remove_rule(&rules, "zzz"), rules);
        assert_eq!(set_rule_enabled(&rules, "b", true), vec![rule("a", true), rule("b", true)]);
        assert_eq!(set_rule_enabled(&rules, "zzz", true), rules);
        assert_eq!(enabled_paths(&rules), vec!["a"]);
    }

    #[test]
    fn default_rules_are_recognized_exactly() {
        assert!(is_default_rules(&default_rules()));
        let mut reordered = default_rules();
        reordered.swap(0, 1);
        assert!(!is_default_rules(&reordered));
        let mut disabled = default_rules();
        disabled[0].enabled = false;
        assert!(!is_default_rules(&disabled));
        assert!(!is_default_rules(&[]));
        assert_eq!(default_rules().len(), DEFAULT_EXCLUDED_PATHS.len());
        assert!(add_rule(&default_rules(), "logs").unwrap().starts_with(&[rule("logs", true)]));
    }

    #[test]
    fn preferences_round_trip_storing_only_changes() {
        let defaults = default_search_preferences();
        assert_eq!(changed_search_preferences(&defaults), None);

        let mut custom = defaults.clone();
        custom.show_hidden = true;
        custom.respect_gitignore = false;
        assert_eq!(
            changed_search_preferences(&custom),
            Some(json!({ "showHidden": true, "respectGitignore": false }))
        );
        let read = read_search_preferences(&json!({ "showHidden": true, "respectGitignore": false }));
        assert_eq!(read, custom, "没存的字段取默认值");

        custom.rules = vec![rule("logs", true), rule(".git", false)];
        let stored = changed_search_preferences(&custom).unwrap();
        assert_eq!(read_search_preferences(&stored), custom, "规则表整表存取");

        // 存下来的空表保持为空
        let empty = read_search_preferences(&json!({ "rules": [] }));
        assert!(empty.rules.is_empty());
    }

    #[test]
    fn stored_values_are_read_leniently() {
        let defaults = default_search_preferences();
        assert_eq!(read_search_preferences(&Value::Null), defaults);
        assert_eq!(read_search_preferences(&json!([])), defaults);
        assert_eq!(read_search_preferences(&json!("x")), defaults);
        let partial = read_search_preferences(&json!({
            "rules": [
                { "path": " logs ", "enabled": true },
                { "path": "/abs", "enabled": true },
                { "path": "logs", "enabled": false },
                { "path": 7, "enabled": true },
                { "path": "b", "enabled": "yes" },
                { "enabled": true },
                { "path": "pkg/dist", "enabled": false }
            ],
            "showHidden": "yes",
            "respectGitignore": false
        }));
        assert_eq!(partial.rules, vec![rule("logs", true), rule("pkg/dist", false)]);
        assert_eq!(partial.show_hidden, false);
        assert!(!partial.respect_gitignore);
        // 规则表不是数组时整表取默认
        let bad = read_search_preferences(&json!({ "rules": "nope" }));
        assert_eq!(bad.rules, defaults.rules);
    }

    #[test]
    fn workspace_keys_keep_filesystem_roots() {
        assert_eq!(workspace_key("E:\\rustproject\\rustdsh"), "E:\\rustproject\\rustdsh");
        assert_eq!(workspace_key("E:\\rustproject\\rustdsh\\"), "E:\\rustproject\\rustdsh");
        assert_eq!(workspace_key("E:\\rustproject\\rustdsh//"), "E:\\rustproject\\rustdsh");
        assert_eq!(workspace_key("C:\\"), "C:\\");
        assert_eq!(workspace_key("C:/"), "C:/");
        assert_eq!(workspace_key("/"), "/");
        assert_eq!(workspace_key("//"), "/");
        assert_eq!(workspace_key("C:"), "C:");
        // 大小写与分隔符照旧：同一个目录的两种写法各存各的
        assert_ne!(workspace_key("E:\\x"), workspace_key("e:/x"));
    }

    #[test]
    fn book_keeps_one_entry_per_root_and_drops_reverted_ones() {
        let mut book = SearchPreferenceBook::default();
        let a = "E:\\a";
        let b = "E:\\b\\";
        assert_eq!(book.get(a), default_search_preferences());

        book.update(a, SearchPreferencePatch::ShowHidden(true));
        book.update(b, SearchPreferencePatch::RespectGitignore(false));
        assert_eq!(book.len(), 2);
        assert!(book.get(a).show_hidden);
        assert!(!book.get("E:\\b").respect_gitignore, "结尾分隔符不影响键");
        assert_eq!(book.get(a).respect_gitignore, true);

        // 改回默认：条目删掉
        book.update(a, SearchPreferencePatch::ShowHidden(false));
        assert_eq!(book.len(), 1);
        assert_eq!(book.get(a), default_search_preferences());

        // patch 只替换点名的字段
        let mut rules = default_rules();
        rules.insert(0, rule("logs", true));
        book.update(b, SearchPreferencePatch::Rules(rules.clone()));
        let got = book.get("E:\\b");
        assert_eq!(got.rules, rules);
        assert!(!got.respect_gitignore);
    }

    #[test]
    fn book_shares_a_document_with_other_stores() {
        let mut document = json!({ "dsh.other.store.v1": { "x": 1 } });
        let mut book = SearchPreferenceBook::from_document(&document);
        assert!(book.is_empty());
        book.update("E:\\a", SearchPreferencePatch::ShowHidden(true));
        book.write_into_document(&mut document);
        assert_eq!(
            document,
            json!({
                "dsh.other.store.v1": { "x": 1 },
                "dsh.sidebar-files.workspace-search.v1": { "E:\\a": { "showHidden": true } }
            })
        );
        let again = SearchPreferenceBook::from_document(&document);
        assert!(again.get("E:\\a").show_hidden);

        // 文档不是对象时当作空表，写回时扶成对象
        let mut broken = json!(3);
        let book = SearchPreferenceBook::from_document(&broken);
        assert!(book.is_empty());
        book.write_into_document(&mut broken);
        assert_eq!(broken, json!({ "dsh.sidebar-files.workspace-search.v1": {} }));
    }
}
