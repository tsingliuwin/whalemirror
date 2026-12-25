//! 模型页提供方表单的互斥开合状态。
//!
//! 上游 `ModelsSection`：**同一时刻只开一张表单**——点行内「编辑」时
//! `setAddOpen(false)` 再切换 `editing`（同一张再点即收起）；点「添加提供方」
//! 时反过来收起行编辑卡。rustdsh 曾允许添加卡与行编辑卡同时展开两份草稿，
//! 切换时也不会收起另一张。状态写成纯函数便于单测锁定。

/// 提供方卡片的开合焦点：行编辑目标 + 添加卡是否打开。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProviderFormFocus {
    /// 正在编辑的提供方 id；`None` = 没有行编辑卡。
    pub editing: Option<String>,
    /// 添加卡是否打开。
    pub add_open: bool,
}

/// 点行内「编辑」后：同一张再点收起，否则切到该张；添加卡一律收起。
pub fn focus_after_edit(current: &ProviderFormFocus, clicked: &str) -> ProviderFormFocus {
    ProviderFormFocus {
        editing: if current.editing.as_deref() == Some(clicked) {
            None
        } else {
            Some(clicked.to_string())
        },
        add_open: false,
    }
}

/// 点「添加提供方」后：打开添加卡，行编辑卡一律收起。
pub fn focus_after_add(current: &ProviderFormFocus) -> ProviderFormFocus {
    ProviderFormFocus {
        editing: None,
        add_open: !current.add_open,
    }
}

/// 关掉添加卡（取消/提交）：行编辑焦点不变。
pub fn focus_after_add_closed(current: &ProviderFormFocus) -> ProviderFormFocus {
    ProviderFormFocus { editing: current.editing.clone(), add_open: false }
}

/// 编辑卡「模型」节是否已脱离继承（web `ProviderEditor` 的 `overridden` =
/// 用户层拥有 `models` 数组，决定头行的「已自定义」+「恢复默认」）。
///
/// rustdsh 的模型表总落在提供方条目上，没有「层」可问，改按内容比：目录
/// 内置的提供方（`catalog_default = Some(目录默认的模型 ID)`）已存 ID 与
/// 默认**逐项相同**（含顺序）= 仍在继承；目录外的手写声明提供方
/// （`catalog_default = None`）没有可继承的目录，创建时模型就是用户写的，
/// 恒为已自定义。
pub fn models_customized(catalog_default: Option<&[String]>, persisted_ids: &[String]) -> bool {
    match catalog_default {
        Some(default) => default != persisted_ids,
        None => true,
    }
}

/// 目录项的默认模型 ID 表：`Some(空表)` = 该目录项没有默认模型（Amazon
/// Bedrock 等，空表即继承态）；`None` = 不在目录里（手写声明）。目录以
/// `(id, 默认模型)` 序列传入。
pub fn catalog_default_models<'a>(
    catalog: impl IntoIterator<Item = (&'a str, &'a str)>,
    provider: &str,
) -> Option<Vec<String>> {
    catalog
        .into_iter()
        .find(|(id, _)| *id == provider)
        .map(|(_, model)| {
            if model.is_empty() {
                Vec::new()
            } else {
                vec![model.to_string()]
            }
        })
}

/// 一行模型草稿落盘时的字段值（编辑卡保存 / 「添加自定义提供方」卡创建共用）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelRecord {
    pub id: String,
    pub display_name: String,
    pub context_window: String,
    pub max_tokens: String,
    /// 推理档位声明；`None` = 未声明（沿用目录能力）。
    pub reasoning_efforts: Option<Vec<crate::reasoning_efforts::ReasoningEffort>>,
    pub modalities: Vec<String>,
}

/// 一行草稿的文本 → 落盘字段。没有 ID 的行返回 `None`。容量归一成能往返的
/// 最短写法（读不出的原样留着，由别处校验）；推理声明非法时不写盘（同卡级
/// 路径语义）。
#[allow(clippy::too_many_arguments)]
pub fn model_record(
    id: String,
    name: String,
    ctx: String,
    max: String,
    reason: String,
    modalities: Vec<String>,
) -> Option<ModelRecord> {
    if id.is_empty() {
        return None;
    }
    let declared = if reason.is_empty() {
        None
    } else {
        let entries = crate::reasoning_efforts::parse_declaration(&reason);
        crate::reasoning_efforts::validate(&entries).is_none().then_some(entries)
    };
    Some(ModelRecord {
        id,
        display_name: name,
        context_window: crate::capacity::normalize_capacity(&ctx).unwrap_or_else(|| ctx.clone()),
        max_tokens: crate::capacity::normalize_capacity(&max).unwrap_or_else(|| max.clone()),
        reasoning_efforts: declared,
        modalities,
    })
}

