//! 通用小件：Markdown 渲染块、图标按钮、tooltip、卡片、行内分隔点等。
//!
//! 这些组件不依赖 AppView（回调一律经泛型闭包注入），可以被任何面板复用。


use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::menu::{DropdownMenu as _, PopupMenu};
use gpui_component::{tag::Tag, tooltip::Tooltip, Icon, IconName, Placement, Sizable as _, Size, StyledExt};
use gpui_base::text::{TextView, TextViewStyle};

use crate::theme;
use crate::chat::FileKind;

/// markdown 拆分：文本段 + 围栏代码段。
enum MdSegment {
    Text(String),
    Code { lang: String, code: String },
}

/// 按 ``` 围栏拆分（粗粒度但稳定）。未闭合围栏按 CommonMark 语义「延伸到
/// 文档末尾」直接渲染为代码卡——流式期间 web 的增量解析器同样把尾部未闭
/// 合围栏作为 code 块增量渲染（0.1.2-alpha.3 openFence：已完成行冻结、只
/// 重析最后一行 + 当前行），闭合前后同一张卡，不再回退成正文文本。
fn split_markdown(md: &str) -> Vec<MdSegment> {
    let newline = "
";
    let mut segments = Vec::new();
    let mut text_buf = String::new();
    let mut lines = md.lines().peekable();
    while let Some(line) = lines.next() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            if !text_buf.trim().is_empty() {
                segments.push(MdSegment::Text(text_buf.clone()));
                text_buf.clear();
            }
            let lang = trimmed.trim_start_matches("```").trim().to_string();
            let mut code = String::new();
            for inner in lines.by_ref() {
                if inner.trim_start().starts_with("```") {
                    break;
                }
                code.push_str(inner);
                code.push_str(newline);
            }
            let lang = if lang.is_empty() { "text".into() } else { lang };
            let code = code.trim_end_matches(newline).to_string();
            // 未闭合（流式中）：照常出代码卡（内容随后续 chunk 增长）。
            segments.push(MdSegment::Code { lang, code });
        } else {
            text_buf.push_str(line);
            text_buf.push_str(newline);
        }
    }
    if !text_buf.trim().is_empty() {
        segments.push(MdSegment::Text(text_buf));
    }
    segments
}

/// 用 `TextView::markdown` 渲染一段 markdown，样式对齐 web 版
/// MarkdownText.module.css + 字号标尺。
#[derive(IntoElement)]
pub(crate) struct MarkdownBlock {
    pub(crate) text: String,
    pub(crate) id: usize,
}

impl RenderOnce for MarkdownBlock {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let mut style = TextViewStyle::default().with_paragraph_gap(rems(1.0));
        // 标题标尺对齐 web --dsw-font-markdown-h*：h1 21/30、h2 19/28、
        // h3 18/26、h4-h6 正文 14/24（600 字重在 vendor 主题内对齐）。
        // 0.7：标题字号/行高经 heading refine + with_heading_line_height 定制
        style = style.with_heading(|level| {
            let mut r = gpui::StyleRefinement::default();
            match level {
                1 => r = r.text_size(px(21.0)),
                2 => r = r.text_size(px(19.0)),
                3 => r = r.text_size(px(18.0)),
                _ => {}
            }
            r
        });
        style = style.with_heading_line_height(|level, _base| match level {
            1 => px(30.0),
            2 => px(28.0),
            3 => px(26.0),
            _ => px(theme::FONT_MARKDOWN_BASE_LEADING),
        });
        style = style.with_dark(true);

