//! kit — gpui-component 官方组件的 web 标尺适配层。
//!
//! 用户定向（2026-12-24）：成熟控件尽量用现成组件。官方组件承载行为
//! （hover/active/禁用/焦点环/a11y 角色/tooltip 管理/键盘激活），web 的几何与
//! 色值集中在这里钉住：色值走 `ButtonCustomVariant`（官方 ghost 变体 hover 会
//! 把前景换成 accent_foreground，与 web 的图标钮不符），几何走实例样式
//! （官方 Button 把实例样式放在最后一层，可覆盖尺寸/圆角/描边/底色）。
//! 业务侧的 `icon_btn` / `action_button` 等薄封装都落在这里，调用点不直接
//! 拼官方变体。

use gpui::{
    div, prelude::FluentBuilder as _, px, App, Div, Hsla, ParentElement as _, SharedString,
    StyleRefinement, Styled as _,
};
use gpui_component::button::ButtonCustomVariant;
use gpui_component::menu::PopupMenu;

use crate::theme;

/// 无底钮：前景恒定，hover/active 只铺 web 的 hover 底。
pub(crate) fn quiet(cx: &App, fg: impl Into<Hsla>) -> ButtonCustomVariant {
    let hover = theme::t().hover;
    ButtonCustomVariant::new(cx)
        .foreground(fg.into())
        .hover(hover)
        .active(hover)
}

/// 无底钮，hover / active 铺指定的底（行内 16px 小钮用的是 `active` 档）。
pub(crate) fn quiet_bg(
    cx: &App,
    fg: impl Into<Hsla>,
    hover: impl Into<Hsla>,
) -> ButtonCustomVariant {
    let hover = hover.into();
    ButtonCustomVariant::new(cx)
        .foreground(fg.into())
        .hover(hover)
        .active(hover)
}

/// 无底钮且 hover 升一级前景（web linkButton：三级字 hover 变二级字）。
pub(crate) fn quiet_hover_fg(
    cx: &App,
    fg: impl Into<Hsla>,
    hover_fg: impl Into<Hsla>,
) -> ButtonCustomVariant {
    let hover = theme::t().hover;
    ButtonCustomVariant::new(cx)
        .foreground(fg.into())
        .hover_foreground(hover_fg.into())
        .hover(hover)
        .active(hover)
}

/// 描边钮（web Button .outline：0.5px l3 描边、透明底）。custom 变体的 color
/// 同时是描边色——留透明会在 hover 时把描边冲掉；随之而来的 20% 淡染由调用处
/// 实例样式的透明底盖掉（`.bg(transparent_black())`）。
pub(crate) fn outlined(
    cx: &App,
    fg: impl Into<Hsla>,
    border: impl Into<Hsla>,
) -> ButtonCustomVariant {
    let hover = theme::t().hover;
    ButtonCustomVariant::new(cx)
        .color(border.into())
        .foreground(fg.into())
        .hover(hover)
        .active(hover)
}

/// 字段型下拉触发器（web `<select class="input">` / 设置页协议字段）：custom 变体的
/// 描边恒取 `color`，这里把 `color` 设成描边色，hover / 按下都不换底也不动描边。
pub(crate) fn select_field(
    cx: &App,
    fg: impl Into<Hsla>,
    border: impl Into<Hsla>,
) -> ButtonCustomVariant {
    ButtonCustomVariant::new(cx)
        .color(border.into())
        .foreground(fg.into())
}

/// 实心钮：静息底色由调用处的实例样式给（`.bg(fill)`——官方 custom 变体的
/// 静息底恒为 color 的 20% 淡染，做不出实心），变体只管文字与 hover/active 底。
pub(crate) fn filled(
    cx: &App,
    fg: impl Into<Hsla>,
    hover: impl Into<Hsla>,
) -> ButtonCustomVariant {
    let hover = hover.into();
    ButtonCustomVariant::new(cx)
        .foreground(fg.into())
        .hover(hover)
        .active(hover)
}

/// 按钮文字：官方 Button 内层默认 `text_sm` + `line-height 1.25`，web 排印
/// （字号/行高逐像素）由子元素钉死。
pub(crate) fn label(text: impl Into<SharedString>, size: f32, leading: f32) -> Div {
    div()
        .text_size(px(size))
        .line_height(px(leading))
        .child(text.into())
}

// --- 菜单 -------------------------------------------------------------------
//
// 官方 `PopupMenu` 把行几何（26px 行高 / 8px 内距 / 14px 字）、卡 chrome
// （`popover_style`）和高亮配色（主题 accent——本仓 accent 是行内代码底色，亮色下
// 近白）都写死了。vendor 补丁给 `PopupMenu` 开了五个只读外观位（item_style /
// label_style / separator_style / container_style / highlight），这里经它们把 web
// 标尺钉回去；行为（键盘导航、a11y menu 角色、点外与 Esc 收起、子菜单）全归官方。

