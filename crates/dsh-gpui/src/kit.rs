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
    div, prelude::FluentBuilder as _, px, App, ClickEvent, Div, FontWeight, Hsla,
    ParentElement as _, SharedString, StyleRefinement, Styled as _, Window,
};
use gpui_component::button::{Button, ButtonCustomVariant, ButtonVariants as _};
use gpui_component::dialog::{Cancel, Confirm, Dialog, DialogEntrance, DialogId};
use gpui_component::menu::PopupMenu;
use gpui_component::tag::Tag;
use gpui_component::{Icon, IconName, Sizable as _, Size, StyledExt as _, WindowExt as _};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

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

/// 静态标签片（web 里是只读 `<span>` 的徽标 / 标签 / 状态胶囊）：官方 `Tag`
/// 的 custom 变体钉底色与字色，不带描边。官方默认的 1px 描边在这里清掉；
/// 高 / 内距 / 圆角 / 间距由调用处的实例样式按 web 钉（官方按档位给的
/// 内距与字号会被实例样式盖住），排印走子元素 `label`。
pub(crate) fn chip(bg: impl Into<Hsla>, fg: impl Into<Hsla>) -> Tag {
    Tag::custom(bg.into(), fg.into(), gpui::transparent_black()).border_0()
}

/// 带发丝描边的标签片（web 的 outline 型 tag：0.5px 描边 + 透明底）。
pub(crate) fn chip_outlined(
    bg: impl Into<Hsla>,
    fg: impl Into<Hsla>,
    border: impl Into<Hsla>,
) -> Tag {
    Tag::custom(bg.into(), fg.into(), border.into())
        .border(px(dsh_gpui::ui_metrics::FIELD_RULE_PX))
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

// --- 模态 -------------------------------------------------------------------
//
// 官方 `Dialog`（`window.open_dialog`）承载模态层的行为：焦点圈定、Esc / 遮罩
// 点击关闭、关闭后焦点归位、多层堆叠偏移与 a11y dialog 角色。卡 chrome 官方
// 写死成「主题 background + 1px 边 + radius_lg + 448 宽 + 自带标题行与右上角
// 关闭钮」，实例样式能盖掉大半；标题行盖不住，所以关掉官方标题行、按 web
// Modal（ui-primitives `Modal.module.css`）自己画头行，无障碍名称经 vendor 补的
// `accessible_title` 给。

/// web Modal 卡：宽 `width`、R28、bg layer-2、elevation-prominent、无边、无内距
/// （内距由头行 / 正文 / 页脚各自带），在窗口里垂直居中（web `.root` 的
/// `align-items: center`；官方默认停在视口上 1/10 处）；进场为淡入
/// （web `modalEnter`）。
pub(crate) fn modal(dialog: Dialog, width: f32, title: impl Into<SharedString>) -> Dialog {
    dialog
        .accessible_title(title)
        .close_button(false)
        .centered()
        .w(px(width))
        .bg(theme::t().surface)
        .border_0()
        .rounded(px(28.0))
        .min_h_0()
        .p_0()
        .gap_0()
        .shadow(theme::elevation_prominent())
        .entrance(DialogEntrance::Fade)
}

/// 图片查看一类的「舞台」外壳：没有卡，面铺满官方允许的范围（视口 − 两侧
/// 16）并垂直居中，遮罩与关闭语义照旧。
pub(crate) fn modal_stage(dialog: Dialog, title: impl Into<SharedString>) -> Dialog {
    dialog
        .accessible_title(title)
        .close_button(false)
        .centered()
        .w(px(100_000.0))
        .h(px(100_000.0))
        .bg(gpui::transparent_black())
        .border_0()
        .rounded(px(0.0))
        .min_h_0()
        .p_0()
        .gap_0()
        .shadow(Vec::new())
}

/// web Modal `.header`：pad 22/24/12，标题 16/24/500；`warning` 时标题前带 18px
/// 警示图标（`.warningIcon`：warn-primary、上提 3px）。右侧 28px 关闭钮（`.close`：
/// R8、二级字、hover 铺 hover 底），激活即走对话框的 Cancel。
pub(crate) fn modal_header(title: impl Into<SharedString>, warning: bool, cx: &App) -> Div {
    let tk = theme::t();
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .pt(px(22.0))
        .px(px(24.0))
        .pb(px(12.0))
        .child(
            div()
                .flex()
                .items_start()
                .when(warning, |d| {
                    d.child(
                        Icon::new(IconName::TriangleAlert)
                            .size(px(18.0))
                            .mt(px(3.0))
                            .text_color(tk.warn_primary),
                    )
                })
                .child(
                    div()
                        .text_size(px(16.0))
                        .line_height(px(24.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(tk.text)
                        .child(title.into()),
                ),
        )
        .child(modal_close(cx))
}

/// web Modal `.close`：28px、R8、二级字、hover 铺 hover 底的关闭钮；点它即向
/// 对话框派发 Cancel（与页脚取消钮同一条路径）。
pub(crate) fn modal_close(cx: &App) -> Button {
    let tk = theme::t();
    Button::new("modal-close")
        .custom(quiet(cx, tk.text_2))
        .with_size(Size::Small)
        .icon(IconName::Close)
        .size(px(28.0))
        .p_0()
        .rounded(px(8.0))
        .cursor_pointer()
        .accessibility_label("关闭")
        .on_click(cancel)
}

/// web Modal `.description`：pad 0 24、14/22、主字色。
pub(crate) fn modal_description(text: impl Into<SharedString>) -> Div {
    div()
        .px(px(24.0))
        .text_size(px(14.0))
        .line_height(px(22.0))
        .text_color(theme::t().text)
        .child(text.into())
}

/// web Modal `.body`：pad 0 24 的纵向容器。紧跟头行时 `after_header` 取 true
/// （上距 8），否则上距 20。
pub(crate) fn modal_body(after_header: bool) -> Div {
    div()
        .mt(px(if after_header { 8.0 } else { 20.0 }))
        .px(px(24.0))
        .v_flex()
}

/// web Modal `.footer`：与上方内容隔 20，pad 0 24 24、尾对齐、gap 8。
pub(crate) fn modal_footer() -> Div {
    div()
        .mt(px(20.0))
        .px(px(24.0))
        .pb(px(24.0))
        .flex()
        .justify_end()
        .gap(px(8.0))
}

/// web Button `.md` 档：高 36、pad 0 14、R12、14/22。`primary` 是实心钮
/// （brand-primary 底 + 反色字，hover 降一档），否则是 outline（0.5px l3 发丝、
/// 透明底）。`on_click` 留给调用处——对话框页脚里传 `confirm` / `cancel`。
pub(crate) fn button_md(
    id: &'static str,
    text: &'static str,
    primary: bool,
    cx: &App,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Button {
    let tk = theme::t();
    Button::new(id)
        .custom(if primary {
            filled(cx, tk.bg_base.opacity(0.9), tk.text.opacity(0.9))
        } else {
            outlined(cx, tk.text, tk.border_l3)
        })
        .h(px(36.0))
        .px(px(14.0))
        .rounded(px(12.0))
        .cursor_pointer()
        .when(primary, |b| b.bg(tk.text))
        .when(!primary, |b| {
            b.bg(gpui::transparent_black())
                .border(px(0.5))
                .border_color(tk.border_l3)
        })
        .on_click(on_click)
        .child(label(text, 14.0, 22.0))
}

/// 对话框页脚钮的激活：向持有焦点的对话框派发它的 Confirm / Cancel 动作（与官方
/// 页脚钮同义——无论焦点在哪个控件上，点钮即提交）。
pub(crate) fn confirm(_: &ClickEvent, window: &mut Window, cx: &mut App) {
    window.dispatch_action(Box::new(Confirm { secondary: false }), cx);
}

pub(crate) fn cancel(_: &ClickEvent, window: &mut Window, cx: &mut App) {
    window.dispatch_action(Box::new(Cancel), cx);
}

/// AppView 上的模态台账。业务状态是唯一事实源（如 `renaming_session = Some(..)`
/// 即「该模态应当打开」），渲染期由 [`modal_sync`] 把官方对话框对齐到它。
#[derive(Clone, Default)]
pub(crate) struct ModalSlots(Rc<RefCell<HashMap<&'static str, ModalSlot>>>);

#[derive(Clone)]
enum ModalSlot {
    /// 已排定在本帧末打开（`open_dialog` 要改焦点，不能在渲染中途调用）。
    Opening(Rc<Cell<bool>>),
    Open(DialogId),
}

impl ModalSlots {
    /// 对话框经自身关闭路径（Esc / 遮罩 / 关闭钮 / on_ok / on_cancel）收起后，
    /// 关闭回调里调用：之后业务状态再置位时会重新打开。
    pub(crate) fn closed(&self, key: &'static str) {
        self.0.borrow_mut().remove(key);
    }
}

/// 渲染期调用：`want` 为真且该模态没有打开，就在本帧末打开（`build` 是官方的
/// 渲染闭包，对话框层重建时会再跑，须便宜且幂等）；`want` 为假而它还开着，就
/// 收起。中间态由对话框自己的关闭回调经 [`ModalSlots::closed`] 销账。
pub(crate) fn modal_sync(
    slots: &ModalSlots,
    key: &'static str,
    want: bool,
    window: &mut Window,
    cx: &mut App,
    build: impl Fn(Dialog, &mut Window, &mut App) -> Dialog + 'static,
) {
    let slot = slots.0.borrow().get(key).cloned();
    match (want, slot) {
        (true, None) => {
            let cancelled = Rc::new(Cell::new(false));
            slots
                .0
                .borrow_mut()
                .insert(key, ModalSlot::Opening(cancelled.clone()));
            let book = slots.0.clone();
            window.defer(cx, move |window, cx| {
                let id = window.open_dialog(cx, build);
                if cancelled.get() {
                    window.close_dialog_by_id(id, cx);
                } else {
                    book.borrow_mut().insert(key, ModalSlot::Open(id));
                }
            });
        }
        (false, Some(ModalSlot::Open(id))) => {
            slots.0.borrow_mut().remove(key);
            window.defer(cx, move |window, cx| window.close_dialog_by_id(id, cx));
        }
        (false, Some(ModalSlot::Opening(cancelled))) => {
            // 排定的打开还没跑：让它打开后立即收起
            cancelled.set(true);
            slots.0.borrow_mut().remove(key);
        }
        _ => {}
    }
}
