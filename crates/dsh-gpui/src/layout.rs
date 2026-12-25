//! 外部框架层：三栏列宽契约 + 拖拽把手。
//!
//! 列宽数值对齐参考 `packages/client/ui-layout/src/client/columns.ts`；
//! 把手是官方独立 `resize_handle`（命中带、光标、按压 / 拖拽生命周期归
//! 官方），拖什么仍由本仓的列宽契约决定：起拖在把手，跟手在根容器的
//! `on_drag_move`（指针越出把手也不丢事件）。

use gpui::*;

// 数值全部来自 lib 的 columns 契约（与上游 columns.ts 逐项对齐）：
// 曾把 CENTER_MIN 写成 640（上游 400）且 DETAILS_MAX 520（上游按
// viewport×0.7 算上限），窄窗口下右栏被过早让掉、中间列被压穿。
pub(crate) use dsh_gpui::columns::{
    RIGHTBAR_MIN_PX as DETAILS_MIN, SIDEBAR_AUTO_COLLAPSE_PX as SIDEBAR_AUTO_COLLAPSE,
    SIDEBAR_COLLAPSED_PX as SIDEBAR_COLLAPSED, SIDEBAR_DEFAULT_PX as SIDEBAR_DEFAULT, SIDEBAR_MAX_PX as SIDEBAR_MAX,
    SIDEBAR_MIN_PX as SIDEBAR_MIN,
};
/// 右栏首开偏好（上游 `RIGHTBAR_DEFAULT_RATIO = 0.45 × frame`，在首次打开时
/// 由调用方按视口换算；这里保留 360 作为宽屏下的落点）。
pub(crate) const DETAILS_DEFAULT: f32 = 360.0;
/// 右栏拖拽上限在宽屏下的实际夹点由 `viewport × 0.7` 决定（上游
/// RIGHTBAR_MAX_RATIO），因此不再有固定 DETAILS_MAX 常量。

// 内容列与输入卡宽度实现迁 dsh-gpui lib（纯函数，可测；bin 测试会
// 使 rustc 爆栈）：此处保持 layout:: 调用路径不变。
pub(crate) use dsh_gpui::{chat_content_width, composer_card_width};

/// 用户气泡宽度上限（web MessageItem：min(W×0.702, 82%)，0.702 < 0.82 恒成立）。
pub(crate) fn user_bubble_max(column_w: f32) -> f32 {
    chat_content_width(column_w) * 0.702
}

/// columns.ts 的列宽求解（实现迁到 lib 的 `dsh_gpui::columns` 以便单测，
/// 这里保持 `layout::compute_columns` 的元组返回形状）。
pub(crate) fn compute_columns(viewport: f32, sidebar_pref: f32, details_pref: f32) -> (f32, f32, f32) {
    let c = dsh_gpui::columns::compute_columns(
        viewport,
        sidebar_pref,
        details_pref,
        dsh_gpui::columns::SIDEBAR_COLLAPSED_PX,
    );
    (c.sidebar, c.center, c.rightbar)
}
#[derive(Clone, Copy)]
pub(crate) enum DragSide {
    Sidebar,
    Details,
}

/// 列宽拖拽载荷：把手的官方 `on_drag` 带出它，拖起后由整窗
/// `on_drag_move` 跟手，指针越出把手也不丢事件。
#[derive(Clone, Copy)]
pub(crate) struct ColumnDrag {
    pub(crate) side: DragSide,
}
// --- 小组件 / 帮手 -----------------------------------------------------------

/// 列宽把手：官方独立 `resize_handle`——骑缝命中带、`col-resize` 光标、
/// 按压 / 拖拽的状态推进与「按在把手上不让祖先夺焦点」都是官方的；拖什么
/// 由调用方决定，宽度仍由根容器上的 `on_drag_move::<ColumnDrag>` 按指针
/// 绝对位置跟手更新（`compute_columns` 契约不变）。
///
/// 外观：现行 web 的把手不画任何高亮（AppFrame `.handle`：8px 命中条、
/// `cursor: col-resize`，没有 pill——「details 列曾是唯一有的，右栏从未有
/// 过」），外观渲染器给空元素；官方命中带是 9px（±4），比 web 宽 1px。
///
/// 把手是绝对定位的（左缘 −4px、骑在所在容器的左边界上），必须作为
/// **分隔线右侧那一列**的子元素落下——官方面板组也挂在后一栏的左缘；若
/// 当成列与列之间的流内条目，会被后画的那一列盖住半边命中带。
pub(crate) fn drag_handle(side: DragSide) -> gpui_component::resizable::ResizeHandle<ColumnDrag, Empty> {
    let id: SharedString = match side {
        DragSide::Sidebar => "drag-sidebar".into(),
        DragSide::Details => "drag-details".into(),
    };
    gpui_component::resizable::resize_handle::<ColumnDrag, Empty>(id, Axis::Horizontal)
        .on_drag(ColumnDrag { side }, |_drag, _offset, _window, cx| cx.new(|_| Empty))
        .with_appearance(std::rc::Rc::new(|_, _, _| Some(Empty.into_any_element())))
}