/// 草稿行 → 模型表：没有 ID 的行跳过，重复 ID 只留第一行。
pub fn model_records<I>(records: I) -> Vec<ModelRecord>
where
    I: IntoIterator<Item = Option<ModelRecord>>,
{
    records
        .into_iter()
        .flatten()
        .fold(Vec::new(), |mut acc, record| {
            if !acc.iter().any(|kept| kept.id == record.id) {
                acc.push(record);
            }
            acc
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn focus(editing: Option<&str>, add_open: bool) -> ProviderFormFocus {
        ProviderFormFocus { editing: editing.map(str::to_string), add_open }
    }

    fn ids(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn editing_one_provider_closes_the_add_card() {
        let next = focus_after_edit(&focus(None, true), "zai");
        assert_eq!(next.editing.as_deref(), Some("zai"));
        assert!(!next.add_open);
    }

    #[test]
    fn clicking_the_same_row_edit_again_collapses_it() {
        let next = focus_after_edit(&focus(Some("zai"), false), "zai");
        assert_eq!(next.editing, None);
        assert!(!next.add_open);
    }

    #[test]
    fn editing_another_provider_switches_the_single_card() {
        let next = focus_after_edit(&focus(Some("zai"), false), "火山");
        assert_eq!(next.editing.as_deref(), Some("火山"));
    }

    #[test]
    fn opening_the_add_card_closes_the_row_editor() {
        let next = focus_after_add(&focus(Some("zai"), false));
        assert_eq!(next.editing, None);
        assert!(next.add_open);
        // 再点一次「添加」收起，仍不恢复行编辑
        let closed = focus_after_add(&next);
        assert_eq!(closed.editing, None);
        assert!(!closed.add_open);
        assert_eq!(focus_after_add_closed(&next), focus(None, false));
    }

    #[test]
    fn a_catalog_provider_stays_inherited_while_its_rows_match_the_default() {
        let default = ids(&["claude-3-7-sonnet-latest"]);
        assert!(!models_customized(Some(&default), &ids(&["claude-3-7-sonnet-latest"])));
        // 多了一行、少了一行、换了 ID、调了顺序都算已自定义
        assert!(models_customized(
            Some(&default),
            &ids(&["claude-3-7-sonnet-latest", "claude-3-5-haiku-latest"]),
        ));
        assert!(models_customized(Some(&default), &ids(&[])));
        assert!(models_customized(Some(&default), &ids(&["claude-3-5-haiku-latest"])));
        let pair = ids(&["a", "b"]);
        assert!(!models_customized(Some(&pair), &ids(&["a", "b"])));
        assert!(models_customized(Some(&pair), &ids(&["b", "a"])));
    }

    #[test]
    fn a_declared_provider_is_always_customized() {
        // 手写声明的提供方：创建时就得写模型，没有目录可继承
        assert!(models_customized(None, &ids(&["doubao-seed-1-6"])));
        assert!(models_customized(None, &ids(&[])));
    }

    #[test]
    fn a_catalog_entry_without_a_default_model_inherits_an_empty_list() {
        let catalog = [
            ("anthropic", "claude-3-7-sonnet-latest"),
            ("amazon-bedrock", ""),
        ];
        assert_eq!(
            catalog_default_models(catalog, "anthropic"),
            Some(ids(&["claude-3-7-sonnet-latest"]))
        );
        // 空表即继承态：存着空表的目录项不显示「已自定义」
        let bedrock = catalog_default_models(catalog, "amazon-bedrock").unwrap();
        assert!(bedrock.is_empty());
        assert!(!models_customized(Some(&bedrock), &ids(&[])));
        assert!(models_customized(Some(&bedrock), &ids(&["anthropic.claude-3-5"])));
        assert_eq!(catalog_default_models(catalog, "huoshan"), None);
    }

    #[test]
    fn a_draft_row_becomes_a_record_only_with_an_id() {
        assert_eq!(
            model_record(String::new(), "名".into(), "1M".into(), "8K".into(), String::new(), vec![]),
            None
        );
        let record = model_record(
            "m-1".into(),
            "名字".into(),
            "128K".into(),
            "8192".into(),
            "off,low,medium,high".into(),
            vec!["text".into(), "image".into()],
        )
        .unwrap();
        assert_eq!(record.id, "m-1");
        assert_eq!(record.display_name, "名字");
        // 容量归一成能往返的最短写法（128000 → 128K；不是整千的照写）
        assert_eq!(record.context_window, "128K");
        assert_eq!(record.max_tokens, "8192");
        assert_eq!(record.reasoning_efforts.as_ref().map(Vec::len), Some(4));
        assert_eq!(record.modalities, ids(&["text", "image"]));
    }

    #[test]
    fn an_invalid_reasoning_declaration_is_not_written() {
        let record = model_record(
            "m-1".into(),
            String::new(),
            "abc".into(),
            String::new(),
            "off".into(),
            vec![],
        )
        .unwrap();
        // 只有 off 一档不合法 → 不声明；读不出的容量原样留着等校验
        assert_eq!(record.reasoning_efforts, None);
        assert_eq!(record.context_window, "abc");
        assert_eq!(record.max_tokens, "");
    }

    #[test]
    fn the_model_table_skips_nameless_rows_and_keeps_the_first_of_a_duplicate_id() {
        let row = |id: &str, name: &str| {
            model_record(id.to_string(), name.to_string(), String::new(), String::new(), String::new(), vec![])
        };
        let table = model_records([row("a", "第一"), None, row("a", "第二"), row("b", "")]);
        let names: Vec<&str> = table.iter().map(|record| record.display_name.as_str()).collect();
        assert_eq!(names, ["第一", ""]);
        assert!(model_records([None, None]).is_empty());
    }
}
