//! SidebarView — 左侧会话/工作区列表（独立 entity）。
//!
//! 拆分动机：菜单开合、搜索键入、分组折叠这类纯侧栏交互此前 notify 整个
//! AppView（聊天区可见项、composer、详情全随之重建）。侧栏交互态收进本
//! 视图后，这些操作只在侧栏内失效。
//!
//! 数据归属：sessions/workspaces/archived/current_id/current_workspace 与
//! 布局的 collapsed/width 以 AppView 为单一真相，经 `refresh` 推送快照。
//! 行菜单 / 视图菜单是官方 `PopupMenu`（「…」走 `Button.dropdown_menu`，右键走
//! `context_menu`）：开合、定位、点外收起、键盘导航全归官方，这里只组装菜单
//! 内容（`session_menu` / `workspace_menu` / `view_menu`）。动作闭包遵守
//! 「先侧栏本地 update、再宿主 update」的顺序，避免同名实体重入。

use crate::layout::{self, SIDEBAR_AUTO_COLLAPSE, SIDEBAR_COLLAPSED};
use crate::theme;
use crate::state_dot;
use crate::widgets::{icon_btn, rail_icon, rail_svg_icon, session_row};
use std::sync::Arc;
use crate::kit;
use crate::{AppView, SessionMeta, WorkspaceInfo};
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_component::button::{Button, ButtonCustomVariant, ButtonVariants as _};
use gpui_component::input::{Input, InputEvent, InputState};
use gpui_component::menu::{ContextMenuExt as _, DropdownMenu as _, PopupMenu, PopupMenuItem};
use gpui_component::{Icon, IconName, Sizable as _, Side, Size, StyledExt};
use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;
use std::time::Duration;

pub(crate) struct SidebarView {
    /// 宿主句柄（动作回写 + 数据快照来源）
    app: Entity<AppView>,
    // --- AppView 推送的数据快照（refresh 统一覆盖） ---
    sessions: Vec<SessionMeta>,
    workspaces: Vec<WorkspaceInfo>,
    archived: HashSet<String>,
    /// 当前列表高亮的会话 id（= 视图会话：peek 时指向被查看的会话）
    current_id: dsh_llm::SessionId,
    /// 运行中会话 id（agent 会话且 agent_busy；运行态状态点）
    running_ids: std::collections::HashSet<dsh_llm::SessionId>,
    current_workspace: Option<String>,
    /// 布局镜像（AppView::sidebar_collapsed / sidebar_width）
    layout_collapsed: bool,
    layout_width: f32,
    // --- 侧栏自有交互态 ---
    /// 折叠的工作区 id 集合（默认全部展开）
    collapsed_workspaces: HashSet<String>,
    /// 搜索药丸的窗口 bounds（点外收起判定用）
    sb_search_bounds: Rc<RefCell<Option<Bounds<Pixels>>>>,
    /// 搜索会话：展开 + 词条
    search_open: bool,
    search_query: String,
    search_input: Entity<InputState>,
    /// 内容检索结果（A4.4 批③：query 标签 + 命中行 + 是否超限；
    /// Some 且标签与当前词条一致才渲染——后台扫描回来时词条可能已变）
    content_results: Option<(String, Vec<dsh_gpui::session_query_host::ContentHit>, bool)>,
    /// 后台扫描进行中（上游 search.pending 骨架）
    searching: bool,
    /// 视图选项：单列表 / 按工作区；排序 手动 / 最近更新
    group_flat: bool,
    order_manual: bool,
    _search_subscription: Subscription,
}

impl SidebarView {
    pub(crate) fn new(
        app: Entity<AppView>,
        search_input: Entity<InputState>,
        cx: &mut Context<Self>,
    ) -> Self {
        // 搜索键入只打本视图：此前每个字符 notify 整个 AppView（聊天区可
        // 见项随每键重建）。词条非空时另起后台内容扫描（上游 host RPC
        // session.search：250ms debounce、cwd 桶、current-surface
        // user/assistant、limit 20）。
        let search_subscription = cx.subscribe(&search_input, |sb, st, event, cx| {
            if matches!(event, InputEvent::Change) {
                let q = st.read_with(cx, |s, _| s.value().to_string());
                sb.search_query = q.trim().to_string();
                sb.content_results = None;
                sb.searching = !sb.search_query.is_empty();
                if sb.searching {
                    let app = sb.app.clone();
                    let query = sb.search_query.clone();
                    cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
                        // 上游 SEARCH_DEBOUNCE_MS = 250
                        cx.background_executor().timer(Duration::from_millis(250)).await;
                        let Some(view) = this.upgrade() else { return };
                        // 词条已变：本轮作废（新一轮已另起）
                        let stale = view.update(cx, |v, _| v.search_query != query);
                        if stale {
                            return;
                        }
                        let (recorder, cwd) = app.read_with(cx, |v, _| {
                            // 启动恢复会话不经 switch 流程：current_cwd 可能为
                            // 空——回退当前会话 meta 的 cwd（桶即真相）
                            let cwd = if v.current_cwd.is_empty() {
                                let current = v.current_session_id();
                                v.sessions
                                    .iter()
                                    .find(|m| &m.id == &current)
                                    .and_then(|m| m.cwd.clone())
                            } else {
                                Some(v.current_cwd.clone())
                            };
                            (Arc::clone(&v.recorder), cwd.unwrap_or_default())
                        });
                        let query_for_scan = query.clone();
                        let scan = cx.background_spawn(async move {
                            dsh_gpui::session_query_host::sidebar_content_scan(
                                &recorder, &cwd, &query_for_scan,
                            )
                        });
                        let out = scan.await;
                        let query_result = query;
                        let _ = view.update(cx, |v, cx| {
                            let still_current = v.search_query == query_result;
                            if still_current {
                                v.content_results = Some((query_result, out.0, out.1));
                            }
                            v.searching = false;
                            cx.notify();
                        });
                    })
                    .detach();
                }
                cx.notify();
            }
        });
        let view = Self {
            app,
            sessions: Vec::new(),
            workspaces: Vec::new(),
            archived: Default::default(),
            current_id: dsh_llm::SessionId::new(String::new()),
            running_ids: Default::default(),
            current_workspace: None,
            layout_collapsed: false,
            layout_width: layout::SIDEBAR_DEFAULT,
            collapsed_workspaces: Default::default(),
            sb_search_bounds: Rc::new(RefCell::new(None)),
            search_open: false,
            search_query: String::new(),
            search_input,
            content_results: None,
            searching: false,
            group_flat: false,
            order_manual: false,
            _search_subscription: search_subscription,
        };
        // 运行态状态点（像素追逐）需要自驱 tick：侧栏在流式期间按设计不随
        // delta 失效（元素缓存），动画元素的 request_layout 不会重跑，点会
        // 冻在初始相位。仅在「有会话运行」时以 125ms（= 上游每格步进）自
        // notify 推进；空闲时空转（每拍只读一个 bool）。
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let mut cx = cx.clone();
            loop {
                cx.background_executor().timer(Duration::from_millis(125)).await;
                let Some(view) = this.upgrade() else { return };
                let running = view.update(&mut cx, |v, _| !v.running_ids.is_empty());
                if running {
                    view.update(&mut cx, |_, cx| cx.notify());
                }
            }
        })
        .detach();
        view
    }

    /// 宿主数据推送（AppView 在 sessions/workspaces/归档/选中/布局变更后
    /// 调用；快照整体覆盖，无增量一致性负担）。
    pub(crate) fn refresh(
        &mut self,
        sessions: Vec<SessionMeta>,
        workspaces: Vec<WorkspaceInfo>,
        archived: HashSet<String>,
        current_id: dsh_llm::SessionId,
        running_ids: Vec<dsh_llm::SessionId>,
        current_workspace: Option<String>,
        layout_collapsed: bool,
        layout_width: f32,
    ) {
        self.sessions = sessions;
        self.workspaces = workspaces;
        self.archived = archived;
        self.current_id = current_id;
        self.running_ids = running_ids.into_iter().collect();
        self.current_workspace = current_workspace;
        self.layout_collapsed = layout_collapsed;
        self.layout_width = layout_width;
    }
}

