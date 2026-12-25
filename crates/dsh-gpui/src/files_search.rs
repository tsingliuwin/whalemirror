//! 工作区文件搜索（上游 `@deepseek-ai/dsh-api-workspace-files` 的 `searchWorkspace`
//! 与 `ui-sidebar-files` 的 Search 规格）：
//!
//! - 只匹配**文件**——目录由匹配文件的路径推导，空目录与符号链接不出现；
//! - 查询不含 `/` 时匹配文件名，含 `/` 时匹配工作区相对路径，都不分大小写；
//! - 结果按深度排序，再按路径；
//! - 扫描集有上限（`SEARCH_MAX_ENTRIES`，默认 2000 个文件）：按名排序的深度优先
//!   遍历，收满即停并报「不完整」；目录读不了也报「不完整」；
//! - 返回条数有上限（`SEARCH_MAX_RESULTS`，默认 512），超过时报「截断」；
//! - 排除规则由调用方给启用的路径表（[`crate::search_rules`]）：不含 `/` 的
//!   排除任意深度的同名文件或目录，含 `/` 的只排除那一个工作区相对路径；路径
//!   按字面比较、区分大小写（上游是 ripgrep 的 `--glob '!…'`，同样区分）；
//! - 遍历在后台线程上跑（上游是 rg 子进程）：新的查询或偏好变化会中止在跑的
//!   遍历并在答复到达时丢弃；超时（`SEARCH_TIMEOUT`）按失败处理。
//!
//! 忽略规则与 ripgrep 一致（`ignore` crate）：`.gitignore`、`.ignore`、全局 Git
//! 排除，仅在 git 仓库内生效（仓库之外 `.gitignore` 不适用）；隐藏项（`.` 开头）
//! 默认不参与。排除规则只收窄搜索，不影响文件树。

use ignore::WalkBuilder;

use crate::FilesErrorKind;

/// 一次搜索最多扫描的文件数（上游 `maxEntries` 默认 2000）。
pub const SEARCH_MAX_ENTRIES: usize = 2000;
/// 一次搜索最多返回的条数（上游 `maxResults` 默认 512）。
pub const SEARCH_MAX_RESULTS: usize = 512;
/// 一次遍历的时限（上游 `search.timeoutMs` 默认 30000）：超时按失败处理，
/// 不带回部分结果。
pub const SEARCH_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);
/// 遍历条目（文件 + 目录）的硬上限：超限即停并报不完整，避免病态目录
/// （海量的空目录或被忽略规则滤成空的目录）卡住界面。
const WALK_HARD_LIMIT: usize = 50_000;

/// 版本控制元数据目录：永不贡献文件，也不被推导为结果目录（上游 `VCS_NAMES`），
/// 用户在设置里也排除不掉它们。
const VCS_NAMES: &[&str] = &[".git", ".svn", ".hg", ".bzr", ".jj", ".sl"];

/// 隐藏项：名字以 `.` 开头（上游 `isHiddenEntry`）。
pub fn is_hidden_entry(name: &str) -> bool {
    name.starts_with('.')
}

/// 条目是否被排除规则排除。`rules` 是当前启用的规则路径
/// （[`crate::search_rules::enabled_paths`]）：不含 `/` 的规则匹配任意深度的
/// 同名文件或目录，含 `/` 的规则匹配那一个工作区相对路径（`rel_path`，以 `/`
/// 分隔）——排除目录时其内容一并略过。
pub fn is_excluded(name: &str, rel_path: &str, rules: &[&str]) -> bool {
    excluded_in(name, rel_path, rules.iter().copied())
}

/// [`is_excluded`] 的本体：规则以迭代器给出（遍历器里持有的是自有的规则表）。
fn excluded_in<'a>(name: &str, rel_path: &str, mut rules: impl Iterator<Item = &'a str>) -> bool {
    if VCS_NAMES.contains(&name) {
        return true;
    }
    rules.any(|rule| {
        if rule.contains('/') {
            rule == rel_path
        } else {
            rule == name
        }
    })
}