        let segments = split_markdown(&self.text);
        let mut col = div().w_full().min_w_0().v_flex().gap(px(12.0));
        for (i, seg) in segments.into_iter().enumerate() {
            match seg {
                MdSegment::Text(text) => {
                    if text.trim().is_empty() {
                        continue;
                    }
                    let view = TextView::markdown(self.id * 1000 + i * 2, text);
                    col = col.child(
                        view.text_size(px(theme::FONT_MARKDOWN_BASE))
                            .line_height(px(theme::FONT_MARKDOWN_BASE_LEADING))
                            .style(style.clone())
                            // [dsh] 链接点击分流：守卫（空/悬空引用不打开）
                            // + 真实路径优先路由侧栏预览（0.7 官方缝）
                            .on_link_click(move |url, _ev, _window, cx| {
                                if !gpui_base::text::dsh_openable(url) {
                                    return;
                                }
                                if !url.contains("://")
                                    && !url.starts_with("mailto:")
                                    && gpui_base::text::try_relative_file_opener(url, cx)
                                {
                                    return;
                                }
                                cx.open_url(url);
                            }),
                    );
                }
                MdSegment::Code { lang, code } => {
                    // #8 语法高亮：代码段交回 TextView 渲染（vendor
                    // CodeBlock：SyntaxHighlighter 按语言高亮 + 复制钮经
                    // code_block_actions——上游 web CodeBlock 同形）。
                    // 以围栏块喂回 markdown 管线（lang 保留高亮路由）
                    let fenced = if lang.is_empty() {
                        format!("```
{code}
```")
                    } else {
                        format!("```{lang}
{code}
```")
                    };
                    let mut view = TextView::markdown(self.id * 1000 + i * 2 + 1, fenced);
                    view = view.code_block_actions(|block, _window, cx| {
                        let text = block.code().to_string();
                        let mut btn = div()
                            .id(SharedString::from(format!("md-code-copy-{}", block.code().len())))
                            .flex()
                            .items_center()
                            .gap(px(4.0))
                            .px(px(6.0))
                            .py(px(2.0))
                            .rounded(px(6.0))
                            .cursor_pointer()
                            .text_color(theme::t().text_3)
                            .hover(|st| st.text_color(theme::t().text).bg(theme::t().hover))
                            .on_click(move |_, _, cx| {
                                cx.write_to_clipboard(gpui::ClipboardItem::new_string(
                                    text.to_string(),
                                ));
                            })
                            .child(Icon::new(IconName::Copy).size(px(12.0)))
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .line_height(px(14.0))
                                    .child("复制"),
                            );
                        if let Some(lang) = block.lang() {
                            btn = btn.child(
                                div()
                                    .text_size(px(11.0))
                                    .line_height(px(14.0))
                                    .text_color(theme::t().text_3)
                                    .child(lang.to_string()),
                            );
                        }
                        let _ = cx;
                        btn
                    });
                    col = col.child(
                        view.text_size(px(13.0))
                            .line_height(px(22.0))
                            .font_family(theme_mono()),
                    );
                }
            }
        }
        col
    }
}
/// 用 `TextView::html` 渲染一段 html（#7 documentpreview html 格式）：
/// vendor 基础 HTML 标签内容阅读器（无 CSS——样式走主题默认）。
/// dock 预览 Editor 化后暂未构造（html 走源码形态）；TextView 宽度
/// 专项（#30）解决富渲染后回归使用。
#[allow(dead_code)]
#[derive(IntoElement)]
pub(crate) struct HtmlBlock {
    pub(crate) text: String,
    pub(crate) id: usize,
}

impl RenderOnce for HtmlBlock {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let view = TextView::html(self.id, self.text);
        view.text_size(px(theme::FONT_MARKDOWN_BASE))
            .line_height(px(theme::FONT_MARKDOWN_BASE_LEADING))
            .font_family(theme_mono())
            // [dsh] 链接点击分流（同 MarkdownBlock）
            .on_link_click(|url, _ev, _window, cx| {
                if !gpui_base::text::dsh_openable(url) {
                    return;
                }
                if !url.contains("://")
                    && !url.starts_with("mailto:")
                    && gpui_base::text::try_relative_file_opener(url, cx)
                {
                    return;
                }
                cx.open_url(url);
            })
    }
}

/// hover 提示（gpui-component Tooltip）。
pub(crate) fn tip(text: &'static str) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    move |_window, cx| cx.new(|_| Tooltip::new(text)).into()
}

/// 带键位 chip 的 tooltip（web Tooltip shortcutKeys：如停止=双 Esc）。
/// 镜像官方 Tooltip chrome（popover 面/描边/圆角/间距），键位 chip 走
/// 官方 Kbd appearance(false) 文本形（muted 弱化）。
pub(crate) struct TipKeys {
    pub(crate) text: &'static str,
    pub(crate) keys: &'static [&'static str],
}

impl gpui::Render for TipKeys {
    fn render(&mut self, _window: &mut Window, _cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let tokens = crate::theme::t();
        div()
            .h_flex()
            .m_3()
            .bg(tokens.surface)
            .text_color(tokens.text)
            .border_1()
            .border_color(tokens.border_l2)
            .shadow_md()
            .rounded(px(8.0))
            .justify_between()
            .py_0p5()
            .px_2()
            .text_sm()
            .gap_3()
            .child(self.text)
            .child(
                div()
                    .text_xs()
                    .flex_shrink_0()
                    .text_color(tokens.text_3)
                    .h_flex()
                    .gap_1()
                    .children(self.keys.iter().map(|k| {
                        gpui_component::kbd::Kbd::new(
                            gpui::Keystroke::parse(k).expect("static keystroke"),
                        )
                        .appearance(false)
                    })),
            )
            .into_element()
    }
}

/// 带键位 chip 的 tooltip 工厂（web Tooltip shortcutKeys 位）。
pub(crate) fn tip_keys(
    text: &'static str,
    keys: &'static [&'static str],
) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    move |_window, cx| cx.new(|_| TipKeys { text, keys }).into()
}

/// 28px 方形图标按钮（web `.iconButton` / FrontendControls `.tool`：28×28、
/// 圆角 `--dsw-radius-sm` = **R8**）。曾用 `rounded_full()` 画成圆形——上游
/// 只有「添加附件 / 队列行动作 / 发送」这三类 999px 胶囊钮，其余图标钮都是 R8。
/// 官方 `Button`（custom 变体）承载 hover/active/焦点环/a11y 角色/tooltip；
/// 几何与色值经实例样式钉在 web 标尺（见 `kit.rs`）。
pub(crate) fn icon_btn(
    id: &'static str,
    icon: IconName,
    color: impl Into<Hsla>,
    tooltip: &'static str,
    cx: &App,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Button {
    Button::new(id)
        .custom(crate::kit::quiet(cx, color))
        .icon(icon)
        .with_size(Size::Medium)
        .size(px(28.0))
        .flex_none()
        .rounded(px(dsh_gpui::ui_metrics::RADIUS_SM_PX))
        .cursor_pointer()
        .tooltip(tooltip)
        .on_click(on_click)
}

/// 28px 胶囊图标按钮（上游 InputBar `.add`：999px 正圆 + `--dsw-specific-selector`
/// 填充 + 主色字形）。只给输入卡「+」这一类用；其余单图标钮走 icon_btn 的 R8。
pub(crate) fn icon_btn_round(
    id: &'static str,
    icon: IconName,
    color: impl Into<Hsla>,
    fill: impl Into<gpui::Rgba>,
    tooltip: &'static str,
    cx: &App,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Button {
    Button::new(id)
        .custom(crate::kit::quiet(cx, color))
        .icon(icon)
        .with_size(Size::Medium)
        .size(px(dsh_gpui::ui_metrics::ICON_BUTTON_SIZE_PX))
        .flex_none()
        .rounded_full()
        .bg(fill.into())
        .cursor_pointer()
        .tooltip(tooltip)
        .on_click(on_click)
}

/// icon_btn 的自定义资产版（官方 icons 目录之外的 svg 走自有资产，
/// 如回形针——上游 IconPaperclipOutline16）。
pub(crate) fn svg_icon_btn(
    id: &'static str,
    icon_path: &'static str,
    color: impl Into<Hsla>,
    tooltip: &'static str,
    cx: &App,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Button {
    Button::new(id)
        .custom(crate::kit::quiet(cx, color))
        .icon(Icon::default().path(icon_path))
        .with_size(Size::Medium)
        .size(px(28.0))
        .flex_none()
        .rounded(px(dsh_gpui::ui_metrics::RADIUS_SM_PX))
        .cursor_pointer()
        .tooltip(tooltip)
        .on_click(on_click)
}

/// 头部工具钮（上游 FilesBody `.tool`：28×28、R8、二级字，hover 升一级 +
/// 铺底；tooltip 在下方、延迟 500ms）。字形是自有资产且尺寸不在官方档位里
/// （15px）——走子元素，并清掉官方给带子元素按钮的左右内距；子元素不设
/// 字色，随按钮的前景（含 hover 升色）走。
pub(crate) fn svg_tool_btn(
    id: impl Into<ElementId>,
    icon_path: &'static str,
    glyph: f32,
    tooltip: &'static str,
    cx: &App,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Button {
    let tk = theme::t();
    Button::new(id)
        .custom(crate::kit::quiet_hover_fg(cx, tk.text_2, tk.text))
        .size(px(dsh_gpui::ui_metrics::ICON_BUTTON_SIZE_PX))
        .flex_none()
        .p_0()
        .rounded(px(dsh_gpui::ui_metrics::RADIUS_SM_PX))
        .cursor_pointer()
        .tooltip(tooltip)
        .tooltip_placement(Placement::Bottom)
        .tooltip_show_delay(std::time::Duration::from_millis(500))
        .on_click(on_click)
        .child(Icon::default().path(icon_path).size(px(glyph)))
}

/// 开关形工具钮（上游 FilesBody `.tool` + `.searchTool`：`aria-pressed` /
/// `aria-expanded` 为真时一级字 + hover 底常驻）。头部搜索钮 28×28 / 15px
/// 字形，搜索栏里的眼睛与清除钮 24×24 / 14px，尺寸由调用处给。栏内提示不设
/// 延迟——上游 Tooltip 默认 0ms，只有头部工具钮显式给 500ms。`pressed` 只管
/// 外观与无障碍状态，开合状态在调用方。
pub(crate) fn bar_tool_btn(
    id: impl Into<ElementId>,
    icon_path: &'static str,
    glyph: f32,
    size: f32,
    tooltip: &'static str,
    pressed: bool,
    cx: &App,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Button {
    bar_expand_btn_inner(id, icon_path, glyph, size, tooltip.into(), pressed, cx, on_click)
        .toggled(pressed)
}

/// [`bar_tool_btn`] 的「展开」变体（上游搜索设置钮 `aria-haspopup="dialog"` +
/// `aria-expanded={settings}`，外观与开关钮相同）：状态报成 expanded 而不是
/// pressed。提示文案收 `SharedString`。
pub(crate) fn bar_expand_btn(
    id: impl Into<ElementId>,
    icon_path: &'static str,
    glyph: f32,
    size: f32,
    tooltip: impl Into<SharedString>,
    expanded: bool,
    cx: &App,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Button {
    let button = bar_expand_btn_inner(id, icon_path, glyph, size, tooltip.into(), expanded, cx, on_click);
    button.aria_expanded(expanded)
}

fn bar_expand_btn_inner(
    id: impl Into<ElementId>,
    icon_path: &'static str,
    glyph: f32,
    size: f32,
    tooltip: SharedString,
    pressed: bool,
    cx: &App,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Button {
    let tk = theme::t();
    Button::new(id)
        .custom(crate::kit::quiet_hover_fg(cx, tk.text_2, tk.text))
        .size(px(size))
        .flex_none()
        .p_0()
        .rounded(px(dsh_gpui::ui_metrics::RADIUS_SM_PX))
        .cursor_pointer()
        .tooltip(tooltip)
        .tooltip_placement(Placement::Bottom)
        .tooltip_show_delay(std::time::Duration::ZERO)
        .when(pressed, |b| b.bg(tk.hover))
        .on_click(on_click)
        .child(
            Icon::default()
                .path(icon_path)
                .size(px(glyph))
                .when(pressed, |icon| icon.text_color(tk.text)),
        )
}

/// 搜索设置面板里的 `.tool`（头部的还原 / 关闭、规则行的删除）：28×28、15px
/// 字形、二级字，hover 升一级 + 铺底，提示在下方。上游这几枚的 `Tooltip` 没给
/// 延迟（默认 0ms——只有文件头部的工具钮显式 500ms）；删除钮的提示带规则
/// 路径（「删除 {path}」），所以文案收 `SharedString`。
pub(crate) fn settings_tool_btn(
    id: impl Into<ElementId>,
    icon_path: &'static str,
    tooltip: impl Into<SharedString>,
    cx: &App,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Button {
    let tk = theme::t();
    Button::new(id)
        .custom(crate::kit::quiet_hover_fg(cx, tk.text_2, tk.text))
        .size(px(dsh_gpui::ui_metrics::ICON_BUTTON_SIZE_PX))
        .flex_none()
        .p_0()
        .rounded(px(dsh_gpui::ui_metrics::RADIUS_SM_PX))
        .cursor_pointer()
        .tooltip(tooltip)
        .tooltip_placement(Placement::Bottom)
        .tooltip_show_delay(std::time::Duration::ZERO)
        .on_click(on_click)
        .child(
            Icon::default()
                .path(icon_path)
                .size(px(dsh_gpui::ui_metrics::FILES_TOOL_GLYPH_PX)),
        )
}

/// 折叠栏 36×36 图标钮（web rail `.collapsed .iconButton`：36×36、R12，一级字）。
/// 图标 18px 超出官方 Size 档位（16/24），走子元素自带尺寸，内距清零。
pub(crate) fn rail_icon(
    id: &'static str,
    icon: IconName,
    tooltip: &'static str,
    cx: &App,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Button {
    Button::new(id)
        .custom(crate::kit::quiet(cx, theme::t().text))
        .size(px(dsh_gpui::ui_metrics::SIDEBAR_RAIL_CONTROL_PX))
        .flex_none()
        .p_0()
        .rounded(px(dsh_gpui::ui_metrics::SIDEBAR_RAIL_RADIUS_PX))
        .cursor_pointer()
        .tooltip(tooltip)
        .on_click(on_click)
        .child(Icon::new(icon).size(px(dsh_gpui::ui_metrics::SIDEBAR_RAIL_ICON_PX)))
}

/// `rail_icon` 的自有资产版（官方 icons 目录之外的 svg，如 `icons/clock.svg`）。
pub(crate) fn rail_svg_icon(
    id: &'static str,
    icon_path: &'static str,
    tooltip: &'static str,
    cx: &App,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Button {
    Button::new(id)
        .custom(crate::kit::quiet(cx, theme::t().text))
        .size(px(dsh_gpui::ui_metrics::SIDEBAR_RAIL_CONTROL_PX))
        .flex_none()
        .p_0()
        .rounded(px(dsh_gpui::ui_metrics::SIDEBAR_RAIL_RADIUS_PX))
        .cursor_pointer()
        .tooltip(tooltip)
        .on_click(on_click)
        .child(Icon::default().path(icon_path).size(px(dsh_gpui::ui_metrics::SIDEBAR_RAIL_ICON_PX)))
}
/// 侧栏会话行（web .sessionRow：32px、r8、选中/hover 白 8%，
/// 右侧时间 hover 时切换为「…」操作钮）。操作钮是官方 Button.dropdown_menu：
/// 菜单内容由调用方经 `more_menu` 组装（与右键上下文菜单共用同一组装函数）。
pub(crate) fn session_row(
    index: usize,
    title: String,
    time_label: String,
    active: bool,
    blank: bool,
    running: bool,
    cx: &App,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    more_menu: impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static,
) -> Stateful<Div> {
    let id: SharedString = format!("session-{title}-{index}").into();
    let group: SharedString = format!("session-row-{index}").into();
    let group_time = group.clone();
    let group_more = group.clone();
    div()
        .id(id)
        .group(group)
        // 上游 Rows.module.css .sessionRow：H32、R12（标准单行 cell 档），
        // `padding-inline-start: calc(row-padding 12 − paint-inset 3)` = 9，
        // 行尾 8——底色内缩 3px 由左右内边距吸收（内容不动、底色窄 3px），
        // gap 取 --dsh-sidebar-label-gap 6。曾误用 R8 + 左 16。
        .h(px(dsh_gpui::ui_metrics::SIDEBAR_ROW_HEIGHT_PX))
        .flex()
        .items_center()
        .pl(px(dsh_gpui::ui_metrics::SIDEBAR_ROW_INSET_PX))
        .pr(px(dsh_gpui::ui_metrics::SIDEBAR_INLINE_PADDING_PX))
        .gap(px(dsh_gpui::ui_metrics::SIDEBAR_LABEL_GAP_PX))
        .rounded(px(dsh_gpui::ui_metrics::SIDEBAR_ROW_RADIUS_PX))
        .relative()
        .cursor_pointer()
        .map(|d| if active { d.bg(theme::t().hover) } else { d })
        .hover(|s| s.bg(theme::t().hover))
        .on_click(on_click)
        // leading 状态槽（上游 `Rows.tsx` 的 `<span className={css.slot}>`：
        // 16×20 定尺、flex:none、三级色）——运行中状态点落在这格，标题紧随
        // 其后（`.title { margin: 0 6px 0 label-gap }`）。恒占位：有无状态点
        // 都不移动标题（上游同构；旧实现把点 absolute 覆在行左内距里）。
        .child(
            div()
                .flex_none()
                .w(px(dsh_gpui::ui_metrics::SIDEBAR_SESSION_SLOT_W_PX))
                .h(px(dsh_gpui::ui_metrics::SIDEBAR_SESSION_SLOT_H_PX))
                .flex()
                .items_center()
                .justify_center()
                .text_color(theme::t().text_3)
                .when(running, |d| {
                    d.child(state_dot_ongoing(("sb-run-dot", index as u64)))
                }),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_size(px(theme::FONT_ROW))
                .line_height(px(20.0))
                .text_color(theme::t().text)
                .child(title),
        )
        // 空白会话行（web row.blank）：时间与 … 菜单都不渲染——
        // 行动词对不存在的内容无意义
        .when(!time_label.is_empty() && !blank, |d| {
            d.child(
                div()
                    .id(SharedString::from(format!("session-time-{index}")))
                    .flex_none()
                    // 上游 `.time { font-size: 10px; line-height: 16px;
                    // margin-inline-end: -1px }`
                    .text_size(px(dsh_gpui::ui_metrics::SIDEBAR_ROW_TIME_FONT_PX))
                    .line_height(px(dsh_gpui::ui_metrics::SIDEBAR_ROW_TIME_LEADING_PX))
                    .mr(px(-dsh_gpui::ui_metrics::SIDEBAR_ROW_TIME_TRAIL_PULL_PX))
                    .text_color(theme::t().text_3)
                    .group_hover(group_time, |s| s.opacity(0.0))
                    .child(time_label),
            )
        })
        .when(!blank, |d| {
            d.child(
                // hover 显现的「…」（web 会话行 hover 切换：time 让位给菜单钮）。
                // 官方下拉在 mouse down 就阻断冒泡并开合菜单——点「…」不会
                // 同时触发行点击（切换会话）
                Button::new(SharedString::from(format!("session-more-{index}")))
                    .custom(crate::kit::quiet_bg(cx, theme::t().text_3, theme::t().active))
                    // Small 档图标 14px（几何由下面的实例样式钉成 16px 方钮）
                    .with_size(Size::Small)
                    .icon(IconName::Ellipsis)
                    .size(px(16.0))
                    .p_0()
                    .flex_none()
                    .rounded(px(4.0))
                    .opacity(0.0)
                    .group_hover(group_more, |s| s.opacity(1.0))
                    .dropdown_menu(more_menu),
            )
        })
}
/// 按类型 + 尺寸渲染的文件类型图标（上游 FileTypeIcon：28×28 方形画布
/// body/mark 双层，body 按类色 tint、mark 白——树行/胶囊的 16px 用途；
/// 附件卡的 24×28 拉伸形仍走 chat::file_type_icon）。
pub(crate) fn file_kind_icon(kind: FileKind, size: f32) -> Div {
    let stem = kind.asset_stem();
    let mut d = div()
        .flex_none()
        .size(px(size))
        .relative()
        .child(
            svg()
                .path(SharedString::from(format!("filetype/{stem}-body.svg")))
                .size_full()
                .text_color(kind.color()),
        );
    if kind != FileKind::Other {
        d = d.child(
            svg()
                .path(SharedString::from(format!("filetype/{stem}-mark.svg")))
                .absolute()
                .size_full()
                .text_color(gpui::white()),
        );
    }
    d
}

/// 行内 2×2 分隔点（web .sep）。
pub(crate) fn dot_sep() -> Div {
    div().size(px(2.0)).rounded(px(1.0)).bg(theme::t().caption).mx_2()
}

/// 上游 `ui-primitives` StateDot 的 dot 形（solid states）：布局槽 10px，
/// 实心核 6px（css `.dot::after` inset 20%）。颜色由调用方的状态语义给：
/// done = `state-success-primary`（theme.green）、idle = `state-idle-primary`
/// （neutral-300/600，与 theme.scrollbar_thumb 同值）。
pub(crate) fn state_dot_solid(color: gpui::Rgba) -> Div {
    div()
        .size(px(10.0))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .child(div().size(px(6.0)).rounded_full().bg(color))
}

/// 上游 StateDot 的 ongoing 形（14px 转环）。GPUI 侧取静态近似：外环轨道
/// 0.25 + 恒定弧段——旋转/呼吸动画未复刻（见 backlog 偏差）。
pub(crate) fn state_dot_ring(color: gpui::Rgba) -> Div {
    div()
        .size(px(14.0))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .child(
            div()
                .size(px(14.0))
                .rounded_full()
                .border(px(2.0))
                .border_color(gpui::Rgba { r: color.r, g: color.g, b: color.b, a: 0.25 }),
        )
}

/// 工具行状态点（web StateDot：外层 10% 光晕 + 60% 实心内核，
/// 颜色由状态语义决定）。
pub(crate) fn state_dot(color: gpui::Rgba) -> Div {
    div()
        .size(px(8.0))
        .flex_none()
        .relative()
        .child(
            div()
                .absolute()
                .inset_0()
                .rounded_full()
                .bg(gpui::Rgba { r: color.r, g: color.g, b: color.b, a: 0.10 }),
        )
        .child(
            div()
                .absolute()
                .inset(px(1.5))
                .rounded_full()
                .bg(color),
        )
}

/// 运行中状态点的静态落位（10×10 方框；动画由调用点的 with_animation
/// 每帧驱动 `state_dot_ongoing_phase` 重绘八格亮度）。
pub(crate) fn state_dot_ongoing(id: impl Into<gpui::ElementId> + 'static) -> gpui::AnyElement {
    gpui::div()
        .size(px(10.0))
        .flex_none()
        .with_animation(
            id,
            gpui::Animation::new(std::time::Duration::from_millis(1000)).repeat(),
            |el, delta| el.child(state_dot_ongoing_phase(delta)),
        )
        .into_any_element()
}

/// ongoing 像素追逐（web StateDot .matrix：10px 网格八枚 2×2 外圈格，
/// 每格 base 0.15 不透明度，1s 步进关键帧 峰值 1 → 0.6 → 0.35 → 0.15，
/// 相位差 125ms/格顺时针；色 = 静态 deepseek-450 档）。
pub(crate) fn state_dot_ongoing_phase(delta: f32) -> Div {
    // 上游 MATRIX_CELLS：3×3 外圈顺时针（左上起）
    const MATRIX_CELLS: [(i32, i32); 8] =
        [(0, 0), (4, 0), (8, 0), (8, 4), (8, 8), (4, 8), (0, 8), (0, 4)];
    let color = gpui::rgba(theme::STATE_ONGOING_RGBA);
    let mut el = div().size(px(10.0)).relative().flex_none();
    let n = MATRIX_CELLS.len() as f32;
    for (i, (x, y)) in MATRIX_CELLS.iter().enumerate() {
        // 相位 = delta + (n - i)·0.125（对应上游 animation-delay (i-n)·125ms）
        let phase = (delta + (n - i as f32) * 0.125).fract();
        let opacity = if phase < 0.125 {
            1.0
        } else if phase < 0.25 {
            0.6
        } else if phase < 0.375 {
            0.35
        } else {
            0.15
        };
        el = el.child(
            div()
                .absolute()
                .left(px(*x as f32))
                .top(px(*y as f32))
                .size(px(2.0))
                .bg(gpui::Rgba { a: opacity, ..color }),
        );
    }
    el
}

/// 运行中的行扫光（web .row::after：300px 带自左滑向右，2.6s ease-out +
/// 10% 尾停后循环；左端渐变 = bg_base 60% 透明）。行容器需
/// relative + overflow_hidden，扫光为其最后 child。
///
/// 动画驱动：调用方以 `with_animation(Animation::new(SWEEP_PERIOD_MS)
/// .repeat().with_easing(row_sweep_easing))` 包裹本元素并按 delta 设置
/// `left`——gpui 每帧局部重绘、元素消失即停。曾用全局 100ms tick +
/// 墙钟 elapsed 计算位置，扫光每秒只跳 10 格，观感为顿挫的"扫过"。
pub(crate) const SWEEP_PERIOD_MS: u64 = 2600;
pub(crate) const SWEEP_BAND: f32 = 300.0;

/// web keyframes：前 90% 自左 ease-out 走到右端，后 10% 停驻后循环。
pub(crate) fn row_sweep_easing(t: f32) -> f32 {
    let p = (t / 0.9).min(1.0);
    1.0 - (1.0 - p) * (1.0 - p)
}

pub(crate) fn row_sweep_band() -> Div {
    let base = theme::t().bg_base;
    let peak = gpui::Rgba { r: base.r, g: base.g, b: base.b, a: 0.6 };
    let band = SWEEP_BAND;
    // gpui linear_gradient 仅两个 stop：左右两半各一条渐变合成中峰（≈css 55%）
    div()
        .absolute()
        .top_0()
        .bottom_0()
        .left(px(0.))
        .w(px(band))
        .child(
            div()
                .absolute()
                .left_0()
                .top_0()
                .bottom_0()
                .w(px(band / 2.0))
                .bg(gpui::linear_gradient(
                    90.0,
                    gpui::linear_color_stop(gpui::transparent_black(), 0.0),
                    gpui::linear_color_stop(peak, 1.0),
                )),
        )
        .child(
            div()
                .absolute()
                .right_0()
                .top_0()
                .bottom_0()
                .w(px(band / 2.0))
                .bg(gpui::linear_gradient(
                    90.0,
                    gpui::linear_color_stop(peak, 0.0),
                    gpui::linear_color_stop(gpui::transparent_black(), 1.0),
                )),
        )
}
/// 展开体行数上限（web CHAT_READ/DIFF_MAX_LINES = 8：头 4 + 尾 4，
/// 中段以「… 其余 N 行」折叠钮开合）。
const CARD_MAX_LINES: usize = 8;

/// 轮次过程折叠控制行（web TurnProcessNodeView .root：全宽 33px、
/// 底部 l2 分隔线、label 14/24 secondary 省略 + chevron 16 tertiary
/// （闭→右/开→下，web 为 -90°→0° 旋转同观感）、闭合时下距 8px）。
pub(crate) fn turn_process_control(
    uid: u64,
    label: &str,
    activity: Option<dsh_gpui::ProcessActivity>,
    open: bool,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    use dsh_gpui::ui_metrics as m;
    let tk = theme::t();
    let group: SharedString = format!("proc-row-{uid}").into();
    // 上游 PROCESS_ICONS：活动类目 → 图标；rustdsh 用 gpui-component 的近似图标。
    let icon = match activity {
        Some(dsh_gpui::ProcessActivity::Search) => IconName::Search,
        Some(dsh_gpui::ProcessActivity::Commands) | Some(dsh_gpui::ProcessActivity::Code) => {
            IconName::SquareTerminal
        }
        Some(dsh_gpui::ProcessActivity::WebSearch) => IconName::Globe,
        Some(dsh_gpui::ProcessActivity::Subagents) => IconName::Bot,
        Some(dsh_gpui::ProcessActivity::Plan) => IconName::LayoutDashboard,
        Some(dsh_gpui::ProcessActivity::Questions) => IconName::Inbox,
        // 纯上下文注入组（上游 IconContextInjectionOutlineRegular；组件图标
        // 集无 import 形，用向下箭头近似「注入」——同 #97 图标近似策略，
        // 偏差登记 backlog #115）
        Some(dsh_gpui::ProcessActivity::Context) => IconName::ArrowDown,
        // read/readImage/write/edit（上游 Browse / Edit）→ 文件图标
        _ => IconName::File,
    };
    div()
        .id(("turn-process", uid))
        .group(group.clone())
        .w_full()
        .flex()
        .items_center()
        .gap(px(m::PROCESS_ROW_GAP_PX))
        // 上游 `.title[aria-expanded=true] { padding-bottom: 8px }`：只有展开态
        // 才有下内距；旧实现是 33px 定高 + 常驻底边发丝 + 未展开再加 8px 外距。
        .when(open, |d| d.pb(px(m::PROCESS_ROW_OPEN_PAD_BOTTOM_PX)))
        .text_size(px(m::PROCESS_ROW_FONT_PX))
        .line_height(px(m::PROCESS_ROW_LEADING_PX))
        .text_color(tk.text_3)
        .hover(|s| s.text_color(tk.text_2))
        .cursor_pointer()
        .on_click(on_toggle)
        // leading：16×16 盒，活动图标与 chevron 叠放——静止显图标，hover /
        // 展开切 chevron（上游 `.activityIcon` / `.chevron` opacity 规则）
        .child(
            div()
                .relative()
                .flex_none()
                .size(px(m::PROCESS_LEADING_BOX_PX))
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            Icon::new(icon)
                                .size(px(m::PROCESS_LEADING_ICON_PX))
                                .text_color(tk.text_3),
                        )
                        .when(open, |d| d.opacity(0.0))
                        .group_hover(group.clone(), |s| s.opacity(0.0)),
                )
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            Icon::new(if open { IconName::ChevronUp } else { IconName::ChevronDown })
                                .size(px(m::PROCESS_LEADING_ICON_PX))
                                .text_color(tk.text_3),
                        )
                        .opacity(if open { 1.0 } else { 0.0 })
                        .group_hover(group, |s| s.opacity(1.0)),
                ),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .child(label.to_string()),
        )
}