impl SidebarView {
}

/// 搜索结果行（上游 Rows.tsx SearchResultItem：48 高两行——标题
/// 14/20 单行省略 + meta 行（工作区 ≤40% 宽 tertiary + 摘录 flex
/// secondary，均 12/17 省略）；标题前 16px 状态点槽）。
fn search_result_row(
    index: usize,
    title: String,
    workspace: Option<String>,
    snippet: Option<String>,
    active: bool,
    running: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let id: SharedString = format!("search-{title}-{index}").into();
    let group: SharedString = format!("search-row-{index}").into();
    let mut meta = div().flex().min_w_0().gap(px(8.0));
    if let Some(ws) = workspace {
        meta = meta.child(
            div()
                .flex_none()
                .max_w(gpui::relative(0.4))
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_size(px(12.0))
                .line_height(px(17.0))
                .text_color(theme::t().text_3)
                .child(ws),
        );
    }
    if let Some(snippet) = snippet {
        meta = meta.child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_size(px(12.0))
                .line_height(px(17.0))
                .text_color(theme::t().text_2)
                .child(snippet),
        );
    }
    div()
        .id(id)
        .group(group)
        // 上游 .searchResultRow：min-height 48、列向、圆角 R12（标准 cell 档）
        .min_h(px(48.0))
        .flex()
        .flex_col()
        .justify_center()
        .px_2()
        .py(px(4.0))
        .gap(px(2.0))
        .rounded(px(12.0))
        .cursor_pointer()
        .bg(if active { theme::t().hover } else { gpui::hsla(0.0, 0.0, 0.0, 0.0) })
        .hover(|s| s.bg(theme::t().hover))
        .on_click(on_click)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                // 16px 状态点槽恒占位（上游 leading 槽；running 显点）
                .child(
                    div()
                        .w(px(16.0))
                        .h(px(16.0))
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(if running {
                            state_dot(theme::t().accent)
                        } else {
                            div().w(px(4.0)).h(px(4.0)).rounded_full()
                        }),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_size(px(14.0))
                        .line_height(px(20.0))
                        .text_color(theme::t().text)
                        .child(title),
                )
        )
        .child(meta)
}

