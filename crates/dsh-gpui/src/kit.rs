//! kit — gpui-component 官方组件的 web 标尺适配层。
//!
//! 用户定向（2026-12-24）：成熟控件尽量用现成组件。官方组件承载行为
//! （hover/active/禁用/焦点环/a11y 角色/tooltip 管理/键盘激活），web 的几何与
//! 色值集中在这里钉住：色值走 `ButtonCustomVariant`（官方 ghost 变体 hover 会
//! 把前景换成 accent_foreground，与 web 的图标钮不符），几何走实例样式
//! （官方 Button 把实例样式放在最后一层，可覆盖尺寸/圆角/描边/底色）。
//! 业务侧的 `icon_btn` / `action_button` 等薄封装都落在这里，调用点不直接
//! 拼官方变体。

use gpui::{div, App, Div, Hsla, ParentElement as _, SharedString, Styled as _, px};
use gpui_component::button::ButtonCustomVariant;

use crate::theme;

/// 无底钮：前景恒定，hover/active 只铺 web 的 hover 底。
pub(crate) fn quiet(cx: &App, fg: impl Into<Hsla>) -> ButtonCustomVariant {
    let hover = theme::t().hover;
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