/// 折叠行（web FoldToggle + .expand：左对齐、tertiary、hover secondary）。
/// 点击回调由持有状态的渲染站点注入。
pub(crate) fn fold_toggle(
    uid: u64,
    hidden: usize,
    expanded: bool,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let label = if expanded {
        "收起".to_string()
    } else {
        format!("… 其余 {hidden} 行")
    };
    div()
        .id(("tool-fold", uid))
        .w_full()
        .cursor_pointer()
        .text_color(theme::t().text_3)
        .hover(|s| s.text_color(theme::t().text_2))
        .on_click(on_toggle)
        .child(label)
}

/// web ExitCodeBadge（Tag neutral 内嵌 4px 红点，#35①）：命令退出胶囊——
/// 失败码/码缺失/信号的行尾中性胶囊；几何照 Tag.module.css（r999、
/// padding 1/8、11/17 w500、底 module-platform、字 label-secondary）。
/// chip 形态走官方 `Tag`（`kit::chip`），几何由实例样式钉在 web 标尺。
pub(crate) fn exit_code_badge(label: String) -> Tag {
    let tk = theme::t();
    crate::kit::chip(tk.module_platform, tk.text_2)
        .flex_none()
        .gap(px(5.0))
        .rounded_full()
        .px(px(8.0))
        .py(px(1.0))
        .whitespace_nowrap()
        .child(
            div()
                .size(px(4.0))
                .flex_none()
                .rounded_full()
                .bg(tk.error),
        )
        .child(crate::kit::label(label, 11.0, 17.0).font_weight(gpui::FontWeight::MEDIUM))
}