impl Render for SidebarView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let vw: f32 = window.viewport_size().width.into();
        let collapsed = self.layout_collapsed || vw < SIDEBAR_AUTO_COLLAPSE;
        // 折叠宽度在渲染处收敛（与 compute_columns 的 pref<=0 → COLLAPSED
        // 同语义）：镜像 width 恒为展开值，窄窗自动折叠无推送路径，
        // 在此收口才能同时覆盖点击与 resize 两条路。
        let width = if collapsed { SIDEBAR_COLLAPSED } else { self.layout_width };
        // 双句柄：this = 宿主动作；sb = 侧栏本地态
        let this = self.app.clone();
        let sb = cx.entity();
        let current_id = self.current_id.clone();

        let mut col = div()
            .h_full()
            .w(px(width))
            .flex_none()
            .bg(theme::t().sidebar_bg)
            // web AppFrame 侧栏右边线（alpha.4）：0.5px，色阶 l1→l3
            .border_r(px(0.5))
            .border_color(theme::t().border_l3);
        use dsh_gpui::ui_metrics as m;
        if collapsed {
            let t_expand = this.clone();
            let t_new = this.clone();
            let t_auto = this.clone();
            let t_settings = this.clone();
            // 折叠态 toggle（web rail `.collapsed .toggle`）：36×36、R12，静息是鲸像标
            // （一级字），悬停换成面板图标提示「展开」。官方 Button 承载 hover / 焦点环 /
            // a11y / 键盘激活；两枚图叠放，靠 group hover 换透明度。
            let expand_group: SharedString = "sb-expand-group".into();
            col = col
                .v_flex()
                .items_center()
                .pt(px(18.0))
                .px(px(10.0))
                .pb_1p5()
                .gap_3()
                .child(
                    Button::new("sb-expand")
                        .custom(kit::quiet(cx, theme::t().text))
                        .size(px(m::SIDEBAR_RAIL_CONTROL_PX))
                        .flex_none()
                        .p_0()
                        .rounded(px(m::SIDEBAR_RAIL_RADIUS_PX))
                        .cursor_pointer()
                        .tooltip("展开侧边栏")
                        .group(expand_group.clone())
                        .child(
                            // 鲸像标（499 画布可视区 90%×60%，30px 方图可见约 27×18）
                            gpui::img(theme::brand_logo())
                                .size(px(30.0))
                                .group_hover(expand_group.clone(), |s| s.opacity(0.0)),
                        )
                        .child(
                            div()
                                .absolute()
                                .top_0()
                                .left_0()
                                .size_full()
                                .flex()
                                .items_center()
                                .justify_center()
                                .opacity(0.0)
                                .group_hover(expand_group, |s| s.opacity(1.0))
                                .child(
                                    Icon::new(IconName::PanelLeftOpen)
                                        .size(px(m::SIDEBAR_RAIL_ICON_PX)),
                                ),
                        )
                        .on_click(move |_, _, cx| {
                            t_expand.update(cx, |v, cx| { v.sidebar_collapsed = false; v.refresh_sidebar(cx); });
                        }),
                )
                .child(
                    rail_icon("sb-new", IconName::Plus, "新建会话", cx, move |_, _, cx| {
                        t_new.update(cx, |v, cx| { v.new_session(cx); });
                    }),
                )
                .child(rail_svg_icon("sb-automation", "icons/clock.svg", "自动化任务", cx, move |_, _, cx| {
                    t_auto.update(cx, |v, cx| v.open_automation(cx));
                }))
                .child(div().flex_grow_1())
                .child(
                    rail_icon("sb-settings", IconName::Settings, "设置", cx, move |_, _, cx| {
                        t_settings.update(cx, |v, cx| { v.settings_open = true; cx.notify(); });
                    }),
                );
        } else {
            let t_collapse = this.clone();
            let t_new = this.clone();
            let t_settings = this.clone();
            // 分组构建：每个工作区 = 34px 行（folder/title/折叠 chevron/
            //   hover +/…）+ 展开时的会话行；未分组会话排末尾。
            let mut all_rows: Vec<AnyElement> = Vec::new();
            let mut row_index = 0usize;
            let search_active = !self.search_query.is_empty();
            if search_active {
                // web searchTree：匹配会话平铺（工作区行常规渲染跳过）。
                // 本地标题命中在前（newest-first），后台内容命中按序续后
                // （上游 deriveSearchResults：local lead + backend order，
                // 同 id 去重保留内容摘录）；行形走 searchResultRow 两行。
                let needle = self.search_query.to_lowercase();
                let content = self
                    .content_results
                    .clone()
                    .filter(|(q, _, _)| q == &self.search_query);
                // 骨架（上游 search.pending）
                if self.searching && content.is_none() {
                    all_rows.push(
                        div()
                            .min_h(px(28.0))
                            .px_2()
                            .flex()
                            .items_center()
                            .text_size(px(12.0))
                            .line_height(px(17.0))
                            .text_color(theme::t().text_3)
                            .child("正在搜索会话历史…").into_any_element());
                    row_index += 1;
                }
                let mut listed: HashSet<String> = HashSet::new();
                let mut shown = 0usize;
                let mut has_more = false;
                // 本地标题命中（含会话 id 子串——上游 tree.ts 同语义）
                for meta in &self.sessions {
                    if shown >= 20 {
                        has_more = true;
                        break;
                    }
                    if self.archived.contains(meta.id.as_str()) {
                        continue;
                    }
                    let id_text = meta.id.as_str().to_lowercase();
                    if !meta.title.to_lowercase().contains(&needle)
                        && !id_text.contains(&needle)
                    {
                        continue;
                    }
                    listed.insert(meta.id.as_str().to_string());
                    let t_sw = this.clone();
                    let id = meta.id.clone();
                    let active = meta.id == current_id;
                    let ws_label = meta
                        .cwd
                        .clone()
                        .and_then(|cwd| self.workspaces.iter().find(|w| w.id == cwd).map(|w| w.title.clone()));
                    let (menu_app, menu_id, menu_title) =
                        (this.clone(), meta.id.as_str().to_string(), meta.title.clone());
                    all_rows.push(
                        search_result_row(
                            row_index,
                            meta.title.clone(),
                            ws_label,
                            None,
                            active,
                            self.running_ids.contains(&meta.id),
                            move |_, _, cx| {
                                let id = id.clone();
                                t_sw.update(cx, |v, cx| { v.switch_session(id, cx); });
                            },
                        )
                        // 右键 = 会话菜单（web 行统一挂 useContextMenu 触发器）
                        .context_menu(move |menu, _, _| {
                            session_menu(menu, &menu_app, &menu_id, &menu_title)
                        })
                        .into_any_element());
                    row_index += 1;
                    shown += 1;
                }
                // 内容命中（current-surface user/assistant 文本）
                if let Some((_, hits, more)) = &content {
                    for hit in hits.iter().cloned() {
                        if listed.contains(&hit.session_id) || shown >= 20 {
                            if shown >= 20 && !listed.contains(&hit.session_id) {
                                has_more = true;
                                break;
                            }
                            continue;
                        }
                        listed.insert(hit.session_id.clone());
                        let t_sw = this.clone();
                        let id = dsh_llm::SessionId::new(hit.session_id.clone());
                        let active = hit.session_id == current_id.as_str();
                        let title = hit.title.clone().unwrap_or_else(|| "未命名".into());
                        let ws_label = hit
                            .cwd
                            .clone()
                            .and_then(|cwd| self.workspaces.iter().find(|w| w.id == cwd).map(|w| w.title.clone()));
                        let snippet = hit.snippet.clone();
                        let (menu_app, menu_id, menu_title) =
                            (this.clone(), hit.session_id.clone(), title.clone());
                        all_rows.push(
                            search_result_row(
                                row_index,
                                title,
                                ws_label,
                                Some(snippet),
                                active,
                                self.running_ids.contains(&id),
                                move |_, _, cx| {
                                    let id = id.clone();
                                    t_sw.update(cx, |v, cx| { v.switch_session(id, cx); });
                                },
                            )
                            .context_menu(move |menu, _, _| {
                                session_menu(menu, &menu_app, &menu_id, &menu_title)
                            })
                            .into_any_element());
                        row_index += 1;
                        shown += 1;
                    }
                    if *more {
                        has_more = true;
                    }
                }
                // 空态（上游 search.noMatches）
                if shown == 0 && !(self.searching && content.is_none()) {
                    all_rows.push(
                        div()
                            .min_h(px(28.0))
                            .px_2()
                            .flex()
                            .items_center()
                            .text_size(px(12.0))
                            .line_height(px(17.0))
                            .text_color(theme::t().text_3)
                            .child("无匹配会话").into_any_element());
                    row_index += 1;
                }
                // 超限提示（上游 search.hasMore：仅显示前 20 条）
                if has_more {
                    all_rows.push(
                        div()
                            .min_h(px(24.0))
                            .px_2()
                            .flex()
                            .items_center()
                            .text_size(px(12.0))
                            .line_height(px(17.0))
                            .text_color(theme::t().text_3)
                            .child("仅显示前 20 条结果，请缩小搜索范围。").into_any_element());
                    row_index += 1;
                }
            }
            // 搜索命中：不发工作区树（会话已平铺为结果行——上游 searchTree
            // 整树替换语义；历史注释说了跳过但代码从未落实，本批修正）
            for w in &self.workspaces {
                if search_active && !self.group_flat {
                    continue;
                }
                let wid = w.id.clone();
                let wtitle = w.title.clone();
                let wid3 = wid.clone();
                let wcollapsed = self.collapsed_workspaces.contains(&wid);
                // --- 工作区行 ---
                {
                    let t_toggle = sb.clone();
                    let t_plus = this.clone();
                    let t_sb_uncollapse = sb.clone();
                    let group: SharedString = format!("ws-{wid}").into();
                    let g2 = group.clone();
                    all_rows.push(
                        div()
                            .id(SharedString::from(format!("ws-row-{wid}")))
                            .group(group)
                            .h(px(34.0))
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .px_2()
                            .rounded(px(8.0))
                            .cursor_pointer()
                            .hover(|s| s.bg(theme::t().hover))
                            .on_click(move |_, _, cx| {
                                let id = wid3.clone();
                                t_toggle.update(cx, |v, cx| {
                                    if !v.collapsed_workspaces.remove(&id) {
                                        v.collapsed_workspaces.insert(id);
                                    }
                                    cx.notify();
                                });
                            })
                            .child(Icon::new(IconName::Folder).size(px(16.0)).text_color(theme::t().accent))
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
                                    .child(wtitle.clone()),
                            )
                            .child(
                                // hover 出的操作（/…）
                                div()
                                    .id(SharedString::from(format!("ws-actions-{wid}")))
                                    .flex()
                                    .items_center()
                                    .gap_1()
                                    .opacity(0.0)
                                    .group_hover(g2, |s| s.opacity(1.0))
                                    .child({
                                        let w = wid.clone();
                                        let mut b = div()
                                            .id(SharedString::from(format!("ws-plus-{w}")))
                                            .size(px(16.0))
                                            .rounded(px(4.0))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .cursor_pointer()
                                            .hover(|s| s.bg(theme::t().active))
                                            // 行内按钮阻断冒泡：点 ＋ 不应同时
                                            // 折叠/展开工作区
                                            .on_click(move |_, _, cx| {
                                                cx.stop_propagation();
                                                let id = w.clone();
                                                // 先侧栏本地（收起组），再宿主
                                                t_sb_uncollapse.update(cx, |v, _| {
                                                    v.collapsed_workspaces.remove(&id);
                                                });
                                                t_plus.update(cx, |v, cx| {
                                                    v.current_workspace = Some(id.clone());
                                                    v.sync_fs_sandbox();
                                                    v.new_session(cx);
                                                });
                                            });
                                        b = b.child(Icon::new(IconName::Plus).size(px(12.0)).text_color(theme::t().text_2));
                                        b
                                    })
                                    .child({
                                        // 「…」= 官方下拉（web ContextMenuButton：
                                        // 菜单开在按钮左下）。mouse down 即阻断
                                        // 冒泡——点 … 只开菜单，不折叠/展开工作区
                                        let menu_app = this.clone();
                                        let menu_ws = wid.clone();
                                        Button::new(SharedString::from(format!("ws-more-{wid}")))
                                            .custom(crate::kit::quiet_bg(cx, theme::t().text_2, theme::t().active))
                                            .with_size(Size::XSmall)
                                            .icon(IconName::Ellipsis)
                                            .size(px(16.0))
                                            .p_0()
                                            .flex_none()
                                            .rounded(px(4.0))
                                            .dropdown_menu(move |menu, _, _| {
                                                workspace_menu(menu, &menu_app, &menu_ws)
                                            })
                                    }),
                            )
                            .child(Icon::new(if wcollapsed { IconName::ChevronRight } else { IconName::ChevronDown })
                                .size(px(12.0))
                                .text_color(theme::t().caption))
                            // 右键 = 工作区菜单（web 行统一挂 useContextMenu 触发器）
                            .context_menu({
                                let menu_app = this.clone();
                                let menu_ws = wid.clone();
                                move |menu, _, _| workspace_menu(menu, &menu_app, &menu_ws)
                            })
                            .into_any_element());
                    row_index += 1;
                }
                // --- 该组会话行 ---
                if !wcollapsed && !self.group_flat {
                    // web 语义：会话按其 project cwd 归组（目录即真相）
                    let w_key = dsh_persist::project_key(&w.path);
                    let members: Vec<&SessionMeta> = self
                        .sessions
                        .iter()
                        .filter(|m| {
                            !self.archived.contains(m.id.as_str())
                                && m.cwd
                                    .as_deref()
                                    .map(|c| dsh_persist::project_key(c) == w_key)
                                    .unwrap_or(false)
                        })
                        .collect();
                    let w_sids: Vec<String> = if self.order_manual {
                        let manual: Vec<String> = w.session_ids.clone();
                        let mut ordered: Vec<String> =
                            manual.into_iter().filter(|s| members.iter().any(|m| m.id.as_str() == s)).collect();
                        for m in &members {
                            if !ordered.iter().any(|s| s == m.id.as_str()) {
                                ordered.push(m.id.as_str().to_string());
                            }
                        }
                        ordered
                    } else {
                        members.iter().map(|m| m.id.as_str().to_string()).collect()
                    };
                    for sid in &w_sids {
                        if let Some(meta) = self.sessions.iter().find(|m| m.id.as_str() == sid) {
                            let t_sw = this.clone();
                            let id = meta.id.clone();
                            let active = meta.id == current_id;
                            {
                                // 「…」下拉与右键菜单共用同一组装函数
                                let menu_app = this.clone();
                                let menu_id = meta.id.as_str().to_string();
                                let menu_title = meta.title.clone();
                                all_rows.push(
                                    session_row(row_index, meta.title.clone(), meta.time_label.clone(), active, meta.blank, self.running_ids.contains(&meta.id), cx, move |_, _, cx| {
                                        let id = id.clone();
                                        t_sw.update(cx, |v, cx| { v.switch_session(id, cx); });
                                    }, {
                                        let menu_app = menu_app.clone();
                                        let menu_id = menu_id.clone();
                                        let menu_title = menu_title.clone();
                                        move |menu, _, _| session_menu(menu, &menu_app, &menu_id, &menu_title)
                                    })
                                    .context_menu(move |menu, _, _| session_menu(menu, &menu_app, &menu_id, &menu_title))
                                    .into_any_element());
                            }
                            row_index += 1;
                        }
                    }
                }
            }
            // 未分组会话：cwd 缺失或不属于任何工作区
            let ws_keys: std::collections::HashSet<String> = self
                .workspaces
                .iter()
                .map(|w| dsh_persist::project_key(&w.path))
                .collect();
            for meta in self.sessions.iter().filter(|m| {
                !self.archived.contains(m.id.as_str())
                    && m.cwd
                        .as_deref()
                        .map(|c| !ws_keys.contains(&dsh_persist::project_key(c)))
                        .unwrap_or(true)
            }) {
                let t_sw = this.clone();
                let id = meta.id.clone();
                let active = meta.id == current_id;
                {
                    // 「…」下拉与右键菜单共用同一组装函数
                    let menu_app = this.clone();
                    let menu_id = meta.id.as_str().to_string();
                    let menu_title = meta.title.clone();
                    all_rows.push(
                        session_row(row_index, meta.title.clone(), meta.time_label.clone(), active, meta.blank, self.running_ids.contains(&meta.id), cx, move |_, _, cx| {
                            let id = id.clone();
                            t_sw.update(cx, |v, cx| { v.switch_session(id, cx); });
                        }, {
                            let menu_app = menu_app.clone();
                            let menu_id = menu_id.clone();
                            let menu_title = menu_title.clone();
                            move |menu, _, _| session_menu(menu, &menu_app, &menu_id, &menu_title)
                        })
                        .context_menu(move |menu, _, _| session_menu(menu, &menu_app, &menu_id, &menu_title))
                        .into_any_element());
                }
                row_index += 1;
            }
            let t_search_toggle = sb.clone();
            let t_search_clear = sb.clone();
            let search_input_state = self.search_input.clone();
            let t_view_menu = sb.clone();
            let t_add_ws = this.clone();
            col = col
                .v_flex()
                .px_3()
                .py_1p5()
                .child(
                    // 品牌行：logo + 名字 + MIRROR pill + 折叠按钮（60px 高）
                    div()
                        .h(px(60.0))
                        .flex_none()
                        .flex()
                        .items_center()
                        .gap_2()
                        .pl_1()
                        .child(
                            div().flex_1().min_w_0().flex().items_center().gap_2()
                                .child(
                                    // 鲸像标（白鲸/深鲸随主题，28px 方图可见约 25×17）
                                    gpui::img(theme::brand_logo())
                                        .size(px(28.0)),
                                )
                                .child(
                                    div()
                                        .text_size(px(theme::FONT_BRAND))
                                        .line_height(px(24.0))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child("鲸像"),
                                )
                                .child(
                                    // 徽牌（品牌色底 + 反色字；本仓自有品牌件）
                                    kit::chip(theme::t().text, theme::t().bg_base)
                                        .px(px(4.0))
                                        .py_0()
                                        .rounded(px(3.0))
                                        .child(
                                            kit::label("MIRROR", 8.0, 16.0)
                                                .font_family(crate::widgets::theme_mono())
                                                .text_color(theme::t().bg_base),
                                        ),
                                ),
                        )
                        .child(
                            icon_btn("sb-collapse", IconName::PanelLeftClose, theme::t().text_2, "收起侧边栏", cx, move |_, _, cx| {
                                t_collapse.update(cx, |v, cx| { v.sidebar_collapsed = true; v.refresh_sidebar(cx); });
                            }),
                        ),
                )
                .child(
                    // 新建会话（web `.newSession`）：38 高、R12、0.5px l3 描边、底
                    // button-elevated-fill、hover 换 button-floating-hover、14/500/22，
                    // 行外边距 `0 (paint-inset + 1) 6`。官方 Button 承载 hover / active /
                    // 焦点环 / 键盘激活；内容包一层是因为官方按钮的图标—文字间距由
                    // 尺寸档决定（Medium = 8），web 是 label-gap 6。
                    Button::new("sb-new-session")
                        .custom(
                            ButtonCustomVariant::new(cx)
                                .color(theme::t().border_l3)
                                .foreground(theme::t().text.into())
                                .hover(theme::t().btn_floating_hover.into())
                                .active(theme::t().btn_floating_hover.into()),
                        )
                        .h(px(m::SIDEBAR_NEW_SESSION_HEIGHT_PX))
                        .flex_none()
                        .mx(px(m::SIDEBAR_NEW_SESSION_MARGIN_INLINE_PX))
                        .mb(px(m::SIDEBAR_NEW_SESSION_MARGIN_BOTTOM_PX))
                        .rounded(px(m::SIDEBAR_NEW_SESSION_RADIUS_PX))
                        .bg(theme::t().btn_elevated_fill)
                        .border(px(0.5))
                        .border_color(theme::t().border_l3)
                        .text_size(px(theme::FONT_ROW))
                        .line_height(px(m::SIDEBAR_NEW_SESSION_LEADING_PX))
                        .font_weight(FontWeight::MEDIUM)
                        .cursor_pointer()
                        .on_click(move |_, _, cx| {
                            t_new.update(cx, |v, cx| { v.new_session(cx); });
                        })
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(m::SIDEBAR_LABEL_GAP_PX))
                                .child(Icon::new(IconName::Plus).size(px(16.0)))
                                .child("新建会话"),
                        ),
                )
                .child(
                    // 自动化任务导航行（A6：上游 sidebar.panellist 的 TaskManagerIcon
                    // 行——点击换中栏主面板，会话不动）。web `.panelRow`：32 高、
                    // `padding: 5px calc(12 − 3)`、R12、gap = label-gap、14/22 一级字、
                    // 图标 16 随字色；底色经 3px 透明边框内缩（这里用 3px 外边距等价）；
                    // `.panelList` 与上一行 gap 2、自身 margin-bottom 8。宽栏不带 tooltip。
                    {
                        let t_auto = this.clone();
                        Button::new("sb-automation")
                            .custom(kit::quiet(cx, theme::t().text))
                            .h(px(m::SIDEBAR_PANEL_ROW_HEIGHT_PX))
                            .flex_none()
                            .mt(px(m::SIDEBAR_PANEL_LIST_GAP_PX))
                            .mb(px(m::SIDEBAR_PANEL_LIST_MARGIN_BOTTOM_PX))
                            .mx(px(m::SIDEBAR_PAINT_INSET_PX))
                            .px(px(m::SIDEBAR_ROW_INSET_PX))
                            .rounded(px(m::SIDEBAR_PANEL_ROW_RADIUS_PX))
                            .text_size(px(theme::FONT_ROW))
                            .line_height(px(m::SIDEBAR_PANEL_ROW_LEADING_PX))
                            .cursor_pointer()
                            .on_click(move |_, _, cx| {
                                t_auto.update(cx, |v, cx| v.open_automation(cx));
                            })
                            .child(
                                div()
                                    .w_full()
                                    .flex()
                                    .items_center()
                                    .gap(px(m::SIDEBAR_LABEL_GAP_PX))
                                    .child(Icon::default().path("icons/clock.svg").size(px(16.0)))
                                    .child("自动化任务"),
                            )
                    },
                )
                .child(
                    // 区块头：会话 + 搜索 / 视图 / 新建工作区（web .sectionHeader）
                    div()
                        .h(px(36.0))
                        .flex_none()
                        .flex()
                        .items_center()
                        .pl_1()
                        .mb_1()
                        .when(!self.search_open, |hdr| {
                            hdr.child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .text_size(px(theme::FONT_ROW))
                                    .line_height(px(20.0))
                                    .text_color(theme::t().text_3)
                                    .child("工作区"),
                            )
                            .child(
                                icon_btn("sb-search", IconName::Search, theme::t().text_2, "搜索会话", cx, move |_, window, cx| {
                                    let input = t_search_toggle.update(cx, |v, cx| {
                                        v.search_open = true;
                                        cx.notify();
                                        v.search_input.clone()
                                    });
                                    // 上游展开即 `searchInput.current?.focus()`：
                                    // 只用键盘时也必须直接落进输入框，否则要先
                                    // 再点一次搜索框才能打字（此前缺这一步）
                                    input.update(cx, |state, cx| state.focus(window, cx));
                                }),
                            )
                        })
                        .when(self.search_open, |hdr| {
                            // web .searchExpanded：动作簇（视图选项 / 添加
                            // 工作区）整体让位，药丸独占头行。展开动效对齐
                            // web 的 180ms ease-in-out：药丸从 28px 圆钮长到
                            // 整行，输入与清除钮同步淡入（gpui 无 CSS 过渡，
                            // 用 with_animation 补）
                            let search_bounds = self.sb_search_bounds.clone();
                            let pill_full = (width - 28.0).max(120.0);
                            hdr.child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .on_children_prepainted(move |children, _, _| {
                                        *search_bounds.borrow_mut() = children.first().cloned();
                                    })
                                    .child(
                                        // 上游 .searchExpanded：高 32、右内距 4、
                                        // 0.5px l4 边、R12（radius-md），该态下
                                        // 搜索钮 28×32——曾用 30 高 + R10（非标尺值）
                                        div()
                                            .id("sb-search-pill")
                                            .h(px(dsh_gpui::ui_metrics::SEARCH_PILL_HEIGHT_PX))
                                            .flex()
                                            .items_center()
                                            .overflow_hidden()
                                            .pr(px(dsh_gpui::ui_metrics::SEARCH_PILL_PAD_RIGHT_PX))
                                            .rounded(px(dsh_gpui::ui_metrics::SEARCH_PILL_RADIUS_PX))
                                            // web Input 原语（alpha.4）：0.5px，色阶 l2→l4
                                            .border(px(0.5))
                                            .border_color(theme::t().border_l4)
                                            .child(
                                                div()
                                                    .w(px(dsh_gpui::ui_metrics::SEARCH_BUTTON_WIDTH_PX))
                                                    .h(px(dsh_gpui::ui_metrics::SEARCH_BUTTON_HEIGHT_PX))
                                                    .flex_none()
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .child(
                                                        Icon::new(IconName::Search)
                                                            .size(px(11.0))
                                                            .text_color(theme::t().caption),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .min_w_0()
                                                    .flex()
                                                    .items_center()
                                                    .child(
                                                        Input::new(&self.search_input)
                                                            .appearance(false)
                                                            .flex_1()
                                                            .min_w_0()
                                                            // 上游 .searchExpanded .searchInput：
                                                            // margin-left -2px（贴住搜索钮）
                                                            .ml(px(dsh_gpui::ui_metrics::SEARCH_INPUT_MARGIN_LEFT_PX))
                                                            .text_size(px(dsh_gpui::ui_metrics::SEARCH_INPUT_FONT_PX)),
                                                    )
                                                    .child({
                                                        // 上游 .clearButton：24×24、R8
                                                        // （方形圆角，不是圆形钮）
                                                        div()
                                                            .id("sb-search-clear")
                                                            .w(px(dsh_gpui::ui_metrics::SEARCH_CLEAR_SIZE_PX))
                                                            .h(px(dsh_gpui::ui_metrics::SEARCH_CLEAR_SIZE_PX))
                                                            .flex_none()
                                                            .flex()
                                                            .items_center()
                                                            .justify_center()
                                                            .rounded(px(dsh_gpui::ui_metrics::SEARCH_CLEAR_RADIUS_PX))
                                                            .cursor_pointer()
                                                            .text_color(theme::t().text_2)
                                                            .hover(|s| s.bg(theme::t().hover))
                                                            .on_click(move |_, window, cx| {
                                                                t_search_clear.update(cx, |v, cx| {
                                                                    v.search_open = false;
                                                                    v.search_query.clear();
                                                                    search_input_state.update(cx, |s, cx| {
                                                                        s.set_value("", window, cx);
                                                                    });
                                                                    cx.notify();
                                                                });
                                                            })
                                                            .child(Icon::new(IconName::Close).size(px(14.0)))
                                                    })
                                                    .with_animation(
                                                        "sb-search-fade",
                                                        Animation::new(Duration::from_millis(
                                                            120,
                                                        )),
                                                        |el, delta| el.opacity(delta),
                                                    ),
                                            )
                                            .with_animation(
                                                "sb-search-expand",
                                                Animation::new(Duration::from_millis(180))
                                                    .with_easing(ease_in_out),
                                                move |pill, delta| {
                                                    pill.w(px(28.0 + (pill_full - 28.0) * delta))
                                                },
                                            ),
                                    ),
                            )
                        })
                        .when(!self.search_open, |hdr| {
                            // web .headerActions：搜索展开时整簇隐藏
                            hdr.child({
                                let menu_sb = t_view_menu.clone();
                                // 视图选项 = 官方下拉。web ViewOptionsMenu 的
                                // align=end：菜单右缘对齐按钮右缘、下方 4px
                                icon_btn("sb-view", IconName::Ellipsis, theme::t().text_2, "视图选项", cx, |_, _, _| ())
                                    .dropdown_menu_with_anchor(Anchor::TopRight, move |menu, _, cx| {
                                        let (group_flat, order_manual) =
                                            menu_sb.read_with(cx, |v, _| (v.group_flat, v.order_manual));
                                        view_menu(menu, &menu_sb, group_flat, order_manual)
                                    })
                            })
                            .child(
                                icon_btn("sb-add-workspace", IconName::Plus, theme::t().text_2, "添加工作区", cx, move |_, window, cx| {
                                    // 异步目录拾取：Task 丢弃即取消，必须 detach。
                                    // 不挂父窗：rfd set_parent 会调 gpui Window 的
                                    // display_handle()，0.2.2 Windows 后端是
                                    // unimplemented!()，点击即崩（panic 绕过 rfd
                                    // 的 .ok() 容错）；无主对话框在 Windows 上安全。
                                    let _ = window;
                                    let t = t_add_ws.clone();
                                    let dialog = rfd::AsyncFileDialog::new();
                                    cx.spawn(move |acx: &mut AsyncApp| {
                                        let mut acx = acx.clone();
                                        async move {
                                            let picked = dialog.pick_folder().await;
                                            if let Some(folder) = picked {
                                                let p = folder.path().to_string_lossy().to_string();
                                                let _ = t.update(&mut acx, |v, cx| {
                                                    if !v.workspaces.iter().any(|w| w.path == p) {
                                                        v.create_workspace(p, cx);
                                                    }
                                                });
                                            }
                                        }
                                    })
                                    .detach();
                                })
                            )
                        }),
                )
                .child(
                    // 会话列表 + 底部渐隐（web .fade）
                    div()
                        .relative()
                        .flex_grow_1()
                        .min_h_0()
                        .child(
                            div()
                                .id("sidebar-list")
                                .h_full()
                                .overflow_y_scroll()
                                .v_flex()
                                .gap_0p5()
                                .children(all_rows),
                        )
                        .child(
                            // 底部渐隐（web .fade）：起点必须是与 sidebar_bg 同
                            // 色但 alpha=0 的颜色——若用 transparent_black，浅色
                            // 侧栏上插值的中间像素会变灰，呈现一条黑带。
                            div()
                                .absolute()
                                .bottom_0()
                                .left_0()
                                .right_0()
                                .h(px(24.0))
                                .bg(linear_gradient(
                                    180.0,
                                    linear_color_stop(
                                        {
                                            let sbg = theme::t().sidebar_bg;
                                            gpui::Rgba { r: sbg.r, g: sbg.g, b: sbg.b, a: 0.0 }
                                        },
                                        0.0,
                                    ),
                                    linear_color_stop(theme::t().sidebar_bg, 1.0),
                                )),
                        ),
                )
                .when(self.search_open, |col| {
                    // web WorkspaceBrowser 外点收起：点搜索药丸之外先失焦，
                    // 查询为空才收起；非空保持展开（结果仍可见）
                    let search_bounds = self.sb_search_bounds.clone();
                    let t = sb.clone();
                    col.child(
                        div().absolute().child(canvas(
                            move |_, _, _| {},
                            move |_, _, window, _| {
                                let bounds = search_bounds.borrow().clone().unwrap_or_default();
                                window.on_mouse_event(
                                    move |event: &MouseDownEvent, phase: DispatchPhase, _, cx| {
                                        if phase == DispatchPhase::Bubble
                                            && !bounds.contains(&event.position)
                                        {
                                            t.update(cx, |v, cx| {
                                                if v.search_open
                                                    && v.search_query.trim().is_empty()
                                                {
                                                    v.search_open = false;
                                                    cx.notify();
                                                }
                                            });
                                        }
                                    },
                                );
                            },
                        )),
                    )
                })
                .child(
                    // 底部设置（web ui-settings-general `.triggerRow` > `.trigger`）：行
                    // 上下外边距 4；钮 42 高、`padding: 0 calc(12 − 3)`、R12、gap =
                    // label-gap、14/22 一级字、图标 16 随字色，底色经 3px 透明边框内缩
                    // （3px 外边距等价）；带「设置」tooltip（web 还带快捷键 chip，本仓
                    // 未绑定该快捷键，不画）。
                    div()
                        .flex_none()
                        .my(px(m::SIDEBAR_SETTINGS_ROW_MARGIN_PX))
                        .child(
                            Button::new("sb-settings")
                                .custom(kit::quiet(cx, theme::t().text))
                                .h(px(m::SIDEBAR_SETTINGS_TRIGGER_HEIGHT_PX))
                                .flex_none()
                                .mx(px(m::SIDEBAR_PAINT_INSET_PX))
                                .px(px(m::SIDEBAR_ROW_INSET_PX))
                                .rounded(px(m::SIDEBAR_SETTINGS_TRIGGER_RADIUS_PX))
                                .text_size(px(theme::FONT_ROW))
                                .line_height(px(m::SIDEBAR_PANEL_ROW_LEADING_PX))
                                .cursor_pointer()
                                .tooltip("设置")
                                .on_click(move |_, _, cx| {
                                    t_settings.update(cx, |v, cx| { v.settings_open = true; cx.notify(); });
                                })
                                .child(
                                    div()
                                        .w_full()
                                        .flex()
                                        .items_center()
                                        .gap(px(m::SIDEBAR_LABEL_GAP_PX))
                                        .child(Icon::new(IconName::Settings).size(px(16.0)))
                                        .child("设置"),
                                ),
                        ),
                );
        }
        col
    }
}