/// 工作区文件索引：一次遍历得到的、按路径排序的相对路径（`/` 分隔），
/// 以及遍历是否因超限 / 读失败而不完整。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileSearchIndex {
    pub files: Vec<String>,
    pub incomplete: bool,
}

/// `path` 相对 `root` 的 `/` 分隔相对路径；不在根下时返回整段路径。
fn relative_path(path: &std::path::Path, root: &std::path::Path) -> String {
    let rel = path.strip_prefix(root).unwrap_or(path);
    let mut out = String::new();
    for (i, c) in rel.components().enumerate() {
        if i > 0 {
            out.push('/');
        }
        out.push_str(&c.as_os_str().to_string_lossy());
    }
    out
}

/// 遍历工作区，收集可搜索的文件。
///
/// 隐藏项是否参与、忽略文件是否生效由两个开关决定（上游的「眼睛」与「尊重忽略
/// 文件」），`rules` 是启用的排除规则路径（设置面板里增删与开关的那张表）。
/// `cancelled` 在遍历中途反复询问，为真即停并报「已取消」——新的查询或偏好
/// 变化会中止正在运行的搜索（上游 AbortSignal）。
pub fn index_workspace_files(
    root: &str,
    show_hidden: bool,
    respect_gitignore: bool,
    rules: &[&str],
    cancelled: &dyn Fn() -> bool,
) -> Result<FileSearchIndex, (FilesErrorKind, String)> {
    collect_files(root, show_hidden, respect_gitignore, rules, SEARCH_MAX_ENTRIES, cancelled)
}

/// 遍历被中止时的失败文案（调用方按代际丢弃，不展示）。
pub const SEARCH_CANCELLED: &str = "搜索已取消。";

/// 按名排序的深度优先遍历，收满 `max_entries` 个文件再多数出一个即停，并报
/// 「不完整」——收满即停把遍历量钉在上限附近（本仓 `target/` 不在默认排除
/// 规则里，全量走一遍是几十万个文件）。上游是 rg 遍历序列表超限后改用
/// `--sort=path` 的列表取前若干个；这里同层按名排序，先后次序只在「文件名与其
/// 同前缀目录」这类并列处与整串路径排序不同，取到的都是有上限的前缀。
/// 遍历在后台线程上跑，这里只管按时限与取消信号收手。
fn collect_files(
    root: &str,
    show_hidden: bool,
    respect_gitignore: bool,
    rules: &[&str],
    max_entries: usize,
    cancelled: &dyn Fn() -> bool,
) -> Result<FileSearchIndex, (FilesErrorKind, String)> {
    let started = std::time::Instant::now();
    let root_canon = std::fs::canonicalize(root)
        .map_err(|e| (FilesErrorKind::Unavailable, e.to_string()))?;
    let mut builder = WalkBuilder::new(&root_canon);
    // 遍历器的过滤器要求 `'static`：规则表自有一份搬进去
    let owned_rules: Vec<String> = rules.iter().map(|rule| rule.to_string()).collect();
    builder
        .hidden(!show_hidden)
        .parents(respect_gitignore)
        .ignore(respect_gitignore)
        .git_global(respect_gitignore)
        .git_ignore(respect_gitignore)
        .git_exclude(respect_gitignore)
        // 仓库之外 .gitignore 不适用
        .require_git(true)
        .follow_links(false)
        .sort_by_file_name(|a, b| a.cmp(b))
        .skip_stdout(true)
        .filter_entry({
            let root_canon = root_canon.clone();
            move |entry| {
                let name = entry.file_name().to_string_lossy();
                // 根目录自身不排除
                entry.depth() == 0
                    || !excluded_in(
                        &name,
                        &relative_path(entry.path(), &root_canon),
                        owned_rules.iter().map(String::as_str),
                    )
            }
        });
    let mut files = Vec::new();
    let mut incomplete = false;
    for (n, item) in builder.build().enumerate() {
        if n % 256 == 0 {
            if cancelled() {
                return Err((FilesErrorKind::Unavailable, SEARCH_CANCELLED.into()));
            }
            if started.elapsed() > SEARCH_TIMEOUT {
                return Err((
                    FilesErrorKind::Unavailable,
                    "Workspace file search timed out; narrow the workspace or increase search.timeoutMs"
                        .into(),
                ));
            }
        }
        if n >= WALK_HARD_LIMIT {
            incomplete = true;
            break;
        }
        let Ok(entry) = item else {
            // 目录读不了：结果可能不完整
            incomplete = true;
            continue;
        };
        if entry.file_type().is_some_and(|t| t.is_file()) {
            if files.len() >= max_entries {
                // 上限之外还有文件：只留前若干个，并报不完整
                incomplete = true;
                break;
            }
            files.push(relative_path(entry.path(), &root_canon));
        }
    }
    files.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()));
    Ok(FileSearchIndex { files, incomplete })
}