/// 终端卡（web TerminalBlock .block/.header/.output，行内绑定：
/// mono 12/18、banner 上限 150 内滚动、输出上限 224 内滚动、gutter 30px
/// 状态点列）。running 只画 banner；settled 有 l2 分隔线 + 输出（空输出
/// 画「无输出」占位）。退出状态由 seam 标记解析而来（#35①）：失败退出
/// 点转红 + banner 附状态 pill；调用级 error（spawn/超时）保持红点。
/// output 传已剥标记的 body（标记留在正文会双重渲染）。
pub(crate) fn terminal_card(
    uid: u64,
    command: &str,
    cwd: &str,
    output: Option<&str>,
    running: bool,
    error: bool,
    exit: Option<&dsh_gpui::ShellExit>,
    expanded: bool,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static + Clone,
) -> Div {
    let exit_failed = exit.map(dsh_gpui::shell_exit_failed).unwrap_or(false);
    let dot_color = if running {
        theme::t().accent
    } else if error || exit_failed {
        theme::t().error
    } else {
        theme::t().green
    };
    let cwd_label = prompt_label(cwd);
    let body = command.strip_suffix('\n').unwrap_or(command);
    let command_lines: Vec<&str> = if body.is_empty() { vec![""] } else { body.split('\n').collect() };
    // prompt 行（cwd 标注整次调用，只在首行出现；后续行裸 `$` 对齐）
    let mut prompt = div().v_flex().min_w_0().flex_1();
    for (i, line) in command_lines.iter().enumerate() {
        prompt = prompt.child(
            div()
                .flex()
                .items_baseline()
                .gap_2()
                .min_w_0()
                .line_height(px(18.0))
                .child(
                    div()
                        .flex_none()
                        .font_family(theme_mono())
                        .text_size(px(12.0))
                        .text_color(theme::t().text_3)
                        .child(if i == 0 { cwd_label.clone() } else { "$".to_string() }),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .font_family(theme_mono())
                        .text_size(px(12.0))
                        .text_color(theme::t().text)
                        .child(line.to_string()),
                ),
        );
    }
    // banner：settled 且有非空输出时附「复制」（复制原始输出）；失败
    // 退出的状态 pill 在复制钮之前（web Pill+css.status：中性胶囊红字、
    // 顶齐首行）
    let status_pill = exit
        .and_then(dsh_gpui::shell_exit_label)
        .map(|label| {
            let tk = theme::t();
            crate::kit::chip(tk.module_platform, tk.error)
                .flex_none()
                .rounded_full()
                .px(px(8.0))
                .py(px(1.0))
                .whitespace_nowrap()
                .child(crate::kit::label(label, 11.0, 17.0).font_weight(gpui::FontWeight::MEDIUM))
        });
    let mut banner = div()
        .id(("term-banner", uid))
        .relative()
        .flex()
        .items_start()
        .gap_3()
        .pt(px(9.0))
        .pr(px(14.0))
        .pb(px(9.0))
        .pl(px(30.0))
        .child(prompt);
    if let Some(pill) = status_pill {
        banner = banner.child(pill);
    }
    if !running
        && let Some(text) = output
        && !text.trim().is_empty()
    {
        let raw = text.to_string();
        banner = banner.child(
            div()
                .id(("term-copy", uid))
                .flex_none()
                .cursor_pointer()
                .font_family(theme_mono())
                .text_size(px(13.0))
                .line_height(px(18.0))
                .text_color(theme::t().text_2)
                .hover(|s| s.text_color(theme::t().text))
                .on_click(move |_, _, cx| {
                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(raw.clone()));
                })
                .child("复制"),
        );
    }
    let mut card = div()
        .relative()
        .ml_1()
        .mt_1()
        .mb_1()
        .overflow_hidden()
        .rounded(px(12.0))
        .bg(theme::t().code_bg)
        .child(banner);
    // 状态点：卡片自己的 gutter 列（左 8px），对首行行盒垂直居中
    card = card.child(
        div()
            .absolute()
            .left(px(8.0))
            .top(px(14.0))
            .child(state_dot(dot_color)),
    );
    if !running {
        // web .ioDivider（alpha.4）：0.5px 发丝
card = card.child(div().h(px(0.5)).w_full().bg(theme::t().border_l2));
        let empty = output.map(|o| o.trim().is_empty()).unwrap_or(true);
        if empty {
            card = card.child(
                div()
                    .pt(px(12.0))
                    .pr(px(14.0))
                    .pb(px(12.0))
                    .pl(px(30.0))
                    .font_family(theme_mono())
                    .text_size(px(12.0))
                    .line_height(px(18.0))
                    .text_color(theme::t().text_3)
                    .child("无输出"),
            );
        } else {
            let text = output.unwrap_or_default();
            // web TerminalBlock 输出：8 行上限折叠（卡内不内滚——
            // 曾用 max_h + overflow_y_scroll + occlude，滚轮大面积死区）
            let out_lines: Vec<&str> = text.lines().collect();
            let out_total = out_lines.len();
            let out_hidden = out_total.saturating_sub(CARD_MAX_LINES);
            let out_capped = out_hidden > 0 && !expanded;
            let (out_head, out_tail) = if out_capped {
                (CARD_MAX_LINES - CARD_MAX_LINES / 2, CARD_MAX_LINES / 2)
            } else {
                (out_total, 0)
            };
            let mut out = div()
                .id(("term-out", uid))
                .pt(px(12.0))
                .pr(px(14.0))
                .pb(px(12.0))
                .pl(px(30.0))
                .overflow_x_scroll()
                .font_family(theme_mono())
                .text_size(px(12.0))
                .line_height(px(18.0))
                .text_color(theme::t().text);
            for line in &out_lines[..out_head] {
                out = out.child(div().min_h(px(18.0)).whitespace_nowrap().child(line.to_string()));
            }
            if out_hidden > 0 {
                out = out.child(fold_toggle(uid, out_hidden, expanded, on_toggle.clone()));
            }
            for line in &out_lines[out_total - out_tail..] {
                out = out.child(div().min_h(px(18.0)).whitespace_nowrap().child(line.to_string()));
            }
            card = card.child(out);
        }
    }
    card
}