/// 菜单行标尺。web 各菜单的行不同，逐菜单取值：
/// - `Standard`：ui-primitives Menu `.item`——min 34、pad 6/8、gap 6、r12、13/20
///   （侧栏会话/工作区行菜单、权限菜单）；
/// - `Dense`：同上 `dense` 档——pad-block 4，行高 30（侧栏「视图选项」菜单）；
/// - `Hero`：hero 工作区菜单行——h32、pad 0/10、gap 8、r6、14/22；
/// - `Model`：ModelSelect `.option`——min 34、pad 5/7、gap 6、r12、13/18；
/// - `Field`：设置页字段下拉。web 这里是原生 `<select>`，没有卡规格——沿用
///   本仓既有的行（pad 6/10、gap 8、r8、14/22）与卡（r12、l3 发丝边、无阴影）。
#[derive(Clone, Copy)]
pub(crate) enum MenuRow {
    Standard,
    Dense,
    Hero,
    Model,
    Field,
}

impl MenuRow {
    /// 行高亮底 = web 的 hover 底，字色不变。
    pub(crate) fn menu(self, menu: PopupMenu) -> PopupMenu {
        let tk = theme::t();
        let (height, pad_x, pad_y, radius, font, leading, gap) = match self {
            MenuRow::Standard => (34.0, 8.0, 6.0, 12.0, 13.0, 20.0, 6.0),
            MenuRow::Dense => (30.0, 8.0, 4.0, 12.0, 13.0, 20.0, 6.0),
            MenuRow::Hero => (32.0, 10.0, 0.0, 6.0, 14.0, 22.0, 8.0),
            MenuRow::Model => (34.0, 7.0, 5.0, 12.0, 13.0, 18.0, 6.0),
            MenuRow::Field => (34.0, 10.0, 6.0, 8.0, 14.0, 22.0, 8.0),
        };
        let item = refined(|s| {
            s.min_h(px(height))
                .px(px(pad_x))
                .py(px(pad_y))
                .gap(px(gap))
                .rounded(px(radius))
                .text_size(px(font))
                .line_height(px(leading))
                .text_color(tk.text)
        });

        // 节标题：ui-primitives Menu `.label`（dense 档 pad-block 3）/ ModelSelect `.heading`
        let label = match self {
            MenuRow::Standard => Some(refined(|s| {
                s.px(px(8.0))
                    .py(px(6.0))
                    .text_size(px(11.0))
                    .line_height(px(15.0))
                    .text_color(tk.text_3)
            })),
            MenuRow::Dense => Some(refined(|s| {
                s.px(px(8.0))
                    .py(px(3.0))
                    .text_size(px(11.0))
                    .line_height(px(15.0))
                    .text_color(tk.text_3)
            })),
            MenuRow::Model => Some(refined(|s| {
                s.px(px(7.0))
                    .pt(px(4.0))
                    .pb(px(2.0))
                    .text_size(px(11.0))
                    .line_height(px(16.0))
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(tk.text_3)
            })),
            MenuRow::Hero | MenuRow::Field => None,
        };

        // 分隔线：ui-primitives Menu `.separator`（0.5px、margin 3px 8px、l2）；
        // hero 工作区菜单是通栏 l1 发丝线
        let separator = match self {
            MenuRow::Standard | MenuRow::Dense => Some(refined(|s| {
                s.h(px(0.5))
                    .my(px(3.0))
                    .mx(px(8.0))
                    .border_0()
                    .bg(tk.border_l2)
            })),
            MenuRow::Hero => Some(refined(|s| {
                s.h(px(0.5))
                    .my(px(4.0))
                    .mx(px(0.0))
                    .border_0()
                    .bg(tk.border_l1)
            })),
            MenuRow::Model | MenuRow::Field => None,
        };

        // 卡：web MenuDropdown / Menu `.list`——p4、r20、menu 底、elevation-prominent、无描边
        let container = match self {
            MenuRow::Field => refined(|s| {
                s.bg(tk.menu)
                    .rounded(px(12.0))
                    .border(px(0.5))
                    .border_color(tk.border_l3)
                    .shadow(Vec::new())
            }),
            _ => refined(|s| {
                s.bg(tk.menu)
                    .rounded(px(20.0))
                    .shadow(theme::elevation_prominent())
            }),
        };

        menu.item_style(item)
            .when_some(label, |menu, style| menu.label_style(style))
            .when_some(separator, |menu, style| menu.separator_style(style))
            .container_style(container)
            .highlight(tk.hover, tk.text)
    }
}

/// 菜单卡规格（web 逐菜单给的最小/最大宽度与最大高度），经官方 builder 落下。
/// 给了最大高度就按可滚动菜单建（官方只在行数超过 20 时才自动进滚动模式，
/// 且只在滚动模式下才套最大高度）。
pub(crate) fn menu_sized(
    menu: PopupMenu,
    min_w: f32,
    max_w: f32,
    max_h: Option<f32>,
) -> PopupMenu {
    menu.min_w(px(min_w))
        .max_w(px(max_w))
        .when_some(max_h, |menu, max_h| {
            menu.scrollable(true).max_h(px(max_h))
        })
}

/// 从空样式起手的一条 `Styled` 链（`Styled` 方法按值收发，链式即所得）。
fn refined(build: impl FnOnce(StyleRefinement) -> StyleRefinement) -> StyleRefinement {
    build(StyleRefinement::default())
}