/// 一条搜索结果：工作区相对路径与文件名。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchMatch {
    pub path: String,
    pub name: String,
}

/// 一次搜索的答案：按深度、再按路径排好的结果，以及两个独立的标志。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileSearch {
    pub matches: Vec<SearchMatch>,
    /// 匹配数超过返回上限：只带回前 `SEARCH_MAX_RESULTS` 条。
    pub truncated: bool,
    /// 扫描集超过上限，或有目录读不了：结果可能不完整。
    pub incomplete: bool,
}

fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

fn depth(path: &str) -> usize {
    path.bytes().filter(|b| *b == b'/').count()
}

/// 在索引上执行一次搜索；查询去掉首尾空白后为空时返回 `None`。
pub fn search_index(index: &FileSearchIndex, query: &str) -> Option<FileSearch> {
    let needle = query.trim();
    if needle.is_empty() {
        return None;
    }
    let needle = needle.to_lowercase();
    let by_path = needle.contains('/');
    let mut matches: Vec<SearchMatch> = index
        .files
        .iter()
        .filter_map(|path| {
            let lower = path.to_lowercase();
            let hit = if by_path {
                lower.contains(&needle)
            } else {
                file_name(&lower).contains(&needle)
            };
            hit.then(|| SearchMatch {
                path: path.clone(),
                name: file_name(path).to_string(),
            })
        })
        .collect();
    matches.sort_by(|a, b| {
        depth(&a.path)
            .cmp(&depth(&b.path))
            .then_with(|| a.path.to_lowercase().cmp(&b.path.to_lowercase()))
    });
    let truncated = matches.len() > SEARCH_MAX_RESULTS;
    matches.truncate(SEARCH_MAX_RESULTS);
    Some(FileSearch { matches, truncated, incomplete: index.incomplete })
}

/// 一次搜索用的过滤器（空结果时信息钮据此说明哪些过滤器略去了条目，上游
/// `SearchFilters` / `emptyHint`）：三样都没开时不出提示。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SearchFilters {
    /// 眼睛关着：隐藏项不参与
    pub hidden_left_out: bool,
    /// 至少启用了一条排除规则（默认规则表即算）
    pub excluded: bool,
    /// 尊重忽略文件
    pub ignored: bool,
}

impl SearchFilters {
    pub fn empty_hint(self) -> Option<&'static str> {
        empty_hint(self.hidden_left_out, self.excluded, self.ignored)
    }
}

fn empty_hint(hidden_left_out: bool, excluded: bool, ignored: bool) -> Option<&'static str> {
    match (hidden_left_out, excluded, ignored) {
        (true, true, true) => Some("隐藏项、排除的文件和目录，以及被忽略文件（如 .gitignore）忽略的文件和目录不会显示。"),
        (true, true, false) => Some("隐藏项以及排除的文件和目录不会显示。"),
        (true, false, true) => {
            Some("隐藏项，以及被忽略文件（如 .gitignore）忽略的文件和目录不会显示。")
        }
        (true, false, false) => Some("隐藏项不会显示。"),
        (false, true, true) => {
            Some("排除的文件和目录，以及被忽略文件（如 .gitignore）忽略的文件和目录不会显示。")
        }
        (false, true, false) => Some("排除的文件和目录不会显示。"),
        (false, false, true) => {
            Some("被忽略文件（如 .gitignore）忽略的文件和目录不会显示。")
        }
        (false, false, false) => None,
    }
}