/// 终端 prompt 的 cwd 标签（web promptLabel：home 折叠 ~，否则末段）。
fn prompt_label(cwd: &str) -> String {
    let trimmed = cwd.trim_end_matches(['/', '\\']);
    if let Ok(home) = std::env::var("HOME")
        && trimmed == home.trim_end_matches(['/', '\\'])
    {
        return "~".into();
    }
    match trimmed.rsplit(['/', '\\']).next() {
        Some(seg) if !seg.is_empty() => seg.to_string(),
        _ => cwd.to_string(),
    }
}

/// 读取卡（web ReadBlock：banner（banner 底、路径 mono 标签 + 语言 + 复制）
/// + 48px 行号 gutter 正文，mono 13/22，8 行上限折叠）。
pub(crate) fn read_card(
    uid: u64,
    label: &str,
    lang: &str,
    text: &str,
    expanded: bool,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static + Clone,
) -> Div {
    let lines: Vec<&str> = text.strip_suffix('\n').unwrap_or(text).split('\n').collect();
    let total = lines.len();
    let hidden = total.saturating_sub(CARD_MAX_LINES);
    let capped = hidden > 0 && !expanded;
    let (head, tail) = if capped {
        (CARD_MAX_LINES - CARD_MAX_LINES / 2, CARD_MAX_LINES / 2)
    } else {
        (total, 0)
    };
    let mut body = div()
        .id(("read-body", uid))
        .py(px(12.0))
        .overflow_x_scroll()
        .font_family(theme_mono())
        .text_size(px(13.0))
        .line_height(px(22.0));
    let row = |num: usize, text: &str| -> Div {
        div()
            .flex()
            .min_h(px(22.0))
            .whitespace_nowrap()
            .child(
                div()
                    .flex_none()
                    .w(px(48.0))
                    .pr(px(14.0))
                    .text_right()
                    .text_color(theme::t().text_3)
                    .child(num.to_string()),
            )
            .child(div().text_color(theme::t().text).child(text.to_string()))
    };
    for (i, line) in lines[..head].iter().enumerate() {
        body = body.child(row(i + 1, line));
    }
    if hidden > 0 {
        body = body.child(
            fold_toggle(uid, hidden, expanded, on_toggle.clone()).pl(px(48.0)),
        );
    }
    if tail > 0 {
        for (i, line) in lines[total - tail..].iter().enumerate() {
            body = body.child(row(total - tail + i + 1, line));
        }
    }
    let mut banner = div()
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .px(px(14.0))
        .py(px(9.0))
        .bg(theme::t().code_banner)
        .child(
            div()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .font_family(theme_mono())
                .text_size(px(12.0))
                .line_height(px(18.0))
                .text_color(theme::t().text)
                .child(label.to_string()),
        );
    let mut action = div().flex_none().flex().items_center().gap_3();
    if !lang.is_empty() {
        action = action.child(
            div()
                .font_family(theme_mono())
                .text_size(px(12.0))
                .line_height(px(18.0))
                .text_color(theme::t().text_3)
                .child(lang.to_string()),
        );
    }
    let raw = text.to_string();
    action = action.child(
        div()
            .id(("read-copy", uid))
            .cursor_pointer()
            .text_size(px(13.0))
            .line_height(px(18.0))
            .text_color(theme::t().text_2)
            .hover(|s| s.text_color(theme::t().text))
            .on_click(move |_, _, cx| {
                cx.write_to_clipboard(gpui::ClipboardItem::new_string(raw.clone()));
            })
            .child("复制"),
    );
    banner = banner.child(action);
    div()
        .ml_1()
        .mt_1()
        .mb_1()
        .overflow_hidden()
        .rounded(px(12.0))
        .bg(theme::t().code_bg)
        .child(banner)
        .child(body)
}