// --- 菜单内容组装（「…」下拉与右键上下文菜单共用） ------------------------------
//
// 卡与行的外观由 `kit::MenuRow` 钉到 web 标尺（ui-primitives Menu：r20 卡、
// elevation-prominent、行 hover 浅底且字色不变）；菜单的最小/最大宽取 web
// `.list`（min 144 / max 360；视图菜单 `.viewOptionsMenu` min 200）。

/// 会话行菜单：web Rows 会话菜单三项 + 本地删除——rename / fork / archive / delete。
fn session_menu(menu: PopupMenu, app: &Entity<AppView>, id: &str, title: &str) -> PopupMenu {
    let (rename, fork, archive, delete) = (app.clone(), app.clone(), app.clone(), app.clone());
    let (id, title) = (id.to_string(), title.to_string());
    kit::menu_sized(kit::MenuRow::Standard.menu(menu), 144.0, 360.0, None)
        .item(PopupMenuItem::new("重命名").on_click({
            let (app, id, title) = (rename.clone(), id.clone(), title.clone());
            move |_, window, cx| {
                let (id, title) = (id.clone(), title.clone());
                app.update(cx, |v, cx| {
                    v.renaming_session = Some(id);
                    v.rename_input.update(cx, |s, cx| s.set_value(&title, window, cx));
                    cx.notify();
                });
            }
        }))
        .item(PopupMenuItem::new("分叉会话").on_click({
            let (app, id) = (fork.clone(), id.clone());
            move |_, _, cx| {
                let sid = dsh_llm::SessionId::new(id.clone());
                app.update(cx, |v, cx| v.fork_session(&sid, cx));
            }
        }))
        // web：归档不触碰日志，不作破坏性标红
        .item(PopupMenuItem::new("归档会话").on_click({
            let (app, id) = (archive.clone(), id.clone());
            move |_, _, cx| {
                let sid = dsh_llm::SessionId::new(id.clone());
                app.update(cx, |v, cx| v.archive_session(&sid, cx));
            }
        }))
        // 删除（用户定向本地功能；上游仅归档）：破坏性——红字，先进确认弹窗
        .item(
            PopupMenuItem::new("删除会话")
                .danger()
                .on_click({
                    let (app, id, title) = (delete.clone(), id.clone(), title.clone());
                    move |_, _, cx| {
                        let (id, title) = (id.clone(), title.clone());
                        app.update(cx, |v, cx| {
                            v.confirm_session_delete = Some((id, title));
                            cx.notify();
                        });
                    }
                }),
        )
}