/// `name` 里 `query` 出现的位置（字符下标区间 `[start, end)`，左到右、不重叠），
/// 不分大小写。结果树用它给名字里的命中片段上色（上游 `matchRanges`）。
pub fn match_ranges(name: &str, query: &str) -> Vec<(usize, usize)> {
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return Vec::new();
    }
    let starts: Vec<usize> = name.char_indices().map(|(i, _)| i).collect();
    let mut out = Vec::new();
    let mut at = 0;
    while at < starts.len() {
        let start = starts[at];
        let tail = &name[start..];
        if tail.to_lowercase().starts_with(&needle) {
            let mut end = at;
            let mut used = 0usize;
            // 按字符数推进到命中片段的末尾
            while used < needle.len() && end < starts.len() {
                let next = starts.get(end + 1).copied().unwrap_or(name.len());
                used += next - starts[end];
                end += 1;
            }
            out.push((at, end));
            at = end;
        } else {
            at += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_rules_exclude_by_name_or_by_path() {
        let rules = crate::search_rules::default_rules();
        let paths = crate::search_rules::enabled_paths(&rules);
        assert!(is_excluded("node_modules", "node_modules", &paths));
        assert!(is_excluded("node_modules", "a/b/node_modules", &paths));
        assert!(is_excluded("Thumbs.db", "x/Thumbs.db", &paths));
        assert!(is_excluded(".git", ".git", &paths));
        // 不是规则里的名字
        assert!(!is_excluded("target", "target", &paths));
        assert!(!is_excluded("build.md", "build.md", &paths));
        assert!(is_hidden_entry(".env"));
        assert!(!is_hidden_entry("env"));
    }

    #[test]
    fn rules_follow_the_enabled_list() {
        // 规则表可以空：只剩 VCS 目录永远排除
        assert!(is_excluded(".jj", "a/.jj", &[]));
        assert!(!is_excluded("node_modules", "node_modules", &[]));

        // 关掉的规则不再排除
        let rules = crate::search_rules::set_rule_enabled(
            &crate::search_rules::default_rules(),
            "node_modules",
            false,
        );
        let paths = crate::search_rules::enabled_paths(&rules);
        assert!(!is_excluded("node_modules", "node_modules", &paths));
        assert!(is_excluded("dist", "dist", &paths));

        // 含 `/` 的规则只排除那一个路径；遍历在目录处剪枝，其下的文件不会再被看到
        let custom = crate::search_rules::add_rule(&rules, "src\\generated\\").unwrap();
        let paths = crate::search_rules::enabled_paths(&custom);
        assert!(is_excluded("generated", "src/generated", &paths));
        assert!(!is_excluded("generated", "lib/generated", &paths));
        assert!(!is_excluded("a.rs", "src/generated/a.rs", &paths));
    }

    #[test]
    fn walk_prunes_excluded_directories() {
        let dir = std::env::temp_dir().join(format!("dsh-search-rules-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("keep")).unwrap();
        std::fs::create_dir_all(dir.join("skip/deep")).unwrap();
        std::fs::create_dir_all(dir.join("a/skip")).unwrap();
        std::fs::write(dir.join("keep/a.rs"), "").unwrap();
        std::fs::write(dir.join("skip/deep/b.rs"), "").unwrap();
        std::fs::write(dir.join("a/skip/c.rs"), "").unwrap();

        let root = dir.to_string_lossy().to_string();
        let rules = crate::search_rules::add_rule(&[], "skip").unwrap();
        let index = index_workspace_files(&root, false, true, &crate::search_rules::enabled_paths(&rules), &|| false).unwrap();
        assert_eq!(index.files, vec!["keep/a.rs".to_string()], "不带 `/` 的规则按名排除任意深度");

        let rules = crate::search_rules::add_rule(&[], "a\\skip").unwrap();
        let index = index_workspace_files(&root, false, true, &crate::search_rules::enabled_paths(&rules), &|| false).unwrap();
        assert_eq!(
            index.files,
            vec!["keep/a.rs".to_string(), "skip/deep/b.rs".to_string()],
            "含 `/` 的规则只排除那一个路径（输入的 `\\` 归一成 `/`）"
        );

        let index = index_workspace_files(&root, false, true, &[], &|| false).unwrap();
        assert_eq!(index.files.len(), 3);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn blank_query_is_no_search() {
        let index = FileSearchIndex { files: vec!["a.txt".into()], incomplete: false };
        assert!(search_index(&index, "").is_none());
        assert!(search_index(&index, "   ").is_none());
    }

    #[test]
    fn matches_names_or_relative_paths_ignoring_case() {
        let index = FileSearchIndex {
            files: vec!["README.md".into(), "src/Lib.rs".into(), "docs/lib/guide.md".into()],
            incomplete: false,
        };
        // 按名：只看文件名
        let s = search_index(&index, "lib").unwrap();
        assert_eq!(s.matches.iter().map(|m| m.path.as_str()).collect::<Vec<_>>(), vec![
            "src/Lib.rs"
        ]);
        // 按路径：名字不含查询，路径含
        let s = search_index(&index, "docs/LIB").unwrap();
        assert_eq!(s.matches.iter().map(|m| m.path.as_str()).collect::<Vec<_>>(), vec![
            "docs/lib/guide.md"
        ]);
        let s = search_index(&index, "readme").unwrap();
        assert_eq!(s.matches[0].path, "README.md");
        assert!(search_index(&index, "zzz").unwrap().matches.is_empty());
    }

    #[test]
    fn results_sort_by_depth_then_path_and_report_truncation() {
        let files: Vec<String> =
            ["item2.txt", "item0.txt", "item1.txt", "b/item.txt", "a/item.txt"]
                .iter()
                .map(|s| s.to_string())
                .collect();
        let index = FileSearchIndex { files, incomplete: false };
        let s = search_index(&index, "item").unwrap();
        assert!(!s.truncated);
        assert_eq!(
            s.matches.iter().map(|m| m.path.as_str()).collect::<Vec<_>>(),
            vec!["item0.txt", "item1.txt", "item2.txt", "a/item.txt", "b/item.txt"],
            "浅的在前，同深按路径"
        );

        let files: Vec<String> = (0..600).map(|i| format!("item{i:04}.txt")).collect();
        let index = FileSearchIndex { files, incomplete: false };
        let s = search_index(&index, "item").unwrap();
        assert!(s.truncated);
        assert_eq!(s.matches.len(), SEARCH_MAX_RESULTS);
        assert!(!s.incomplete);
    }

    #[test]
    fn listing_stops_just_past_the_cap_in_sorted_order() {
        let root = std::env::temp_dir().join(format!("dsh-files-cap-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("sub")).unwrap();
        for f in ["item3.txt", "item0.txt", "item4.txt", "item1.txt", "item2.txt", "sub/inner.txt"] {
            std::fs::write(root.join(f), "x").unwrap();
        }
        let root = root.to_str().unwrap();
        let no_rules: &[&str] = &[];
        let full = collect_files(root, false, true, no_rules, 10, &|| false).unwrap();
        assert!(!full.incomplete);
        assert_eq!(full.files.len(), 6);

        let capped = collect_files(root, false, true, no_rules, 3, &|| false).unwrap();
        assert_eq!(capped.files, vec!["item0.txt", "item1.txt", "item2.txt"], "留下排序后的前若干个");
        assert!(capped.incomplete, "上限之外还有文件");

        // 取消信号一来就停，不带回部分结果
        let cancelled = collect_files(root, false, true, no_rules, 10, &|| true).unwrap_err();
        assert_eq!(cancelled.1, SEARCH_CANCELLED);

        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn empty_hint_names_the_filters_that_are_on() {
        let filters = |hidden_left_out, excluded, ignored| SearchFilters { hidden_left_out, excluded, ignored };
        assert_eq!(filters(false, false, false).empty_hint(), None);
        assert_eq!(filters(true, false, false).empty_hint(), Some("隐藏项不会显示。"));
        assert_eq!(filters(false, true, false).empty_hint(), Some("排除的文件和目录不会显示。"));
        assert_eq!(filters(false, false, true).empty_hint(), Some("被忽略文件（如 .gitignore）忽略的文件和目录不会显示。"));
        assert_eq!(
            filters(true, true, true).empty_hint(),
            Some("隐藏项、排除的文件和目录，以及被忽略文件（如 .gitignore）忽略的文件和目录不会显示。")
        );
        assert_eq!(
            filters(false, true, true).empty_hint(),
            Some("排除的文件和目录，以及被忽略文件（如 .gitignore）忽略的文件和目录不会显示。")
        );
    }

    #[test]
    fn match_ranges_are_case_insensitive_char_spans() {
        assert_eq!(match_ranges("LibLib.rs", "lib"), vec![(0, 3), (3, 6)]);
        assert_eq!(match_ranges("README", "readme"), vec![(0, 6)]);
        assert!(match_ranges("abc", "").is_empty());
        // 多字节字符按字符数计
        assert_eq!(match_ranges("配置-lib.rs", "lib"), vec![(3, 6)]);
    }

    #[test]
    fn index_honours_hidden_and_ignore_files() {
        let root = std::env::temp_dir().join(format!("dsh-files-search-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for d in ["src", ".hidden", "node_modules/pkg", "ignored", "target/debug"] {
            std::fs::create_dir_all(root.join(d)).unwrap();
        }
        // 一个空的 .git 目录让 `ignore` 把这里当成仓库
        std::fs::create_dir_all(root.join(".git")).unwrap();
        std::fs::write(root.join(".gitignore"), "ignored/\ntarget/\n").unwrap();
        for f in ["src/lib.rs", ".hidden/secret.txt", "node_modules/pkg/index.js", "ignored/x.md", "target/debug/x", "README.md"] {
            std::fs::write(root.join(f), "x").unwrap();
        }

        let defaults = crate::search_rules::default_rules();
        let rules = crate::search_rules::enabled_paths(&defaults);
        let no_rules: &[&str] = &[];
        let hidden_off = index_workspace_files(root.to_str().unwrap(), false, true, &rules, &|| false).unwrap();
        assert!(!hidden_off.incomplete);
        assert_eq!(hidden_off.files, vec!["README.md", "src/lib.rs"], "默认：隐藏项、排除规则、忽略文件都不参与");

        let hidden_on = index_workspace_files(root.to_str().unwrap(), true, true, &rules, &|| false).unwrap();
        assert_eq!(
            hidden_on.files,
            vec![".gitignore", ".hidden/secret.txt", "README.md", "src/lib.rs"],
            "眼睛打开后隐藏项参与，VCS 目录仍不参与"
        );

        let ignore_off = index_workspace_files(root.to_str().unwrap(), false, false, &rules, &|| false).unwrap();
        assert!(ignore_off.files.contains(&"ignored/x.md".to_string()));
        assert!(ignore_off.files.contains(&"target/debug/x".to_string()));
        assert!(!ignore_off.files.iter().any(|f| f.starts_with("node_modules")), "排除规则与忽略文件无关");

        let rules_off = index_workspace_files(root.to_str().unwrap(), false, true, no_rules, &|| false).unwrap();
        assert!(rules_off.files.contains(&"node_modules/pkg/index.js".to_string()), "规则表清空后 node_modules 参与");
        assert_eq!(rules_off.files, vec!["node_modules/pkg/index.js", "README.md", "src/lib.rs"]);

        let _ = std::fs::remove_dir_all(&root);
    }
}