/// 差异卡（web DiffBlock，fs write 单 hunk：oldText = null → 全 + 行，
/// 路径头 600 weight，复制钮悬浮右上，footer `└ +A -R · N 个文件`，
/// mono 13/22，8 行上限折叠）。
/// 双色 diff 卡（上游 DiffResultView：FileDiff oldText/newText）——
/// 路径头 + `-` 删行（红）/ `+` 增行（绿）全量序列，8 行上限切头尾。
/// None oldText = 新文件（纯 + 行）；None newText = 删除（纯 - 行）。
pub(crate) fn unified_diff_card(
    uid: u64,
    path: &str,
    old_text: &str,
    new_text: &str,
    expanded: bool,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static + Clone,
) -> Div {
    let old_lines: Vec<&str> = if old_text.is_empty() {
        Vec::new()
    } else {
        old_text.strip_suffix('\n').unwrap_or(old_text).split('\n').collect()
    };
    let new_lines: Vec<&str> = if new_text.is_empty() {
        Vec::new()
    } else {
        new_text.strip_suffix('\n').unwrap_or(new_text).split('\n').collect()
    };
    // 行序列 = [路径头, -旧…, +新…]
    let total = 1 + old_lines.len() + new_lines.len();
    let hidden = total.saturating_sub(CARD_MAX_LINES);
    let capped = hidden > 0 && !expanded;
    let (head, tail) = if capped {
        (CARD_MAX_LINES - CARD_MAX_LINES / 2, CARD_MAX_LINES / 2)
    } else {
        (total, 0)
    };
    let mut body = div()
        .id(SharedString::from(format!("udiff-body-{uid}")))
        .p(px(12.0))
        .overflow_x_scroll()
        .font_family(theme_mono())
        .text_size(px(13.0))
        .line_height(px(22.0));
    let path_row = || {
        div()
            .min_h(px(22.0))
            .whitespace_nowrap()
            .pr(px(56.0))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(theme::t().text)
            .child(path.to_string())
    };
    let del_row = |text: &str| {
        div()
            .min_h(px(22.0))
            .whitespace_nowrap()
            .text_color(theme::t().error)
            .child(format!("- {text}"))
    };
    let add_row = |text: &str| {
        div()
            .min_h(px(22.0))
            .whitespace_nowrap()
            .text_color(theme::t().green)
            .child(format!("+ {text}"))
    };
    let row_for = |i: usize| -> Div {
        if i == 0 {
            path_row()
        } else if i <= old_lines.len() {
            del_row(old_lines[i - 1])
        } else {
            add_row(new_lines[i - 1 - old_lines.len()])
        }
    };
    for i in 0..head {
        body = body.child(row_for(i));
    }
    if hidden > 0 {
        body = body.child(fold_toggle(uid, hidden, expanded, on_toggle.clone()));
    }
    if tail > 0 {
        for i in (total - tail)..total {
            body = body.child(row_for(i));
        }
    }
    let card = div()
        .relative()
        .ml_1()
        .mt_1()
        .w_full()
        .overflow_hidden()
        .rounded(px(12.0))
        .border(px(0.5))
        .border_color(theme::t().border_l2)
        .bg(theme::t().code_bg)
        .child(body);
    card
}

pub(crate) fn diff_card(
    uid: u64,
    path: &str,
    new_text: &str,
    expanded: bool,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static + Clone,
) -> Div {
    let lines: Vec<&str> = new_text.strip_suffix('\n').unwrap_or(new_text).split('\n').collect();
    let added = lines.len();
    let total = added + 1; // + 路径头
    let hidden = total.saturating_sub(CARD_MAX_LINES);
    let capped = hidden > 0 && !expanded;
    let (head, tail) = if capped {
        (CARD_MAX_LINES - CARD_MAX_LINES / 2, CARD_MAX_LINES / 2)
    } else {
        (total, 0)
    };
    let copy_rows = {
        let mut s = String::new();
        s.push_str(path);
        s.push('\n');
        for l in &lines {
            s.push_str("+ ");
            s.push_str(l);
            s.push('\n');
        }
        s
    };
    let mut body = div()
        .id(("diff-body", uid))
        .p(px(12.0))
        .overflow_x_scroll()
        .font_family(theme_mono())
        .text_size(px(13.0))
        .line_height(px(22.0));
    let path_row = || {
        div()
            .min_h(px(22.0))
            .whitespace_nowrap()
            .pr(px(56.0))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(theme::t().text)
            .child(path.to_string())
    };
    let add_row = |text: &str| {
        div()
            .min_h(px(22.0))
            .whitespace_nowrap()
            .text_color(theme::t().green)
            .child(format!("+ {text}"))
    };
    // 行序列 = [路径头, +行…]；8 行上限切头尾（行按索引惰性构建，Div 不可克隆）
    let row_for = |i: usize| -> Div {
        if i == 0 {
            path_row()
        } else {
            add_row(lines[i - 1])
        }
    };
    for i in 0..head {
        body = body.child(row_for(i));
    }
    if hidden > 0 {
        body = body.child(fold_toggle(uid, hidden, expanded, on_toggle.clone()));
    }
    if tail > 0 {
        for i in (total - tail)..total {
            body = body.child(row_for(i));
        }
    }
    let mut card = div()
        .relative()
        .ml_1()
        .mt_1()
        .mb_1()
        .rounded(px(12.0))
        .bg(theme::t().code_bg)
        .child(body)
        .child(
            div()
                .px(px(14.0))
                .pb(px(12.0))
                .font_family(theme_mono())
                .text_size(px(13.0))
                .line_height(px(22.0))
                .text_color(theme::t().text_3)
                .child(format!("└ +{added} -0 · 1 个文件")),
        );
    card = card.child(
        div()
            .id(("diff-copy", uid))
            .absolute()
            .top(px(8.0))
            .right(px(12.0))
            .cursor_pointer()
            .text_size(px(13.0))
            .line_height(px(18.0))
            .text_color(theme::t().text_2)
            .hover(|s| s.text_color(theme::t().text))
            .on_click(move |_, _, cx| {
                cx.write_to_clipboard(gpui::ClipboardItem::new_string(copy_rows.clone()));
            })
            .child("复制"),
    );
    card
}

/// 网页获取卡（web WebFetchBlock：URL 链接（business 蓝、mono 13/19、
/// break-all）+ 状态行；dsh-web 无 HTTP 状态码元数据，只画截断注记）。
pub(crate) fn web_fetch_card(uid: u64, url: &str, truncated: bool) -> Div {
    let open_url = url.to_string();
    div()
        .ml_1()
        .mt_1()
        .mb_1()
        .p(px(12.0))
        .rounded(px(12.0))
        .bg(theme::t().code_bg)
        .v_flex()
        .gap(px(6.0))
        .child(
            div()
                .id(("web-url", uid))
                .cursor_pointer()
                .font_family(theme_mono())
                .text_size(px(13.0))
                .line_height(px(19.0))
                .text_color(theme::t().accent)
                .hover(|s| s.underline())
                .on_click(move |_, _, cx| {
                    // 空/无 scheme 且非真实路径的 URL 不交给系统打开
                    //（避免 Windows「找不到文件」错误框）
                    let u = open_url.trim();
                    let openable = !u.is_empty()
                        && (u.contains("://")
                            || u.starts_with("mailto:")
                            || std::path::Path::new(u).exists());
                    if !openable {
                        return;
                    }
                    cx.open_url(&open_url);
                })
                .child(url.to_string()),
        )
        .when(truncated, |card| {
            card.child(
                div()
                    .text_size(px(13.0))
                    .line_height(px(18.0))
                    .text_color(theme::t().text_3)
                    .child("内容已截断"),
            )
        })
}

/// grep 结果的结构化还原（web 经结果 presentationMeta 结构化传递；本实现
/// 从模型可见文本回解析——格式由 dsh-search 定义，确定性可解析）。
pub(crate) struct GrepSearch {
    pub truncated: bool,
    pub total: usize,
    pub groups: Vec<(String, Vec<(usize, String)>)>,
}
/// 解析 `Found N matches` / `Found K of N matches` 头 + `path` + `Line N:
/// text` 分组正文；`No matches found` → 空 groups。非 grep 文本返回 None。
pub(crate) fn parse_grep_result(text: &str) -> Option<GrepSearch> {
    let mut lines = text.lines();
    let header = lines.next()?;
    if header == "No matches found" {
        return Some(GrepSearch { truncated: false, total: 0, groups: Vec::new() });
    }
    let truncated = header.contains(" of ");
    let total: usize = if truncated {
        let after = header.split(" of ").nth(1)?;
        after.split(' ').next()?.parse().ok()?
    } else {
        let body = header.strip_prefix("Found ")?.strip_suffix(" matches")
            .or_else(|| header.strip_prefix("Found ")?.strip_suffix(" match"))?;
        body.parse().ok()?
    };
    let mut groups: Vec<(String, Vec<(usize, String)>)> = Vec::new();
    for section in lines.collect::<Vec<_>>().join("\n").split("\n\n") {
        let mut sec = section.lines();
        let path = sec.next()?.to_string();
        let mut matches: Vec<(usize, String)> = Vec::new();
        for row in sec {
            let rest = row.strip_prefix("Line ")?;
            let (num, text) = rest.split_once(": ")?;
            matches.push((num.parse().ok()?, text.to_string()));
        }
        groups.push((path, matches));
    }
    Some(GrepSearch { truncated, total, groups })
}