/// 工作区行菜单：rename / delete。
fn workspace_menu(menu: PopupMenu, app: &Entity<AppView>, ws: &str) -> PopupMenu {
    let (rename, delete) = (app.clone(), app.clone());
    let (id, delete_id) = (ws.to_string(), ws.to_string());
    kit::menu_sized(kit::MenuRow::Standard.menu(menu), 144.0, 360.0, None)
        .item(PopupMenuItem::new("重命名").on_click(move |_, window, cx| {
            let id = id.clone();
            rename.update(cx, |v, cx| {
                // web 重命名草稿取当前标题（打开时聚焦并全选）
                let title = v
                    .workspaces
                    .iter()
                    .find(|w| w.id == id)
                    .map(|w| w.title.clone())
                    .unwrap_or_default();
                v.renaming_workspace = Some(id);
                v.rename_input.update(cx, |s, cx| s.set_value(&title, window, cx));
                cx.notify();
            });
        }))
        .item(
            PopupMenuItem::new("删除工作区")
                .danger()
                .on_click(move |_, _, cx| {
                    let id = delete_id.clone();
                    delete.update(cx, |v, cx| {
                        v.delete_workspace(&id);
                        v.refresh_sidebar(cx);
                    });
                }),
        )
}

/// 视图选项菜单（web ViewOptionsMenu 的分组 / 排序两组）：分组 label + 单选行，
/// 选中项尾部带勾。web 现行版每行带图标并多一组「归档筛选」、多一种
/// workspace-tree 分组——属上游功能差距（见 backlog），这里保持既有两项。
fn view_menu(
    menu: PopupMenu,
    sb: &Entity<SidebarView>,
    group_flat: bool,
    order_manual: bool,
) -> PopupMenu {
    let (group_ws, group_flat_pick, order_manual_pick, order_updated_pick) =
        (sb.clone(), sb.clone(), sb.clone(), sb.clone());
    kit::menu_sized(
        kit::MenuRow::Dense.menu(menu).check_side(Side::Right),
        200.0,
        360.0,
        None,
    )
    .label("分组方式")
    .item(PopupMenuItem::new("按工作区").checked(!group_flat).on_click(move |_, _, cx| {
        group_ws.update(cx, |v, cx| {
            v.group_flat = false;
            cx.notify();
        });
    }))
    .item(PopupMenuItem::new("单列表").checked(group_flat).on_click(move |_, _, cx| {
        group_flat_pick.update(cx, |v, cx| {
            v.group_flat = true;
            cx.notify();
        });
    }))
    .separator()
    .label("排序方式")
    .item(PopupMenuItem::new("手动排序").checked(order_manual).on_click(move |_, _, cx| {
        order_manual_pick.update(cx, |v, cx| {
            v.order_manual = true;
            cx.notify();
        });
    }))
    .item(PopupMenuItem::new("最近更新").checked(!order_manual).on_click(move |_, _, cx| {
        order_updated_pick.update(cx, |v, cx| {
            v.order_manual = false;
            cx.notify();
        });
    }))
}