/// 文件组折叠回调（每次按组下标构造）。
/// glob 结果的结构化还原（web globSearchMeta paths 形态；截断信息来自
/// `… of N paths` 脚注）。
pub(crate) struct GlobPaths {
    pub truncated: bool,
    pub total: usize,
    pub paths: Vec<String>,
}

pub(crate) fn parse_glob_result(text: &str) -> Option<GlobPaths> {
    if text.trim() == "No files found" {
        return Some(GlobPaths { truncated: false, total: 0, paths: Vec::new() });
    }
    let mut paths = Vec::new();
    let mut truncated = false;
    let mut total = 0usize;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("(Showing ") {
            // "(Showing K of N paths. …)"
            truncated = true;
            total = rest.split(" of ").nth(1)?.split(' ').next()?.parse().ok()?;
            continue;
        }
        if !line.is_empty() {
            paths.push(line.to_string());
        }
    }
    if !truncated {
        total = paths.len();
    }
    Some(GlobPaths { truncated, total, paths })
}

/// 搜索卡数据（web SearchBlock 的两种 kind）。
pub(crate) enum SearchCardData<'a> {
    Matches { search: &'a GrepSearch },
    Paths { paths: &'a GlobPaths },
}

pub(crate) type GroupToggleFactory =
    Box<dyn Fn(usize) -> Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>>;

/// 搜索卡（web SearchBlock 两种 kind：matches=分组匹配（文件头可折叠、
/// 尾片组头补还），paths=扁平路径列表；banner 底摘要头 + 复制，mono 13/22，
/// 8 行上限头 4 尾 4）。
pub(crate) fn search_card(
    uid: u64,
    data: SearchCardData<'_>,
    expanded: bool,
    collapsed_groups: &[usize],
    on_fold: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static + Clone,
    on_group: GroupToggleFactory,
) -> Div {
    // 形态相关：摘要文案、复制文本、扁平行序
    enum SRow {
        File(usize),
        Match(usize, usize, String),
        Path(String),
    }
    let (summary, copy_text, rows, empty): (String, String, Vec<SRow>, bool) = match &data {
        SearchCardData::Matches { search } => {
            let groups = &search.groups;
            let shown: usize = groups.iter().map(|(_, m)| m.len()).sum();
            let summary = if search.truncated {
                format!("显示 {shown} / 共 {} 处匹配 · {} 个文件", search.total, groups.len())
            } else {
                format!("{shown} 处匹配 · {} 个文件", groups.len())
            };
            let mut copy = String::new();
            let mut rows = Vec::new();
            for (gi, (_, matches)) in groups.iter().enumerate() {
                let collapsed = collapsed_groups.contains(&gi);
                rows.push(SRow::File(gi));
                if collapsed {
                    continue;
                }
                for (n, line) in matches {
                    rows.push(SRow::Match(gi, *n, line.clone()));
                }
            }
            for (i, (path, matches)) in groups.iter().enumerate() {
                if i > 0 {
                    copy.push_str("\n\n");
                }
                copy.push_str(path);
                for (n, line) in matches {
                    copy.push_str(&format!("\n{n}: {line}"));
                }
            }
            let empty = rows.is_empty();
            (summary, copy, rows, empty)
        }
        SearchCardData::Paths { paths } => {
            let shown = paths.paths.len();
            let summary = if paths.truncated {
                format!("显示 {shown} / 共 {} 个路径", paths.total)
            } else {
                format!("{shown} 个路径")
            };
            let copy = paths.paths.join("\n");
            let rows = paths.paths.iter().map(|p| SRow::Path(p.clone())).collect();
            let empty = paths.paths.is_empty();
            (summary, copy, rows, empty)
        }
    };
    let shown = match &data {
        SearchCardData::Matches { search } => search.groups.iter().map(|(_, m)| m.len()).sum(),
        SearchCardData::Paths { paths } => paths.paths.len(),
    };
    let mut header = div()
        .flex()
        .items_center()
        .gap_3()
        .px(px(14.0))
        .py(px(9.0))
        .bg(theme::t().code_banner)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_size(px(13.0))
                .line_height(px(18.0))
                .text_color(theme::t().text_2)
                .child(summary),
        );
    if shown > 0 {
        header = header.child(
            div()
                .id(("search-copy", uid))
                .flex_none()
                .cursor_pointer()
                .text_size(px(13.0))
                .line_height(px(18.0))
                .text_color(theme::t().text_2)
                .hover(|s| s.text_color(theme::t().text))
                .on_click(move |_, _, cx| {
                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(copy_text.clone()));
                })
                .child("复制"),
        );
    }
    let total_rows = rows.len();
    let hidden = total_rows.saturating_sub(CARD_MAX_LINES);
    let capped = hidden > 0 && !expanded;
    let (head, tail_range) = if capped {
        let h = CARD_MAX_LINES - CARD_MAX_LINES / 2;
        (h, total_rows - (CARD_MAX_LINES - h)..total_rows)
    } else {
        (total_rows, 0..0)
    };
    let groups_ref: Option<&Vec<(String, Vec<(usize, String)>)>> = match &data {
        SearchCardData::Matches { search } => Some(&search.groups),
        SearchCardData::Paths { .. } => None,
    };
    let render_row = |row: &SRow, on_group: &GroupToggleFactory| -> AnyElement {
        match row {
            SRow::File(gi) => {
                let Some(groups) = groups_ref else { return div().into_any_element() };
                let Some((path, matches)) = groups.get(*gi) else { return div().into_any_element() };
                let count = matches.len();
                div()
                    .id(SharedString::from(format!("search-g-{uid}-{gi}")))
                    .flex()
                    .items_baseline()
                    .gap_2()
                    .px(px(14.0))
                    .min_h(px(22.0))
                    .cursor_pointer()
                    .hover(|s| s.bg(theme::t().hover))
                    .on_click(on_group(*gi))
                    .child(
                        div()
                            .min_w_0()
                            .whitespace_nowrap()
                            .font_family(theme_mono())
                            .text_size(px(13.0))
                            .line_height(px(22.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::t().text)
                            .child(path.clone()),
                    )
                    .child(
                        div()
                            .flex_none()
                            .font_family(theme_mono())
                            .text_size(px(13.0))
                            .line_height(px(22.0))
                            .text_color(theme::t().text_3)
                            .child(count.to_string()),
                    )
                    .into_any_element()
            }
            SRow::Match(_, n, line) => div()
                .flex()
                .items_baseline()
                .min_h(px(22.0))
                .whitespace_nowrap()
                .pl(px(14.0))
                .font_family(theme_mono())
                .text_size(px(13.0))
                .line_height(px(22.0))
                .child(
                    div()
                        .flex_none()
                        .text_color(theme::t().text_3)
                        .child(format!("{n}: ")),
                )
                .child(div().min_w_0().text_color(theme::t().text).child(line.clone()))
                .into_any_element(),
            SRow::Path(path) => div()
                .min_h(px(22.0))
                .whitespace_nowrap()
                .pl(px(14.0))
                .text_color(theme::t().text)
                .child(path.clone())
                .into_any_element(),
        }
    };
    let mut body = div()
        .id(("search-body", uid))
        .pt(px(8.0))
        .pr(px(14.0))
        .pb(px(12.0))
        .overflow_x_scroll()
        .font_family(theme_mono())
        .text_size(px(13.0))
        .line_height(px(22.0));
    let head_rows: Vec<&SRow> = rows[..head.min(rows.len())].iter().collect();
    for row in &head_rows {
        body = body.child(render_row(row, &on_group));
    }
    // 尾片首行是匹配行且其组头不在头片时：补还文件头行并消耗一个尾位
    // （web SearchBlock 的 tailHeader 语义），可见行数与 hidden 保持不变
    let mut tail_rows: Vec<&SRow> = rows[tail_range].iter().collect();
    let tail_header: Option<&SRow> = match tail_rows.first() {
        Some(SRow::Match(gi, ..)) if !head_rows.iter().any(|r| matches!(r, SRow::File(g2) if g2 == gi)) => {
            rows.iter().find(|r| matches!(r, SRow::File(g2) if g2 == gi))
        }
        _ => None,
    };
    if tail_header.is_some() {
        tail_rows.remove(0);
    }
    if hidden > 0 {
        body = body.child(fold_toggle(uid, hidden, expanded, on_fold).px(px(14.0)));
    }
    if let Some(header_row) = tail_header {
        body = body.child(render_row(header_row, &on_group));
    }
    for row in &tail_rows {
        body = body.child(render_row(row, &on_group));
    }
    div()
        .ml_1()
        .mt_1()
        .mb_1()
        .overflow_hidden()
        .rounded(px(12.0))
        .bg(theme::t().code_bg)
        .child(header)
        .when(empty, |card| {
            card.child(
                div()
                    .px(px(14.0))
                    .py(px(12.0))
                    .font_family(theme_mono())
                    .text_size(px(13.0))
                    .line_height(px(22.0))
                    .text_color(theme::t().text_3)
                    .child("未找到结果"),
            )
        })
        .when(!empty, |card| card.child(body))
}

/// 工具行展开的输入/输出卡（web ToolRow .ioCard：r12、每节上限 150px 内滚动）。
pub(crate) fn io_card(
    uid: u64,
    input: &str,
    output: Option<&str>,
    error: bool,
    expanded: bool,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static + Clone,
) -> Div {
    let mut card = div()
        .ml_1()
        .mt_1()
        .mb_1()
        .v_flex()
        .rounded(px(12.0))
        // web ToolRow .ioCard（alpha.4）：0.5px 发丝
        .border(px(0.5))
        .border_color(theme::t().border_l1)
        .bg(theme::t().code_bg);
    card = card.child(io_section(uid * 2, "输入", input, false, expanded, on_toggle.clone()));
    if let Some(out) = output {
        // web .ioDivider（alpha.4）：0.5px 发丝
card = card.child(div().h(px(0.5)).w_full().bg(theme::t().border_l2));
        card = card.child(io_section(uid * 2 + 1, "输出", out, error, expanded, on_toggle));
    }
    card
}
pub(crate) fn io_section(
    uid: u64,
    label: &str,
    text: &str,
    error: bool,
    expanded: bool,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static + Clone,
) -> Div {
    // web ToolRow .ioSection：8 行上限折叠（曾用 max_h + 内滚 + occlude，
    // 滚轮大面积死区）
    let lines: Vec<&str> = text.lines().collect();
    let total = lines.len();
    let hidden = total.saturating_sub(CARD_MAX_LINES);
    let capped = hidden > 0 && !expanded;
    let (head, tail) = if capped {
        (CARD_MAX_LINES - CARD_MAX_LINES / 2, CARD_MAX_LINES / 2)
    } else {
        (total, 0)
    };
    div()
        .flex()
        .items_start()
        .gap(px(14.0))
        .px_4()
        .py_3()
        .child(
            div()
                .text_size(px(theme::FONT_CAPTION))
                .line_height(px(theme::FONT_CAPTION_LEADING))
                .text_color(theme::t().caption)
                .font_family(theme_mono())
                .child(label.to_string()),
        )
        .child(
            div()
                .id(("io-scroll", uid))
                .flex_1()
                .min_w_0()
                .overflow_x_scroll()
                .font_family(theme_mono())
                .text_size(px(12.0))
                .line_height(px(18.0))
                .text_color(if error { theme::t().error } else { theme::t().text_2 })
                .children(
                    lines[..head]
                        .iter()
                        .map(|l| div().min_h(px(18.0)).whitespace_nowrap().child(l.to_string()))
                        .collect::<Vec<_>>(),
                )
                .when(hidden > 0, |d| d.child(fold_toggle(uid, hidden, expanded, on_toggle.clone())))
                .children(
                    lines[total - tail..]
                        .iter()
                        .map(|l| div().min_h(px(18.0)).whitespace_nowrap().child(l.to_string()))
                        .collect::<Vec<_>>(),
                ),
        )
}
/// 详情面板的一个 section（label + 内容）。
pub(crate) fn detail_section(label: &str, content: Div) -> Div {
    div()
        .mb_4()
        .child(
            div()
                .mb_1p5()
                .text_size(px(theme::FONT_CAPTION))
                .line_height(px(theme::FONT_CAPTION_LEADING))
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme::t().text_2)
                .child(label.to_string()),
        )
        .child(content)
}
/// 详情面板代码卡（web .code：r12、pad 16、mono 13/22）。
pub(crate) fn code_card(text: &str, error: bool) -> Div {
    div()
        .p_4()
        .rounded(px(12.0))
        .bg(theme::t().code_bg)
        .font_family(theme_mono())
        .text_size(px(13.0))
        .line_height(px(22.0))
        .text_color(if error { theme::t().error } else { theme::t().text })
        
        
        .child(text.to_string())
}
/// 工具显示名 + 图标。
pub(crate) fn tool_display(name: &str) -> (String, IconName) {
    match name {
        "shell" | "bash" => ("Bash".into(), IconName::SquareTerminal),
        "fs" | "read" | "write" | "edit" => ("Fs".into(), IconName::File),
        "read_image" => ("Read image".into(), IconName::File),
        "present" => ("Present".into(), IconName::File),
        "web_fetch" => ("Web".into(), IconName::Globe),
        other => (other.to_string(), IconName::Bot),
    }
}

/// 工具行折叠行模型（web toolRowModel 语义）：
/// 标题按工具/op 定名（tool.title.*），摘要取 args 的人类字段
/// （SUMMARY_KEYS：command / path / url），fs read|write 的 path 作为
/// 可打开文件链接返回（deriveFilePath）。
pub(crate) fn tool_row_texts(name: &str, args: &str) -> (String, String, Option<String>) {
    let parsed: Option<serde_json::Value> = serde_json::from_str(args).ok();
    let pick = |keys: &[&str]| -> Option<String> {
        let v = parsed.as_ref()?;
        keys.iter()
            .find_map(|k| v.get(k).and_then(|x| x.as_str()))
            .filter(|s| !s.is_empty())
            .map(|s| s.lines().next().unwrap_or("").to_string())
    };
    let path_pick = pick(&["file_path", "path"]);
    match name {
        "shell" | "bash" => (
            "Bash".into(),
            pick(&["command"]).unwrap_or_else(|| first_line(args)),
            None,
        ),
        "read" => ("读取".into(), path_pick.clone().unwrap_or_else(|| first_line(args)), path_pick),
        "write" | "edit" => {
            let title = if name == "write" { "写入" } else { "编辑" };
            (title.into(), path_pick.clone().unwrap_or_else(|| first_line(args)), path_pick)
        }
        "read_image" => (
            "读取图片".into(),
            path_pick.clone().unwrap_or_else(|| first_line(args)),
            path_pick,
        ),
        "present" => {
            let paths = parsed
                .as_ref()
                .and_then(|v| v.get("files"))
                .and_then(|f| f.as_array())
                .map(|a| {
                    a.iter()
                        .filter_map(|f| f.get("path").and_then(|p| p.as_str()))
                        .collect::<Vec<_>>()
                        .join(", ")
                })
                .unwrap_or_default();
            (
                "交付文件".into(),
                if paths.is_empty() { first_line(args) } else { paths },
                None,
            )
        }
        "web_fetch" => (
            "网页获取".into(),
            pick(&["url"]).unwrap_or_else(|| first_line(args)),
            None,
        ),
        "grep" => (
            "搜索".into(),
            pick(&["pattern"]).unwrap_or_else(|| first_line(args)),
            None,
        ),
        "glob" => (
            "搜索".into(),
            pick(&["pattern"]).unwrap_or_else(|| first_line(args)),
            None,
        ),
        "subagent" => (
            "子任务".into(),
            pick(&["description"]).unwrap_or_else(|| first_line(args)),
            None,
        ),
        "fs" => {
            let op = parsed
                .as_ref()
                .and_then(|v| v.get("op"))
                .and_then(|x| x.as_str())
                .unwrap_or("");
            let path = pick(&["path"]);
            let title = if op == "write" { "写入" } else { "读取" };
            let summary = path.clone().unwrap_or_else(|| first_line(args));
            let link = match op {
                "read" | "write" => path,
                _ => None,
            };
            (title.into(), summary, link)
        }
        other => (
            "工具调用".into(),
            format!("{other} · {}", first_line(args)),
            None,
        ),
    }
}

/// 摘要路径显示（web relativizeToCwd + abbreviateHomePath）：
/// 先剥工作区根，剩余主目录绝对路径缩写为 ~。
pub(crate) fn display_path(text: &str, cwd: &str) -> String {
    let root = cwd.trim_end_matches(['/', '\\']);
    let text = if !root.is_empty()
        && (text.starts_with(&format!("{root}/")) || text.starts_with(&format!("{root}\\")))
    {
        text[root.len() + 1..].to_string()
    } else {
        text.to_string()
    };
    if let Ok(home) = std::env::var("HOME") {
        let home = home.trim_end_matches('/');
        if !home.is_empty() && text.starts_with(&format!("{home}/")) {
            return format!("~{}", &text[home.len()..]);
        }
    }
    text
}

/// 用宿主默认应用打开文件（web onOpenFile 语义）。
pub(crate) fn open_with_host_app(path: &str) {
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(path).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = std::process::Command::new("xdg-open").arg(path).spawn();
    #[cfg(windows)]
    let _ = std::process::Command::new("cmd")
        .args(["/C", "start", "", path])
        .spawn();
}

/// 多行文本取首行（截断 120 字符）。
pub(crate) fn first_line(text: &str) -> String {
    let line = text.lines().next().unwrap_or("");
    line.chars().take(120).collect()
}

/// 当前目录名（hero 已换「选择工作区」chip，保留备用）。
#[allow(dead_code)]
pub(crate) fn workspace_name() -> String {
    std::env::current_dir()
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_string()))
        .unwrap_or_else(|| "workspace".into())
}

pub(crate) fn theme_mono() -> SharedString {
    "Consolas".into()
}
