//! 设置面板 —— 1:1 对齐 web `ui-settings-general/SettingsRoot`：
//! 官方 Dialog 模态层里的 824px R28 面板（212px 左导航 + 54px 头 + 滚动内容区）。
//! 页：通用设置（外观/语言/Enter 行为）、模型（DeepSeek key + 模型）、
//! 插件 / Agent 预设（空态占位，agent 层尚未接入这两个系统）。

use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_component::button::{Button, ButtonCustomVariant, ButtonVariants as _};
use gpui_component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_component::{Disableable, Placement, Side, Sizable as _, Size, checkbox::Checkbox};
// 根上的 `Collapsible` 同时是 gpui_base 的 trait 名（类型位置会被 trait 遮住），
// 门面结构体要走模块路径取。
use gpui_component::collapsible::Collapsible;
use gpui_component::switch::Switch;
use gpui_component::{Icon, IconName, StyledExt, input::{Input, InputState}};

use crate::kit;
use crate::{
    AppView, AppearanceMode, AddingMode, EditModelRow, EnterBehavior, FetchTarget, ModelRowScope, SettingsTab,
    TranscriptView, PROVIDER_CATALOG, valid_route_id,
};
use crate::theme;

/// 设置面板本体。模态层（遮罩、Esc、点遮罩关闭、焦点圈定）由官方 Dialog 承担，
/// 见 main.rs 的 `ModalKind::Settings`；高度按视口取（切分节时面板不随内容抖动）。
pub(crate) fn settings_panel(
    app: &AppView,
    this: &Entity<AppView>,
    viewport_h: f32,
    cx: &App,
) -> Div {
    let tk = theme::t();
    let t_close = this.clone();

    // 导航轨（上游 `.nav { padding: 10px 12px 0 }` + `.navTitle { padding:
    // 22px 12px 8px 24px; 16/24/500 }`）：标题占一行 18+24+12 = 54，与内容区
    // `.header` 的 h54 同线，第一个导航格从 y=54 起；格子左缘落在面板左侧
    // 12px（`.nav` 的左右内距），标题文字左缘 24（12 + 标题自身 12）。
    //
    // 实现取「字面量 + 显式行盒」而不是四个常量相加：nightly 1.101 在本仓
    // 会把这类多常量连加折叠成 64（旧实现的 22+24+18），且写成分段表达式
    // 也不可靠（见 ui_metrics 里 SETTINGS_NAV_LIST_TOP_PX 的注释）。
    // 标题行高写成定值，不依赖字体行盒的取整。
    use dsh_gpui::ui_metrics as sm;
    let tk_nav = tk;
    let nav = div()
        // 上游 `.panel` 网格首列 212px（曾为 188）
        .w(px(212.0))
        .flex_none()
        .v_flex()
        .pt(px(sm::SETTINGS_NAV_PAD_TOP_PX))
        .px(px(sm::SETTINGS_NAV_PAD_X_PX))
        .child(
            div()
                .id("set-nav-title-row")
                .flex_none()
                .h(px(sm::SETTINGS_NAV_TITLE_LEADING_PX))
                .mb(px(sm::SETTINGS_NAV_TITLE_MARGIN_BOTTOM_PX))
                .pl(px(sm::SETTINGS_NAV_TITLE_INSET_PX))
                // 不设 line_height：GPUI 的显式行高会把单行文字顶到盒顶
                // 绘制（其余地方只用在多行文本框），标题用字体自然行盒，
                // 由 `.h(24)` + 8px 外边距定几何。
                .text_size(px(sm::SETTINGS_NAV_TITLE_FONT_PX))
                .font_weight(FontWeight::MEDIUM)
                .text_color(tk_nav.text)
                .child("设置"),
        )
        .child(
            div()
                // 上游 `.navList { gap: 4px }`（曾写 8）
                .v_flex()
                .gap(px(dsh_gpui::ui_metrics::SETTINGS_NAV_GAP_PX))
                .child(nav_cell("set-nav-general", IconName::Settings, "通用设置", app.settings_tab == SettingsTab::General, cx, {
                    let t = this.clone();
                    move |_, _, cx| t.update(cx, |v, cx| { v.settings_tab = SettingsTab::General; cx.notify(); })
                }))
                .child(nav_cell("set-nav-models", IconName::Bot, "模型", app.settings_tab == SettingsTab::Models, cx, {
                    let t = this.clone();
                    move |_, _, cx| t.update(cx, |v, cx| { v.settings_tab = SettingsTab::Models; cx.notify(); })
                }))
                .child(nav_cell("set-nav-plugins", IconName::Palette, "插件", app.settings_tab == SettingsTab::Plugins, cx, {
                    let t = this.clone();
                    move |_, _, cx| t.update(cx, |v, cx| { v.settings_tab = SettingsTab::Plugins; cx.notify(); })
                }))
                .child(nav_cell("set-nav-presets", IconName::SquareTerminal, "Agent 预设", app.settings_tab == SettingsTab::Presets, cx, {
                    let t = this.clone();
                    move |_, _, cx| t.update(cx, |v, cx| { v.settings_tab = SettingsTab::Presets; cx.notify(); })
                })),
        );

    // 头（web .header：h54、pad(20,14,8,10)、右侧动作组）
    let header = div()
        .flex_none()
        .h(px(sm::SETTINGS_HEADER_H_PX))
        .flex()
        .items_center()
        .pt(px(sm::SETTINGS_HEADER_PAD_TOP_PX))
        .pb(px(sm::SETTINGS_HEADER_PAD_BOTTOM_PX))
        .pl(px(sm::SETTINGS_HEADER_PAD_L_PX))
        .pr(px(sm::SETTINGS_HEADER_PAD_R_PX))
        .child(div().flex_1())
        // `settings.action` 槽（SettingsDocumentAction）：
        // `<Button variant="outline" size="sm">`——官方 `Button` 的 outline / sm 档
        .child(compact_action_button("set-open-config", "打开配置文件", false, cx, |_, _, _| {
            // 直接打开 settings.yaml（系统默认关联程序）
            crate::open_settings_file();
        }))
        .child(
            // 上游 SettingsRoot `.close`：28px + `--dsw-radius-sm` = R8（曾画成圆）、
            // 一级字、hover 铺底；文字只给无障碍（`.hiddenLabel`）
            Button::new("set-close")
                .custom(kit::quiet(cx, tk.text))
                .icon(IconName::Close)
                .with_size(Size::Small)
                .size(px(sm::SETTINGS_CLOSE_SIZE_PX))
                .flex_none()
                .ml(px(sm::SETTINGS_HEADER_GAP_PX))
                .rounded(px(sm::SETTINGS_CLOSE_RADIUS_PX))
                .cursor_pointer()
                .accessibility_label("关闭")
                .on_click(move |_, _, cx| {
                    t_close.update(cx, |v, cx| { v.settings_open = false; cx.notify(); });
                }),
        );

    // 内容区（web .options：pad(0,24,24,24)、滚动）
    let content = match app.settings_tab {
        SettingsTab::General => general_page(app, &this, cx),
        SettingsTab::Models => models_page(app, this, cx),
        SettingsTab::Plugins => plugins_page(app, &this),
        SettingsTab::Presets => presets_page(app, &this),
    };
    let options = div()
        .id("set-options")
        .flex_1()
        .min_w_0()
        .overflow_y_scroll()
        .pr_6()
        .pl_6()
        .pb_6()
        .child(content);

    // 上游 SettingsRoot `.panel`：宽 824、高 min(800, vh−48)、半径 R28
    // （--dsw-radius-panel）、底色 bg-layer-2。
    div()
        .relative()
        .w(px(dsh_gpui::ui_metrics::SETTINGS_PANEL_WIDTH_PX))
        .h(px(dsh_gpui::ui_metrics::settings_panel_height(viewport_h)))
        .flex()
        .rounded(px(dsh_gpui::ui_metrics::SETTINGS_PANEL_RADIUS_PX))
        .overflow_hidden()
        .bg(tk.surface)
        .shadow(theme::elevation_prominent())
        .child(nav)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .v_flex()
                .child(header)
                .child(options),
        )
}

/// 删除模型提供方的确认（web 删除类对话框：警示头行 + 描述 + 取消 / 删除两枚
/// outline）。叠在设置面板之上，是独立的官方 Dialog。
pub(crate) fn delete_confirm_body(app: &AppView, _this: &Entity<AppView>, cx: &App) -> AnyElement {
    let tk = theme::t();
    let id = app.confirm_delete.clone().unwrap_or_default();
    div()
        .child(kit::modal_header(
            format!("删除 {id}？"),
            true,
            cx,
        ))
        .child(kit::modal_description(format!(
            "删除 {id} 会移除其配置；其使用的凭证（如有）由其他位置管理，将会保留。"
        )))
        .child(
            kit::modal_footer()
                .child(kit::button_md("modal-cancel", "取消", false, cx, kit::cancel))
                .child(
                    kit::button_md("modal-confirm", "删除", false, cx, kit::confirm)
                        .text_color(tk.error),
                ),
        )
        .into_any_element()
}

/// 导航格（web `.navCell`：`<nav>` 里的 `<button>`，40 高、R12、pad(9,16,9,12)、
/// gap 8、14/22 一级字；active 填 sidebar-nav-item-active、图标取强调色，hover
/// 铺底）。官方 `Button` 承担 hover / active / 焦点环 / 无障碍名——web 这里是
/// nav 里的普通按钮（`aria-current`，Tab 逐格走、没有方向键漫游），**不是
/// tablist**，所以不套 `Tabs`。选中格不给 hover 底：`.navCell.active` 声明在
/// `:hover` 之后且同特异度，选中填充不被 hover 冲掉。
fn nav_cell(
    id: &'static str,
    icon: IconName,
    label: &'static str,
    active: bool,
    cx: &App,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Button {
    use dsh_gpui::ui_metrics as fm;
    let tk = theme::t();
    Button::new(id)
        .custom(if active {
            ButtonCustomVariant::new(cx).foreground(tk.text.into())
        } else {
            kit::quiet(cx, tk.text)
        })
        .h(px(fm::SETTINGS_NAV_CELL_H_PX))
        .flex_none()
        .pl(px(fm::SETTINGS_NAV_CELL_PAD_L_PX))
        .pr(px(fm::SETTINGS_NAV_CELL_PAD_R_PX))
        .py(px(fm::SETTINGS_NAV_CELL_PAD_Y_PX))
        .rounded(px(fm::SETTINGS_NAV_CELL_RADIUS_PX))
        .cursor_pointer()
        .when(active, |b| b.bg(tk.nav_active))
        .on_click(on_click)
        // 官方内容容器居中排：左对齐与 8px 图文间距靠一个撑满的子元素
        .child(
            div()
                .w_full()
                .flex()
                .items_center()
                .gap(px(fm::SETTINGS_NAV_CELL_GAP_PX))
                .child(
                    Icon::new(icon)
                        .size(px(fm::SETTINGS_NAV_ICON_PX))
                        .text_color(if active { tk.accent } else { tk.text_2 }),
                )
                // `.navLabel`：flex 1、单行省略
                .child(
                    kit::label(label, fm::SETTINGS_NAV_CELL_FONT_PX, fm::SETTINGS_NAV_CELL_LEADING_PX)
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis(),
                ),
        )
}

/// 设置行（web 通用页行：label + 说明 + 右控件，行间 l2 发丝线）。
fn settings_row(label: &str, desc: &str, control: impl IntoElement, last: bool) -> Div {
    let tk = theme::t();
    // 上游 settings-form/fields.module.css `.field`：padding 12px 0、
    // gap 6px、标签 13px/1.5、说明 12px/1.6；行间是 `.field + .field` 的
    // 0.5px border-top 发丝（不是 border-bottom）。此前 gap 16 + 上下
    // padding 16 + 标签 14px/22，行比上游高约 8px、字号大一档。
    use dsh_gpui::ui_metrics::*;
    let mut row = div()
        .w_full()
        .flex()
        .items_center()
        .gap(px(16.0))
        .py(px(FIELD_PAD_Y_PX))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .v_flex()
                .gap(px(FIELD_GAP_PX))
                .child(
                    div()
                        .text_size(px(FIELD_LABEL_FONT_PX))
                        .line_height(px(FIELD_LABEL_LEADING_PX))
                        .text_color(tk.text)
                        .child(label.to_string()),
                )
                .child(
                    div()
                        .text_size(px(FIELD_HELP_FONT_PX))
                        .line_height(px(FIELD_HELP_LEADING_PX))
                        .text_color(tk.text_3)
                        .child(desc.to_string()),
                ),
        )
        .child(control);
    if !last {
        // `.field + .field { border-top: 0.5px }`——画在上边缘
        row = row.border_t(px(FIELD_RULE_PX)).border_color(tk.border_l2);
    }
    row
}

/// 分段控件（h28 r14 胶囊；选中段 elevated 底 + primary 字）——各段是官方
/// `Button`（焦点环 / a11y pressed 态），选中与悬停配色钉 web 标尺。
///
/// 未用官方 `ToggleGroup`：它的 hover/选中底色取主题 accent（本仓 accent 是
/// 行内代码底色，亮色下近白），hover 还会把字换成一级色，实例样式盖不住。
fn segmented(
    id: &'static str,
    options: &[(&'static str, bool, bool)], // (label, selected, enabled)
    cx: &App,
    on_pick: impl Fn(usize, &ClickEvent, &mut Window, &mut App) + 'static + Clone,
) -> Div {
    let tk = theme::t();
    let mut seg = div()
        .h(px(28.0))
        .flex()
        .items_center()
        .p(px(2.0))
        .gap(px(2.0))
        .rounded(px(14.0))
        .bg(tk.layer1);
    for (i, (label, selected, enabled)) in options.iter().enumerate() {
        let on = on_pick.clone();
        seg = seg.child(
            Button::new(SharedString::from(format!("{id}-{i}")))
                // 选中段 hover 不变色：变体的 hover/active 底同静息底
                .custom(if *selected {
                    kit::filled(cx, tk.text, tk.elevated)
                } else {
                    kit::quiet(cx, tk.text_3)
                })
                .toggled(*selected)
                .h(px(24.0))
                .px(px(12.0))
                .rounded(px(12.0))
                .cursor_pointer()
                .when(*selected, |b| b.bg(tk.elevated))
                .when(!*enabled, |b| b.disabled(true).opacity(0.5))
                .when(*enabled, |b| {
                    b.on_click(move |e, w, cx| on(i, e, w, cx))
                })
                .child(kit::label(*label, theme::FONT_TAB, 20.0)),
        );
    }
    seg
}

/// 通用设置页。
fn general_page(app: &AppView, this: &Entity<AppView>, cx: &App) -> Div {
    let tk = theme::t();
    let t = this.clone();
    let t_ws_switch = t.clone();
    let web_search_switch = segmented(
        "set-web-search",
        &[
            ("启用", app.settings.web_search.enabled, true),
            ("停用", !app.settings.web_search.enabled, true),
        ],
        cx,
        move |i, _, _, cx| {
            let enabled = i == 0;
            t_ws_switch.update(cx, |v, cx| {
                if v.settings.web_search.enabled != enabled {
                    v.settings.web_search.enabled = enabled;
                    v.persist_settings();
                    cx.notify();
                }
            });
        },
    );
    let web_search_key_input = Input::new(&app.web_search_key_input)
        .appearance(false)
        .w(px(220.0));
    let web_search_base_url_input = Input::new(&app.web_search_base_url_input)
        .appearance(false)
        .w(px(220.0));
    let web_search_count_input = Input::new(&app.web_search_count_input)
        .appearance(false)
        .w(px(60.0));
    let t_ws = this.clone();
    let web_search_save_button = div()
        .id("set-web-search-save")
        .h(px(28.0))
        .px(px(12.0))
        .flex()
        .items_center()
        .rounded(px(8.0))
        .border(px(0.5))
        .border_color(tk.border_l3)
        .text_size(px(theme::FONT_TAB))
        .text_color(tk.text)
        .cursor_pointer()
        .hover(|st| st.bg(tk.hover))
        .child("保存搜索设置")
        .on_click(move |_, window, cx| {
            t_ws.update(cx, |v, cx| v.apply_web_search_settings(window, cx));
        });
    let appearance = segmented(
        "set-appearance",
        &[
            ("浅色", app.settings.appearance == AppearanceMode::Light, true),
            ("深色", app.settings.appearance == AppearanceMode::Dark, true),
            ("跟随系统", app.settings.appearance == AppearanceMode::System, true),
        ],
        cx,
        move |i, _, _, cx| {
            let mode = match i {
                0 => AppearanceMode::Light,
                1 => AppearanceMode::Dark,
                _ => AppearanceMode::System,
            };
            t.update(cx, |v, cx| v.set_appearance(mode, cx));
        },
    );

    let t2 = this.clone();
    let language = segmented(
        "set-language",
        &[
            ("中文", true, true),
            ("English", false, false),
        ],
        cx,
        move |_, _, _, _cx| {
            let _ = &t2;
        },
    );

    // 权限默认预设行（上游 settings.permission defaultPreset）：三段选择
    // 写 settings.yaml，供新会话 pin 消费
    let t_perm = this.clone();
    let default_perm = crate::default_permission_preset();
    let permission = segmented(
        "set-permission",
        &[
            ("仅可查看", default_perm == "read-only", true),
            ("工作区内修改", default_perm == "workspace-write", true),
            ("完全权限", default_perm == "danger-full-access", true),
        ],
        cx,
        move |i, _, _, cx| {
            let key = ["read-only", "workspace-write", "danger-full-access"][i];
            t_perm.update(cx, |v, _| v.set_default_permission_preset(key));
        },
    );

    let t3 = this.clone();
    let enter = segmented(
        "set-enter",
        &[
            ("排队发送", app.settings.enter == EnterBehavior::Queue, true),
            ("打断", app.settings.enter == EnterBehavior::Interrupt, true),
        ],
        cx,
        move |i, _, _, cx| {
            let behavior = if i == 0 { EnterBehavior::Queue } else { EnterBehavior::Interrupt };
            t3.update(cx, |v, cx| v.set_enter_behavior(behavior, cx));
        },
    );

    let t_transcript = this.clone();
    let transcript = segmented(
        "set-transcript",
        &[
            ("标准", app.settings.transcript_view == TranscriptView::Normal, true),
            ("紧凑", app.settings.transcript_view == TranscriptView::Compact, true),
        ],
        cx,
        move |i, _, _, cx| {
            let mode = if i == 0 { TranscriptView::Normal } else { TranscriptView::Compact };
            t_transcript.update(cx, |v, cx| {
                if v.settings.transcript_view != mode {
                    v.settings.transcript_view = mode;
                    v.persist_settings();
                    // 折叠派生在 ChatView 内，镜像须同步（否则 compact 切换
                    // 不生效直到下一次会话切换）
                    v.chat.update(cx, |c, _| c.transcript_view = mode);
                    cx.notify();
                }
            });
        },
    );

    // 工作步骤收起时机（上游 settings.collapse.*，CollapseTiming）：
    // Browser-local 内存偏好（客户端生命周期，不写 settings.yaml——上游
    // 同「without changing Host settings」）
    let timing_now = app.chat.read_with(cx, |c, _| c.collapse_timing);
    let t_collapse = this.clone();
    let collapse = segmented(
        "set-collapse",
        &[
            ("回答结束后", timing_now == dsh_gpui::CollapseTiming::Completion, true),
            ("下次有新消息时", timing_now == dsh_gpui::CollapseTiming::NextInput, true),
        ],
        cx,
        move |i, _, _, cx| {
            let timing = if i == 0 {
                dsh_gpui::CollapseTiming::Completion
            } else {
                dsh_gpui::CollapseTiming::NextInput
            };
            t_collapse.update(cx, |v, cx| {
                v.chat.update(cx, |c, _| c.collapse_timing = timing);
                cx.notify();
            });
        },
    );

    div()
        .v_flex()
        .pt_2()
        .child(
            div()
                .text_size(px(16.0))
                .line_height(px(24.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(tk.text)
                .child("通用设置"),
        )
        .child(
            div()
                .mt_1()
                .text_size(px(theme::FONT_CAPTION))
                .line_height(px(theme::FONT_CAPTION_LEADING))
                .text_color(tk.text_3)
                .child("设置保存在本地配置文件中，立即生效。"),
        )
    // web 通用页顺序：Agent 预设 → 权限 → 语言 → 外观 → Enter 行为
        .child(settings_row(
            "Agent 预设",
            "对此后新建的会话生效。运行中的会话保持它开始时的预设。",
            preset_chip(app, &this, cx),
            false,
        ))
        .child(settings_row(
            "权限",
            "选择新会话的默认权限模式",
            permission,
            false,
        ))
        .child(settings_row("语言", "界面语言", language, false))
        .child(settings_row("外观", "选择应用的外观主题", appearance, false))
        .child(settings_row(
            "繁忙时 Enter 键行为",
            "仅在智能体运行时生效；Shift+Enter 始终换行",
            enter,
            false,
        ))
        .child(settings_row("对话视图", "已完成轮次的过程折叠显示", transcript, false))
        .child(settings_row(
            "工作步骤收起时机",
            "选择何时自动收起工作步骤",
            collapse,
            true,
        ))
        // DeepSeek 搜索设置卡（上游 web-search-deepseek 设置卡：开关/key/
        // base URL/count；保存后重启生效——工具在启动时注册）
        .child(settings_row(
            "DeepSeek 搜索",
            "启用后注册 web_search 工具（key 留空用 DEEPSEEK_API_KEY；保存后重启生效）",
            web_search_switch,
            false,
        ))
        .when(app.settings.web_search.enabled, |page| {
            page.child(settings_row(
                "搜索 API key",
                "留空时回退 DEEPSEEK_API_KEY 凭据",
                web_search_key_input,
                false,
            ))
            .child(settings_row(
                "搜索端点",
                "留空用官方默认端点",
                web_search_base_url_input,
                false,
            ))
            .child(settings_row(
                "单请求搜索上限",
                "1-50，默认 10",
                web_search_count_input,
                false,
            ))
            .child(settings_row(
                "",
                "",
                web_search_save_button,
                true,
            ))
        })
}

/// select 形态的选项 chip（web InputBar `.select`：h28、R8、pad(0,4,0,8)、
/// 13/20/500 二级字、右侧 12px chevron、透明底 hover 铺底、字色不变）。当前
/// 版本对应系统只有单一模式，chip 为静态展示。官方 `Button` 承担 hover / 焦点环。
fn select_chip(id: &'static str, label: &'static str, cx: &App) -> Button {
    use dsh_gpui::ui_metrics as m;
    let tk = theme::t();
    Button::new(id)
        .custom(kit::quiet(cx, tk.text_2))
        .h(px(m::SELECT_CHIP_H_PX))
        .flex_none()
        .pl(px(m::SELECT_CHIP_PAD_L_PX))
        .pr(px(m::SELECT_CHIP_PAD_R_PX))
        .rounded(px(m::SELECT_CHIP_RADIUS_PX))
        .cursor_pointer()
        // chevron 贴右 4：文字与图标包成一个子元素，间距 4
        .child(
            div()
                .flex()
                .items_center()
                .flex_none()
                .gap(px(m::SELECT_CHIP_GAP_PX))
                .child(
                    kit::label(label, m::SELECT_CHIP_FONT_PX, m::SELECT_CHIP_LEADING_PX)
                        .font_weight(FontWeight::MEDIUM),
                )
                .child(
                    Icon::new(IconName::ChevronDown)
                        .size(px(m::SELECT_CHIP_CHEVRON_PX))
                        .text_color(tk.caption),
                ),
        )
}

/// 通用页的 Agent 预设 chip：显示当前默认预设名，点击跳预设页选择。
fn preset_chip(app: &AppView, this: &Entity<AppView>, cx: &App) -> Button {
    let label = dsh_gpui::agent_presets::preset_by_id(&app.settings.agent_preset)
        .map(|p| p.name)
        .unwrap_or("标准模式");
    let t = this.clone();
    select_chip("set-preset", label, cx).on_click(move |_, _, cx| {
        t.update(cx, |v, cx| {
            v.settings_tab = crate::SettingsTab::Presets;
            cx.notify();
        });
    })
}

/// 模型页（web ModelsSection）：标题/说明 + 已配置提供方 rowCard 列表 +
/// addBlock（两枚虚线按钮 / adopt 卡 / declare 卡）。
fn models_page(app: &AppView, this: &Entity<AppView>, cx: &App) -> Div {

    // --- 已配置提供方：DeepSeek rowCard + 自定义 rowCards ---
    let deepseek_row = provider_row(
        app,
        this,
        "deepseek",
        "DeepSeek",
        false, // 自定义 tag
        app.llm_configured,
        Some(()), // 可编辑，不可删除（内置路由）
        cx,
    );

    let custom_rows: Vec<Div> = app
        .settings
        .providers
        .iter()
        .map(|p| {
            // web：只有 hand-declared（目录外）的 route 才打「自定义」tag；
            // 「添加提供方」采用的目录 route 不算自定义。
            let custom = !PROVIDER_CATALOG.iter().any(|e| e.id == p.id);
            provider_row(
                app,
                this,
                &p.id,
                if p.name.is_empty() { &p.id } else { &p.name },
                custom,
                !p.api_key.is_empty(),
                None, // 可编辑 + 可删除
                cx,
            )
        })
        .collect();

    // --- addBlock ---
    let add_block = match app.adding {
        AddingMode::Adopt => adopt_card(app, this, cx),
        AddingMode::Declare => declare_card(app, this, cx),
        AddingMode::None => {
            let t1 = this.clone();
            let t2 = this.clone();
            div()
                .flex()
                .flex_wrap()
                .gap(px(10.0))
                .child(add_button("set-add-known", "添加提供方", cx, move |_, _, cx| {
                    t1.update(cx, |v, cx| {
                        let focus = dsh_gpui::provider_cards::focus_after_add(&form_focus(v));
                        v.editing_provider = focus.editing;
                        v.adding = AddingMode::Adopt;
                        cx.notify();
                    });
                }))
                .child(add_button("set-add-custom", "添加自定义提供方", cx, move |_, _, cx| {
                    t2.update(cx, |v, cx| {
                        let focus = dsh_gpui::provider_cards::focus_after_add(&form_focus(v));
                        v.editing_provider = focus.editing;
                        v.adding = AddingMode::Declare;
                        cx.notify();
                    });
                }))
        }
    };
    // 上游 `.section { gap: 12px }` + `.rows { margin: 12px 0 0; gap: 8px }`：
    // 外壳 gap 12、说明块与首卡 12、卡之间 8（原实现 pt_2/gap_3 = 8/12，
    // 两处都错位）。添加卡是 `</ul>` 之后的兄弟节点，不是行卡，故单独落
    // 在 gap 12 的外壳层。
    div()
        .v_flex()
        .pt_2()
        .gap(px(dsh_gpui::ui_metrics::SETTINGS_SECTION_GAP_PX))
        .child(page_title("模型"))
        .child(page_intro("填入各提供方的 API 密钥即可使用其模型。"))
        .child(
            div()
                .v_flex()
                .gap(px(dsh_gpui::ui_metrics::PROVIDER_ROWS_GAP_PX))
                .child(deepseek_row)
                .children(custom_rows),
        )
        .child(add_block)
}

/// 页标题 / 说明（web .title 16/24 wt500、.intro 14/22 tertiary）。
fn page_title(text: &str) -> Div {
    let tk = theme::t();
    div()
        .text_size(px(16.0))
        .line_height(px(24.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(tk.text)
        .child(text.to_string())
}

fn page_intro(text: &str) -> Div {
    let tk = theme::t();
    div()
        .text_size(px(theme::FONT_ROW))
        .line_height(px(22.0))
        .text_color(tk.text_3)
        .child(text.to_string())
}

/// 插件页：内置插件清单 + 开关（上游 OPTIONAL_BUNDLES 的管理面；
/// 外部 npm/pnpm 包安装与 Discover 市场依赖 JS 运行时，面外——backlog）。
fn plugins_page(app: &AppView, this: &Entity<AppView>) -> Div {
    use dsh_gpui::ui_metrics::*;
    let tk = theme::t();
    let plugins = dsh_plugin::OFFICIAL_PLUGINS;
    let mut rows = div().v_flex().mt(px(12.0));
    for (i, p) in plugins.iter().enumerate() {
        let on = app.settings.plugins_enabled.iter().any(|e| e == p.id);
        let t = this.clone();
        let pid: &'static str = p.id;
        let switch = gpui_component::switch::Switch::new(SharedString::from(format!(
            "plugin-switch-{}",
            p.id
        )))
        .checked(on)
        .on_change(move |checked: &bool, _w, cx| {
            t.update(cx, |v, cx| v.set_plugin_enabled(pid, *checked, cx));
        });
        // 名称行 + Experimental 徽标（上游实验包标记）
        let mut name_row = div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .child(
                div()
                    .text_size(px(FIELD_LABEL_FONT_PX))
                    .line_height(px(FIELD_LABEL_LEADING_PX))
                    .text_color(tk.text)
                    .child(p.name),
            );
        if p.experimental {
            name_row = name_row.child(
                div()
                    .h(px(18.0))
                    .px(px(6.0))
                    .flex()
                    .items_center()
                    .rounded(px(4.0))
                    .bg(tk.layer1)
                    .text_size(px(theme::FONT_CAPTION))
                    .line_height(px(theme::FONT_CAPTION_LEADING))
                    .text_color(tk.text_3)
                    .child("实验性"),
            );
        }
        let last = i + 1 == plugins.len();
        let mut row = div()
            .w_full()
            .flex()
            .items_center()
            .gap(px(16.0))
            .py(px(FIELD_PAD_Y_PX))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .v_flex()
                    .gap(px(FIELD_GAP_PX))
                    .child(name_row)
                    .child(
                        div()
                            .text_size(px(FIELD_HELP_FONT_PX))
                            .line_height(px(FIELD_HELP_LEADING_PX))
                            .text_color(tk.text_3)
                            .child(p.description),
                    ),
            )
            .child(switch);
        if !last {
            // `.field + .field { border-top: 0.5px }`——画在上边缘
            row = row.border_t(px(FIELD_RULE_PX)).border_color(tk.border_l2);
        }
        rows = rows.child(row);
    }
    div()
        .w_full()
        .v_flex()
        .child(page_title("插件"))
        .child(page_intro(
            "内置插件随应用发行、默认关闭；开关对新提问即时生效，用户改名的会话标题不会被自动改写。外部插件安装与插件市场暂未支持。",
        ))
        .child(rows)
}

/// Agent 预设页：四张内置预设卡（上游 ui-agent-preset 设置页；卡片文案
/// 与徽标逐字）。点击卡片 = 设为用户默认（新会话解析，运行中会话保持）。
/// 卡片脚注「模式说明/如何使用」与「自定义 · 让 Agent 帮我创建预设模式」
/// 依赖文档路由与创造模式（技能/插件运行时）——面外登记 backlog #104。
fn presets_page(app: &AppView, this: &Entity<AppView>) -> Div {
    let tk = theme::t();
    let mut grid = div().flex().flex_wrap().gap(px(12.0)).mt(px(12.0));
    for p in dsh_gpui::agent_presets::PRESETS {
        let selected = app.settings.agent_preset == p.id;
        let t = this.clone();
        let pid = p.id;
        // 头行：名称 + 徽标（左）· 右下角 monospace id（上游卡片角标在
        // 描述对侧的右上角；这里按截图放右上）
        let head = div()
            .w_full()
            .flex()
            .items_start()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_size(px(16.0))
                            .line_height(px(24.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(tk.text)
                            .child(p.name),
                    )
                    .child(
                        kit::chip(tk.layer1, tk.text_2)
                            .flex_none()
                            .h(px(20.0))
                            .px(px(6.0))
                            .py_0()
                            .rounded(px(6.0))
                            .child(kit::label(p.badge, theme::FONT_CAPTION, theme::FONT_CAPTION_LEADING)),
                    ),
            )
            .child(
                div()
                    .ml_auto()
                    .text_size(px(theme::FONT_CAPTION))
                    .line_height(px(theme::FONT_CAPTION_LEADING))
                    .text_color(tk.text_3)
                    .child(p.corner),
            );
        let card = div()
            .id(SharedString::from(format!("preset-card-{}", p.id)))
            .w(px(272.0))
            .min_h(px(140.0))
            .v_flex()
            .gap(px(6.0))
            .p(px(14.0))
            .rounded(px(12.0))
            .border_1()
            .border_color(if selected { tk.border_l1 } else { tk.border_l2 })
            .when(selected, |d| d.bg(tk.layer1))
            .cursor_pointer()
            .hover(|s| s.bg(tk.hover))
            .on_click(move |_, _, cx| {
                t.update(cx, |v, cx| v.set_default_agent_preset(pid, cx));
            })
            .child(head)
            .child(
                div()
                    .text_size(px(theme::FONT_ROW))
                    .line_height(px(22.0))
                    .text_color(tk.text_2)
                    .child(p.description),
            )
            // 偏差如实标注（backlog #104 / 路线图 B1）：PTC 执行器未接线前，
            // 该模式的实际工具面与标准模式相同——不让卡片诈称已有能力。
            .when(p.id == "ptc", |d| {
                d.child(
                    div()
                        .text_size(px(theme::FONT_CAPTION))
                        .line_height(px(theme::FONT_CAPTION_LEADING))
                        .text_color(tk.text_3)
                        .child("本构建暂以标准执行器运行；PTC 执行器随 B1（Node 运行时）接入。"),
                )
            });
        grid = grid.child(card);
    }
    div()
        .w_full()
        .v_flex()
        .child(page_title("Agent 预设"))
        .child(page_intro(
            "选择 Agent 的工具和工作方法。日常任务用「标准模式」，扩展 DSH 的能力用「创造模式」。",
        ))
        .child(grid)
        .child(
            div()
                .mt(px(16.0))
                .text_size(px(theme::FONT_CAPTION))
                .line_height(px(theme::FONT_CAPTION_LEADING))
                .text_color(tk.text_3)
                .child("自定义预设（让 Agent 帮你创建预设模式）依赖创造模式，暂未支持。"),
        )
}

/// 当前提供方表单焦点（行编辑 + 添加卡），喂给 `provider_cards` 的纯函数。
fn form_focus(app: &AppView) -> dsh_gpui::provider_cards::ProviderFormFocus {
    dsh_gpui::provider_cards::ProviderFormFocus {
        editing: app.editing_provider.clone(),
        add_open: !matches!(app.adding, AddingMode::None),
    }
}

/// 已配置提供方行卡（web .rowCard：l2 描边 r12 pad 12/14 gap 12）。
/// `deletable`=None 表示内置路由（DeepSeek）只可编辑。
#[allow(clippy::too_many_arguments)]
fn provider_row(
    app: &AppView,
    this: &Entity<AppView>,
    id: &str,
    name: &str,
    custom: bool,
    has_key: bool,
    _builtin: Option<()>,
    cx: &App,
) -> Div {
    let tk = theme::t();
    let is_deepseek = id == "deepseek";
    let _active = app.active_provider == id;
    let editing = app.editing_provider.as_deref() == Some(id);

    // 行头：凭据点 + 名称 + route 标注 + 自定义 tag + 操作
    let t_edit = this.clone();
    let edit_id = id.to_string();
    let mut head = div()
        .flex()
        .items_center()
        .gap(px(10.0))
        .child(
            // web 顺序：名称 → [route 标注] → [自定义 tag] → 凭据点
            div()
                .text_size(px(theme::FONT_ROW))
                .line_height(px(22.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(tk.text)
                .child(name.to_string()),
        );
    if name != id {
        head = head.child(
            div()
                .text_size(px(theme::FONT_CAPTION))
                .line_height(px(theme::FONT_CAPTION_LEADING))
                .text_color(tk.text_3)
                .child(id.to_string()),
        );
    }
    if custom {
        head = head.child(
            // 「自定义」tag（web .rowTag：11/16、0.5px l3 描边、透明底、r4、pad 1/6）
            kit::chip_outlined(gpui::transparent_black(), tk.text_2, tk.border_l3)
                .flex_none()
                .px(px(6.0))
                .py(px(1.0))
                .rounded(px(4.0))
                .child(kit::label("自定义", 11.0, 16.0)),
        );
    }
    head = head.child(
        // 凭据点（web .credentialDot：8px 圆，绿=已配置 红=缺失）
        div()
            .size(px(8.0))
            .rounded_full()
            .flex_none()
            .bg(if has_key { tk.green } else { tk.error }),
    );
    // web 的 rowCard 只有 编辑/删除，没有启用动作（当前模型由
    // composer 的模型选择器管理，不是行卡职责）。行操作是 `Button.sm`
    // 紧凑档，`rowActions` 自带右对齐与 4px 间距（行头 gap 10 不参与）。
    let mut actions = div()
        .flex()
        .items_center()
        .gap(px(dsh_gpui::ui_metrics::PROVIDER_ROW_ACTIONS_GAP_PX))
        .ml_auto()
        .child(compact_action_button(
            SharedString::from(format!("prov-edit-{id}")),
            "编辑",
            false,
            cx,
            move |_, window, cx| {
                let id = edit_id.clone();
                t_edit.update(cx, |v, cx| {
                    let focus = dsh_gpui::provider_cards::focus_after_edit(&form_focus(v), &id);
                    if focus.editing.is_some() {
                        // 统一开卡入口：置目标 + 全部预填（密钥留空/名称/地址/
                        // 首行容量/推理档）+ 按当前模型行重建行输入池
                        v.edit_begin(&id, window, cx);
                    } else {
                        v.editing_provider = None;
                    }
                    cx.notify();
                });
            },
        ));
    if !is_deepseek {
        let t_del = this.clone();
        let del_id = id.to_string();
        actions = actions.child(compact_action_button(
            SharedString::from(format!("prov-del-{id}")),
            "删除",
            true,
            cx,
            move |_, _, cx| {
                let id = del_id.clone();
                t_del.update(cx, |v, cx| {
                    v.confirm_delete = Some(id);
                    cx.notify();
                });
            },
        ));
    }
    head = head.child(actions);

    let mut card = div()
        .v_flex()
        .gap(px(dsh_gpui::ui_metrics::PROVIDER_ROW_GAP_PX))
        // web ModelsSection .rowCard（alpha.4）：`--dsw-radius-xl` = R20、
        // 0.5px 发丝 l4、pad(12,14)、gap 12（曾写 R16）
        .rounded(px(dsh_gpui::ui_metrics::PROVIDER_ROW_RADIUS_PX))
        .border(px(0.5))
        .border_color(tk.border_l4)
        .px(px(dsh_gpui::ui_metrics::PROVIDER_ROW_PAD_X_PX))
        .py(px(dsh_gpui::ui_metrics::PROVIDER_ROW_PAD_Y_PX))
        .child(head);

    // 展开的编辑卡（web rowCard 内嵌 ProviderEditor）
    if editing {
        card = card.child(edit_card(app, this, id, name, cx));
    }
    card
}

/// DeepSeek 内置目录的模型（上游 llm-deepseek DEFAULT_MODELS，0.1.5-rc.2：
/// V41 Flash 首项默认）。
const DEEPSEEK_MODELS: [&str; 4] = [
    "deepseek-flash",
    "deepseek-v4-flash",
    "deepseek-v4-pro",
    "deepseek-v4-flash-vision-exp",
];

/// 编辑卡（web ProviderEditor：密钥 → 「模型」折叠节 → 「高级设置」折叠节 →
/// 保存/取消）。模型目录是独立的一节、排在「高级设置」之前，两节各自开合
/// （旧实现把它塞在「自定义设置」的折叠体里）。DeepSeek 走内置目录（只读行）；
/// 其余提供方是可编辑的模型行 + 「获取可用模型」。
fn edit_card(app: &AppView, this: &Entity<AppView>, id: &str, name: &str, cx: &App) -> Div {
    use dsh_gpui::ui_metrics as m;
    let tk = theme::t();
    let t_save = this.clone();
    let deepseek = id == "deepseek";
    // 目录外的手写声明提供方：没有可继承的目录，模型表恒为「已自定义」
    let declared = !deepseek && PROVIDER_CATALOG.iter().all(|e| e.id != id);

    // 「模型」节的状态（web `status`）：用户层已接管模型表 → 「已自定义」+
    // 下划线文字钮「恢复默认」。
    let models_status = (!deepseek && app.edit_models_customized).then(|| {
        let t_reset = this.clone();
        div()
            .flex()
            .items_center()
            .gap(px(m::SETTINGS_FOLD_HEAD_GAP_PX))
            .child(fold_meta("已自定义"))
            .child(text_action("edit-models-reset", "恢复默认", cx, move |_, window, cx| {
                t_reset.update(cx, |v, cx| v.edit_reset_models(window, cx));
            }))
    });
    // 节头的动作结果（web `notice`）：探测失败行，折叠时照样可见。
    let models_notice = app
        .fetch_error
        .clone()
        .filter(|(t, _)| matches!(t, FetchTarget::Edit(owner) if owner == id))
        .map(|(_, message)| fetch_error_line(&message));

    let mut models_body = div().v_flex().gap(px(m::SETTINGS_FOLD_GAP_PX));
    if deepseek {
        let mut rows = div().v_flex().gap(px(m::MODEL_LIST_GAP_PX));
        for model in DEEPSEEK_MODELS {
            rows = rows.child(deepseek_model_row(model));
        }
        models_body = models_body.child(rows);
    } else {
        if app.edit_model_rows.is_empty() {
            // 目录内置却没有默认模型的提供方：空表就是继承态。web 这里是
            // `modelsInherited`（「正在使用内置目录的全部模型」）——本仓没有
            // pi-ai 那份完整目录，照实说下一步。
            if !declared {
                models_body = models_body.child(model_empty(
                    "该提供方未内置默认模型：在「高级设置」里填写 API 地址后「获取可用模型」，或手动添加。",
                ));
            }
        } else {
            let mut rows = div().v_flex().gap(px(m::MODEL_LIST_GAP_PX));
            for (ix, row) in app.edit_model_rows.iter().enumerate() {
                rows = rows.child(model_row(app, this, ModelRowScope::Edit, ix, row, cx));
            }
            models_body = models_body.child(rows);
        }
        let t_add = this.clone();
        models_body = models_body.child(add_model_button("edit-row-add", cx, move |_, window, cx| {
            t_add.update(cx, |v, cx| v.model_row_add(ModelRowScope::Edit, window, cx));
        }));
    }

    // 「高级设置」的本体。web 只对手写声明的路由给「显示名称 / API 协议」
    // （目录路由的名字与协议来自目录条目）；本仓采用目录项时一律写
    // openai-completions、目录名是英文，两字段对所有非 DeepSeek 提供方都留着。
    let advanced_body = div()
        .v_flex()
        .gap(px(m::SETTINGS_FOLD_GAP_PX))
        .when(!deepseek, |d| {
            d.child(field("显示名称", Input::new(&app.edit_name_input).w_full()))
        })
        .child(field("API 地址", Input::new(&app.edit_base).w_full()))
        .when(!deepseek, |d| {
            let t_item = this.clone();
            d.child(field(
                "API 协议",
                protocol_dropdown("edit-protocol", app.edit_protocol, cx, move |wire, cx| {
                    t_item.update(cx, |v, cx| v.edit_pick_protocol(wire, cx));
                }),
            ))
        });

    div()
        .v_flex()
        .gap(px(14.0))
        .rounded(px(12.0))
        .bg(tk.surface_2)
        .px(px(16.0))
        .py(px(14.0))
        // editorHeader：标题 + route 标注
        .child(
            div()
                .flex()
                .items_baseline()
                .gap_2()
                .child(
                    div()
                        .text_size(px(theme::FONT_ROW))
                        .line_height(px(22.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(tk.text)
                        .child(name.to_string()),
                )
                .child(
                    div()
                        .text_size(px(theme::FONT_CAPTION))
                        .line_height(px(theme::FONT_CAPTION_LEADING))
                        .text_color(tk.text_3)
                        .child(id.to_string()),
                ),
        )
        .child(
            field(
                "API 密钥",
                div()
                    .when(deepseek && app.env_key_locked, |d| {
                        d.child(
                            div()
                                .w_full()
                                .h(px(32.0))
                                .flex()
                                .items_center()
                                .px(px(10.0))
                                .rounded(px(8.0))
                                .border(px(0.5))
                                .border_color(tk.border_l4)
                                .bg(tk.layer1)
                                .text_size(px(theme::FONT_ROW))
                                .line_height(px(22.0))
                                .text_color(tk.text_3)
                                .child("由启动环境提供（只读）"),
                        )
                    })
                    .when(!deepseek || !app.env_key_locked, |d| {
                        d.child(Input::new(&app.edit_key).w_full())
                    })
                    // 提示是 `.field` 的一部分（输入框 ↔ 提示 gap 6），不是卡级的
                    // 兄弟节点（那样会隔 14）。
                    .child(hint("留空使用已保存凭据；输入新值可替换。")),
            ),
        )
        .child(fold_section(
            "edit-models",
            "模型",
            app.edit_models_open,
            true,
            models_status,
            (!deepseek).then(|| fetch_button(
                app,
                this,
                &FetchTarget::Edit(id.to_string()),
                cx,
            )),
            models_notice,
            models_body,
            cx,
            {
                let t = this.clone();
                move |cx: &mut App| {
                    t.update(cx, |v, cx| {
                        v.edit_models_open = !v.edit_models_open;
                        cx.notify();
                    });
                }
            },
        ))
        .child(disclosure(
            "edit-customized",
            "高级设置",
            app.edit_customized_open,
            advanced_body,
            cx,
            {
                let t = this.clone();
                move |cx: &mut App| {
                    t.update(cx, |v, cx| {
                        v.edit_customized_open = !v.edit_customized_open;
                        cx.notify();
                    });
                }
            },
        ))
        .child(
            // editorActions：取消 + 保存
            div()
                .flex()
                .justify_end()
                .gap_2()
                .child({
                    let t = this.clone();
                    action_button("edit-cancel", "取消", false, cx, move |_, _, cx| {
                        t.update(cx, |v, cx| {
                            v.editing_provider = None;
                            cx.notify();
                        });
                    })
                })
                .child(action_button("edit-save", "保存", true, cx, move |_, _, cx| {
                    t_save.update(cx, |v, cx| {
                        v.save_edit(cx);
                        cx.notify();
                    });
                })),
        )
}

/// DeepSeek 内置目录的一行：与可编辑行同一种折叠形态（同网格、同内距），只有
/// 摘要——ID 与目录兜底的容量读数。没有「模型选项 / 删除」：本仓的 DeepSeek
/// 模型表是内置常量，编辑没有落点（原先的容量 chip 能点开输入、点「保存」
/// 却什么也不写——`settings.providers` 里没有 deepseek 条目）。
fn deepseek_model_row(model: &str) -> Div {
    use dsh_gpui::ui_metrics as m;
    let tk = theme::t();
    let capacity = dsh_gpui::capacity::resolve_capacity("", "deepseek", model)
        .map(dsh_gpui::capacity::format_capacity)
        .unwrap_or_else(|| "未声明".to_string());
    div()
        .flex()
        .items_center()
        .gap(px(m::MODEL_ENTRY_GAP_PX))
        .rounded(px(m::MODEL_ENTRY_RADIUS_PX))
        .border(px(0.5))
        .border_color(tk.border_l4)
        .pl(px(m::MODEL_ENTRY_PAD_LEFT_PX))
        .pr(px(m::MODEL_ENTRY_PAD_RIGHT_PX))
        .py(px(m::MODEL_ENTRY_PAD_TOP_PX))
        .child(
            div()
                .flex()
                .items_center()
                .flex_1()
                .min_w_0()
                .min_h(px(m::MODEL_SUMMARY_MIN_H_PX))
                .pl(px(m::MODEL_SUMMARY_PAD_LEFT_PX))
                .gap(px(m::MODEL_SUMMARY_GAP_PX))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_size(px(m::MODEL_SUMMARY_ID_FONT_PX))
                        .line_height(px(m::MODEL_SUMMARY_ID_LEADING_PX))
                        .text_color(tk.text)
                        .child(model.to_string()),
                )
                .child(
                    div()
                        .flex_none()
                        .text_size(px(m::MODEL_SUMMARY_NAME_FONT_PX))
                        .line_height(px(m::MODEL_SUMMARY_NAME_LEADING_PX))
                        .text_color(tk.text_2)
                        .child(capacity),
                ),
        )
}

/// 「添加提供方」卡（web addCard = 提供方选择 + ProviderEditor hideTitle：
/// 密钥 → 「模型」节 → 「高级设置」节 → 保存/取消）。
fn adopt_card(app: &AppView, this: &Entity<AppView>, cx: &App) -> Div {
    let tk = theme::t();
    let t_save = this.clone();
    let t_cancel = this.clone();

    // 目录里未被 adopt 的提供方（DeepSeek 已内置）
    let candidates: Vec<usize> = (0..PROVIDER_CATALOG.len())
        .filter(|i| !app.settings.providers.iter().any(|p| p.id == PROVIDER_CATALOG[*i].id))
        .collect();
    let pick = candidates.iter().position(|i| *i == app.adopt_pick).map(|p| candidates[p]).unwrap_or(0);
    let entry = &PROVIDER_CATALOG[pick];
    // 目录项没有内置默认模型时（多数项 model 为空）如实说明下一步——原先照拼
    // 「正在使用适配器默认模型（）」，括号里是空的
    let adopt_models_hint: String = if entry.model.is_empty() {
        "该提供方未内置默认模型：保存后在其编辑卡里填写 API 地址，再「获取可用模型」或手动添加".to_string()
    } else {
        format!("正在使用适配器默认模型（{}）", entry.model)
    };

    // 提供方选择（web `<select class="input selectInput">`：240px、h32、r8、l2 描边、
    // layer-1 底、14/22、右侧 12px chevron #81858C）。触发器与选项列表走官方
    // Button.dropdown_menu + PopupMenu；web 这里是原生 select，没有卡规格，沿用
    // 本仓既有的下拉卡（kit::MenuRow::Hero 行 + 宽 240 / 最高 320）
    let t_pick = this.clone();
    let entry_name = entry.name;
    let chooser = Button::new("adopt-select")
        .custom(kit::select_field(cx, tk.text, tk.border_l4))
        .w(px(240.0))
        .h(px(32.0))
        .pl(px(10.0))
        .pr(px(12.0))
        .rounded(px(8.0))
        // web Input 原语（alpha.4）：0.5px，色阶 l2→l4
        .border(px(0.5))
        .border_color(tk.border_l4)
        .bg(tk.layer1)
        .cursor_pointer()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_size(px(theme::FONT_ROW))
                .line_height(px(22.0))
                .child(entry_name),
        )
        .child(Icon::new(IconName::ChevronDown).size(px(12.0)).text_color(tk.caption))
        .dropdown_menu({
            let candidates = candidates.clone();
            move |menu, _, _| {
                let mut menu = kit::menu_sized(
                    kit::MenuRow::Hero.menu(menu).check_side(Side::Right),
                    240.0,
                    240.0,
                    Some(320.0),
                );
                for idx in &candidates {
                    let t_pick = t_pick.clone();
                    let idx = *idx;
                    menu = menu.item(
                        PopupMenuItem::new(PROVIDER_CATALOG[idx].name)
                            .checked(idx == pick)
                            .on_click(move |_, _, cx| {
                                t_pick.update(cx, |v, cx| {
                                    v.adopt_pick = idx;
                                    cx.notify();
                                });
                            }),
                    );
                }
                menu
            }
        });

    div()
        .relative()
        .v_flex()
        .gap(px(14.0))
        .rounded(px(12.0))
        .bg(tk.surface_2)
        .px(px(16.0))
        .py(px(14.0))
        .child(field("提供方", chooser))
        .child(field("API 密钥", Input::new(&app.adopt_key).w_full()))
        // 「模型」节：这时的模型表就是目录默认，保存前不可改（web 的添加卡能
        // 直接挑行——本仓待补，backlog #167）。web 对目录内置路由显示
        // `modelsInherited`（「正在使用内置目录的全部模型」）；本仓没有 pi-ai
        // 那份完整目录，照实说当前用的是哪一个 / 下一步是什么。只有一段说明、
        // 无可收起的内容，标题走不可折叠的 `.foldTitle`。
        .child(fold_section(
            "adopt-models",
            "模型",
            true,
            false,
            None,
            None,
            None,
            div()
                .v_flex()
                .gap(px(dsh_gpui::ui_metrics::SETTINGS_FOLD_GAP_PX))
                .child(model_empty(adopt_models_hint.as_str())),
            cx,
            |_| {},
        ))
        .child(disclosure(
            "adopt-customized",
            "高级设置",
            app.adopt_customized_open,
            div()
                .v_flex()
                .gap(px(dsh_gpui::ui_metrics::SETTINGS_FOLD_GAP_PX))
                .child(field("API 地址", Input::new(&app.adopt_base).w_full())),
            cx,
            {
                let t = this.clone();
                move |cx: &mut App| {
                    t.update(cx, |v, cx| {
                        v.adopt_customized_open = !v.adopt_customized_open;
                        cx.notify();
                    });
                }
            },
        ))
        .child(
            div()
                .flex()
                .justify_end()
                .gap_2()
                .child(action_button("adopt-cancel", "取消", false, cx, move |_, _, cx| {
                    t_cancel.update(cx, |v, cx| {
                        v.adding = AddingMode::None;
                        cx.notify();
                    });
                }))
                .child(action_button("adopt-save", "保存", true, cx, move |_, window, cx| {
                    let (key, base) = t_save.read_with(cx, |v, _| (v.adopt_key.clone(), v.adopt_base.clone()));
                    let outcome = t_save.update(cx, |v, cx| {
                        let r = v.adopt_provider(cx);
                        if r.is_ok() {
                            v.adding = AddingMode::None;
                        }
                        cx.notify();
                        r
                    });
                    if outcome.is_ok() {
                        key.update(cx, |s: &mut InputState, cx| s.set_value("", window, cx));
                        base.update(cx, |s: &mut InputState, cx| s.set_value("", window, cx));
                    }
                })),
        )
}

/// 「添加自定义提供方」卡（web CustomProviderCard：五个字段 + 「模型」节 +
/// 创建）。模型节不可折叠（创建必须有模型）：头行是静态标题 + 右对齐的
/// 「获取可用模型」，头下的说明行报缺模型与探测失败，本体是行 + 「添加模型」。
fn declare_card(app: &AppView, this: &Entity<AppView>, cx: &App) -> Div {
    let tk = theme::t();
    let t_create = this.clone();
    let t_cancel = this.clone();

    // route 校验提示（web：invalid/taken → error；否则 hint）
    let route_val = app.dc_route.read_with(cx, |s, _| s.value().trim().to_string());
    let route_msg = if !route_val.is_empty() && !valid_route_id(&route_val) {
        ("需以小写字母开头，之后可用小写字母、数字和短横线。", true)
    } else if app.settings.providers.iter().any(|p| p.id == route_val) || route_val == "deepseek" {
        ("已有提供商使用了这个 ID。", true)
    } else {
        ("以小写字母开头的标识，在请求中唯一标识该提供方，并用于派生凭据名。", false)
    };

    // 说明行（web `notice`）：上次创建因没有模型被拒且现在仍然没有 →
    // `customNeedsModels`；探测失败行。都没有时这一行不占位。
    let has_model = app
        .dc_model_rows
        .iter()
        .any(|r| r.id_in.read_with(cx, |s, _| !s.value().trim().is_empty()));
    let mut notices: Vec<Div> = Vec::new();
    if app.declare_models_missing && !has_model {
        notices.push(fetch_error_line("自定义模型 API 至少需要一个模型。"));
    }
    if let Some((_, message)) = app
        .fetch_error
        .clone()
        .filter(|(t, _)| matches!(t, FetchTarget::Declare))
    {
        notices.push(fetch_error_line(&message));
    }

    let mut models_body = div().v_flex().gap(px(dsh_gpui::ui_metrics::SETTINGS_FOLD_GAP_PX));
    if !app.dc_model_rows.is_empty() {
        let mut rows = div().v_flex().gap(px(dsh_gpui::ui_metrics::MODEL_LIST_GAP_PX));
        for (ix, row) in app.dc_model_rows.iter().enumerate() {
            rows = rows.child(model_row(app, this, ModelRowScope::Declare, ix, row, cx));
        }
        models_body = models_body.child(rows);
    }
    models_body = models_body.child(add_model_button("dc-add-model", cx, {
        let t_add = this.clone();
        move |_, window, cx| {
            t_add.update(cx, |v, cx| v.model_row_add(ModelRowScope::Declare, window, cx));
        }
    }));

    div()
        .v_flex()
        .gap(px(14.0))
        .rounded(px(12.0))
        .bg(tk.surface_2)
        .px(px(16.0))
        .py(px(14.0))
        // editorHeader
        .child(
            div()
                .flex()
                .items_baseline()
                .gap_2()
                .child(
                    div()
                        .text_size(px(theme::FONT_ROW))
                        .line_height(px(22.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(tk.text)
                        .child("自定义提供方"),
                ),
        )
        .child(field("Provider ID", Input::new(&app.dc_route).w_full()))
        .child(
            div()
                .text_size(px(theme::FONT_CAPTION))
                .line_height(px(theme::FONT_CAPTION_LEADING))
                .text_color(if route_msg.1 { tk.error } else { tk.text_3 })
                .child(route_msg.0),
        )
        .child(field("显示名称", Input::new(&app.dc_name).w_full()))
        .child(field("API 地址", Input::new(&app.dc_base).w_full()))
        // API 协议（web CustomProviderCard 创建时即可选；原先是恒 openai 的静态假字段）
        .child(field(
            "API 协议",
            protocol_dropdown("dc-protocol", app.dc_protocol, cx, {
                let t_dc = this.clone();
                move |wire, cx| t_dc.update(cx, |v, cx| v.declare_pick_protocol(wire, cx))
            }),
        ))
        .child(field("API 密钥", Input::new(&app.dc_key).w_full()))
        .child(fold_section(
            "dc-models",
            "模型",
            true,
            false,
            None,
            Some(fetch_button(app, this, &FetchTarget::Declare, cx)),
            (!notices.is_empty()).then(|| {
                div()
                    .v_flex()
                    .gap(px(dsh_gpui::ui_metrics::SETTINGS_FOLD_GAP_PX))
                    .children(notices)
            }),
            models_body,
            cx,
            |_| {},
        ))
        .when_some(app.declare_error.clone(), |d, e| {
            d.child(err_hint(&e))
        })
        .child(
            div()
                .flex()
                .justify_end()
                .gap_2()
                .child(action_button("declare-cancel", "取消", false, cx, move |_, window, cx| {
                    let ents = t_cancel.read_with(cx, |v, _| {
                        (v.dc_route.clone(), v.dc_name.clone(), v.dc_base.clone(), v.dc_key.clone())
                    });
                    t_cancel.update(cx, |v, cx| {
                        v.adding = AddingMode::None;
                        v.dc_model_rows.clear();
                        v.dc_row_open.clear();
                        v.declare_models_missing = false;
                        v.declare_error = None;
                        cx.notify();
                    });
                    let (a, b, c, d) = ents;
                    for ent in [a, b, c, d] {
                        ent.update(cx, |s: &mut InputState, cx| s.set_value("", window, cx));
                    }
                }))
                .child(action_button("declare-create", "创建提供方", true, cx, move |_, window, cx| {
                    // web `submit`：不满足时记下未满足的要求并逐处标出（不弹
                    // 卡级错误）——缺模型走模型节的说明行，其余仍由卡底给出。
                    let outcome = t_create.update(cx, |v, cx| {
                        v.declare_models_missing = v.declare_models(cx).is_empty();
                        match v.declare_provider(cx) {
                            Ok(()) => {
                                v.adding = AddingMode::None;
                                v.dc_model_rows.clear();
                                v.dc_row_open.clear();
                                v.declare_error = None;
                                v.declare_models_missing = false;
                                true
                            }
                            Err(e) => {
                                v.declare_error = (!e.is_empty()).then_some(e);
                                false
                            }
                        }
                    });
                    t_create.update(cx, |_, cx| cx.notify());
                    if outcome {
                        let ents = t_create.read_with(cx, |v, _| {
                            (v.dc_route.clone(), v.dc_name.clone(), v.dc_base.clone(), v.dc_key.clone())
                        });
                        let (a, b, c, d) = ents;
                        for ent in [a, b, c, d] {
                            ent.update(cx, |s: &mut InputState, cx| s.set_value("", window, cx));
                        }
                    }
                })),
        )
}
/// 字段行（web .field：label 12/18 wt500 secondary + 控件 gap6）。
fn field(label: &str, control: impl IntoElement) -> Div {
    let tk = theme::t();
    div()
        .v_flex()
        .gap(px(6.0))
        .child(
            div()
                .text_size(px(theme::FONT_CAPTION))
                .line_height(px(theme::FONT_CAPTION_LEADING))
                .font_weight(FontWeight::MEDIUM)
                .text_color(tk.text_2)
                .child(label.to_string()),
        )
        .child(control)
}

/// 12/18 tertiary 提示行（web .advancedHint）。
/// 表单行内错误提示（上游 `.error`：12/18、state-error）。
fn err_hint(text: &str) -> Div {
    div()
        .text_size(px(theme::FONT_CAPTION))
        .line_height(px(theme::FONT_CAPTION_LEADING))
        .text_color(theme::t().error)
        .child(text.to_string())
}

fn hint(text: &str) -> Div {
    let tk = theme::t();
    div()
        .text_size(px(theme::FONT_CAPTION))
        .line_height(px(theme::FONT_CAPTION_LEADING))
        .text_color(tk.text_3)
        .child(text.to_string())
}

/// API 协议字段（web ProviderEditor / CustomProviderCard 的 `<select class="input
/// selectInput">`：编辑卡与「添加自定义提供方」卡共用——四协议，值存 wire 标识；
/// 适配器未实现的两项标「适配器在建」并禁用，不放假选项）。触发器与菜单走官方
/// `Button.dropdown_menu` + `PopupMenu`（点外 / Esc / 键盘导航归官方）；web 是
/// 原生 select，没有卡规格，外观沿用本仓既有的字段行（`kit::MenuRow::Field`）。
fn protocol_dropdown(
    id: &'static str,
    current: &'static str,
    cx: &App,
    on_pick: impl Fn(&'static str, &mut App) + Clone + 'static,
) -> impl IntoElement {
    let tk = theme::t();
    Button::new(id)
        .custom(kit::outlined(cx, tk.text, tk.border_l4))
        .w_full()
        .h(px(32.0))
        .px(px(10.0))
        .rounded(px(8.0))
        .border(px(0.5))
        .border_color(tk.border_l4)
        .bg(tk.layer1)
        .cursor_pointer()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_size(px(theme::FONT_ROW))
                .line_height(px(22.0))
                .child(crate::protocol_label(current)),
        )
        .child(Icon::new(IconName::ChevronDown).size(px(12.0)).text_color(tk.text_3))
        .dropdown_menu(move |menu, _, _| {
            let entries: &[(&'static str, &'static str, bool)] = &[
                ("openai-completions", "OpenAI Chat Completions", true),
                ("openai-responses", "OpenAI Responses（适配器在建）", false),
                ("anthropic-messages", "Anthropic Messages", true),
                ("google-generative-ai", "Google Gemini（适配器在建）", false),
            ];
            let mut menu = kit::MenuRow::Field.menu(menu).check_side(Side::Right);
            for (wire, label, supported) in entries {
                let on_pick = on_pick.clone();
                menu = menu.item(
                    PopupMenuItem::new(*label)
                        .checked(current == *wire)
                        .disabled(!supported)
                        .on_click(move |_, _, cx| on_pick(wire, cx)),
                );
            }
            menu
        })
}

/// 折叠节（web `FoldSection`）：`.fold` 顶线 0.5px l2 + 上内距 12，头行 / 说明行 /
/// 本体之间 gap 12。头行 `.foldHead` 可换行、最小高 28：触发器 `.foldToggle` 是
/// 13/20/500 一级字的按钮——chevron 在标题**之后**、ml −4、pad(2,2,2,4)、gap 2、
/// R8、hover 铺底；标题之后可跟状态（`status`，如「已自定义」+「恢复默认」）与
/// 动作组（`actions`，gap 4、右对齐）。说明行 `notice` 在头行之下、折叠时照样
/// 可见——头行动作的结果报在那里。本体 `.foldBody` gap 12，折叠时不挂载
/// （`hidden`）。
///
/// 触发器走官方 `Button`（`aria-expanded`、焦点环、hover），开合归官方
/// `Collapsible`——不给 `motion_id`：web 没有展开动画，收起即卸载；草稿在各
/// `InputState` 实体里，不随本体卸载丢失。
///
/// `collapsible = false`：必须留在视野里的节（web 的 `collapsible: false`）——
/// 标题是静态的 `.foldTitle`，本体常开。
#[allow(clippy::too_many_arguments)]
fn fold_section(
    id: impl Into<ElementId>,
    title: &'static str,
    open: bool,
    collapsible: bool,
    status: Option<Div>,
    actions: Option<Button>,
    notice: Option<Div>,
    body: Div,
    cx: &App,
    on_toggle: impl Fn(&mut App) + 'static,
) -> Div {
    use dsh_gpui::ui_metrics as m;
    let tk = theme::t();
    let heading: AnyElement = if collapsible {
        Button::new(id)
            .custom(kit::quiet(cx, tk.text))
            .flex_none()
            .h(px(m::SETTINGS_FOLD_TOGGLE_H_PX))
            .ml(px(m::SETTINGS_FOLD_TOGGLE_MARGIN_LEFT_PX))
            .py(px(m::SETTINGS_FOLD_TOGGLE_PAD_Y_PX))
            .pl(px(m::SETTINGS_FOLD_TOGGLE_PAD_L_PX))
            .pr(px(m::SETTINGS_FOLD_TOGGLE_PAD_R_PX))
            .rounded(px(m::SETTINGS_FOLD_TOGGLE_RADIUS_PX))
            .cursor_pointer()
            .aria_expanded(open)
            .on_click(move |_, _, cx| on_toggle(cx))
            .child(
                div()
                    .flex()
                    .items_center()
                    .flex_none()
                    .gap(px(m::SETTINGS_FOLD_TOGGLE_GAP_PX))
                    .child(
                        kit::label(
                            title,
                            m::SETTINGS_FOLD_TOGGLE_FONT_PX,
                            m::SETTINGS_FOLD_TOGGLE_LEADING_PX,
                        )
                        .font_weight(FontWeight::MEDIUM),
                    )
                    .child(
                        Icon::new(if open { IconName::ChevronDown } else { IconName::ChevronRight })
                            .size(px(m::SETTINGS_FOLD_CHEVRON_PX))
                            .text_color(tk.text),
                    ),
            )
            .into_any_element()
    } else {
        div()
            .flex_none()
            .child(
                kit::label(
                    title,
                    m::SETTINGS_FOLD_TOGGLE_FONT_PX,
                    m::SETTINGS_FOLD_TOGGLE_LEADING_PX,
                )
                .font_weight(FontWeight::MEDIUM)
                .text_color(tk.text),
            )
            .into_any_element()
    };
    div()
        .flex_none()
        .pt(px(m::SETTINGS_FOLD_PAD_TOP_PX))
        .border_t(px(m::SETTINGS_FOLD_RULE_PX))
        .border_color(tk.border_l2)
        .child(
            Collapsible::new()
                .open(open || !collapsible)
                .gap(px(m::SETTINGS_FOLD_GAP_PX))
                .child(
                    // `.foldHead { gap: 4px 8px }`：换行时的行距 4 gpui 给不了，统一 8
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(m::SETTINGS_FOLD_HEAD_GAP_PX))
                        .min_h(px(m::SETTINGS_FOLD_HEAD_MIN_H_PX))
                        .child(heading)
                        .children(status)
                        .children(actions.map(|action| {
                            div()
                                .flex()
                                .items_center()
                                .flex_none()
                                .gap(px(m::SETTINGS_FOLD_ACTIONS_GAP_PX))
                                .ml_auto()
                                .child(action)
                        })),
                )
                .children(notice)
                .content(body),
        )
}

/// 只有标题与本体的折叠节（「高级设置」）。
fn disclosure(
    id: &'static str,
    label: &'static str,
    open: bool,
    body: Div,
    cx: &App,
    on_toggle: impl Fn(&mut App) + 'static,
) -> Div {
    fold_section(id, label, open, true, None, None, None, body, cx, on_toggle)
}

/// `.foldMeta`：节头里的状态文字，12/18 三级字。
fn fold_meta(text: impl Into<SharedString>) -> Div {
    use dsh_gpui::ui_metrics as m;
    div()
        .text_size(px(m::SETTINGS_FOLD_META_FONT_PX))
        .line_height(px(m::SETTINGS_FOLD_META_LEADING_PX))
        .text_color(theme::t().text_3)
        .child(text.into())
}

/// `.textAction`（「恢复默认」）：紧跟状态文字的下划线文字钮，读起来像那一行的
/// 一部分而不是第二枚按钮——pad 0 2、R-xs、透明底、二级字 12/18、下划线偏移 2，
/// hover 升一级字。官方 `Button` 承载焦点环与激活；盒高 = 行高 18（官方 Medium
/// 档的 32 须显式盖）。
fn text_action(
    id: &'static str,
    label: &'static str,
    cx: &App,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Button {
    use dsh_gpui::ui_metrics as m;
    let tk = theme::t();
    Button::new(id)
        .custom(
            ButtonCustomVariant::new(cx)
                .foreground(tk.text_2.into())
                .hover_foreground(tk.text.into())
                .hover(gpui::transparent_black())
                .active(gpui::transparent_black()),
        )
        .h(px(m::SETTINGS_TEXT_ACTION_H_PX))
        .px(px(m::SETTINGS_TEXT_ACTION_PAD_X_PX))
        .flex_none()
        .rounded(px(m::SETTINGS_TEXT_ACTION_RADIUS_PX))
        .cursor_pointer()
        .on_click(on_click)
        .child(
            kit::label(
                label,
                m::SETTINGS_TEXT_ACTION_FONT_PX,
                m::SETTINGS_TEXT_ACTION_LEADING_PX,
            )
            .underline(),
        )
}
/// h36 r12 动作按钮（web .primaryButton/.secondaryButton）——官方 `Button`
/// 承载 hover/active/焦点环/a11y，几何与色值钉 web 标尺（`kit.rs`）。
/// primary = 品牌填充（暗色主题为浅底深字的反转设计）。
fn action_button(
    id: impl Into<ElementId>,
    label: &'static str,
    primary: bool,
    cx: &App,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Button {
    use dsh_gpui::ui_metrics as m;
    let tk = theme::t();
    let variant = if primary {
        // web button-primary：fill=brand-primary，字=foreground 反色；hover 整体
        // 0.9 透明度 → 以 0.9 的底/字等价（页面底即 bg_base）
        kit::filled(cx, tk.bg_base.opacity(0.9), tk.text.opacity(0.9))
    } else {
        // web Button .outline（alpha.4）：0.5px，色阶 l2→l3
        kit::outlined(cx, tk.text, tk.border_l3)
    };
    Button::new(id)
        .custom(variant)
        .h(px(m::SETTINGS_BUTTON_MD_H_PX))
        .px(px(m::SETTINGS_BUTTON_MD_PAD_X_PX))
        // web Button 基座 `--dsw-radius-md` = R12（曾写 R18 胶囊）
        .rounded(px(m::SETTINGS_BUTTON_MD_RADIUS_PX))
        .cursor_pointer()
        .when(primary, |b| b.bg(tk.text))
        .when(!primary, |b| {
            b.bg(gpui::transparent_black())
                .border(px(0.5))
                .border_color(tk.border_l3)
        })
        .on_click(on_click)
        .child(kit::label(
            label,
            m::SETTINGS_BUTTON_MD_FONT_PX,
            m::SETTINGS_BUTTON_MD_LEADING_PX,
        ))
}

/// 一行模型（web `ModelRow`）：折叠 = 一行摘要（模型 ID + 显示名称），点摘要或
/// 「模型选项」钮换成字段；展开 = ID / 显示名称两个输入框 + 行尾「删除模型」，
/// 字段下是「模型选项」体（容量、输入类型、推理等级）。
///
/// 行是四列网格 `1fr 1fr 28 28`（gpui 没有 subgrid：行头用 flex，主区 `flex_1`
/// + 两枚定宽钮，展开体另起一行铺满）。拖拽手柄与排序随 #42① 另补——手柄是
/// 拖拽源的标记，没有拖拽就不画。
fn model_row(
    app: &AppView,
    this: &Entity<AppView>,
    scope: ModelRowScope,
    ix: usize,
    row: &EditModelRow,
    cx: &App,
) -> Stateful<Div> {
    use dsh_gpui::ui_metrics as m;
    let tk = theme::t();
    let open = app.model_rows_open(scope).contains(&ix);
    let dc = scope == ModelRowScope::Declare;
    let (prefix, position) = (if dc { "dc" } else { "edit" }, ix + 1);
    let id_text = row.id_in.read_with(cx, |s, _| s.value().trim().to_string());
    let name_text = row.name_in.read_with(cx, |s, _| s.value().trim().to_string());
    let hovered = !open && app.hover_model_row == Some((dc, ix));

    let t_toggle = this.clone();
    let t_hover = this.clone();

    // 折叠摘要（`.modelSummary`）：ID 14/22 一级字（未命名 → 三级字的「模型 ID」
    // 占位）+ 显示名称 13/20 二级字；两段都可收缩、单行省略。指针落在摘要上
    // 时整行铺 hover 底（web `.modelEntry:has(.modelSummary:hover)`）。
    let summary = div()
        .id(SharedString::from(format!("{prefix}-model-summary-{ix}")))
        .flex()
        .items_center()
        .gap(px(m::MODEL_SUMMARY_GAP_PX))
        .min_w_0()
        .min_h(px(m::MODEL_SUMMARY_MIN_H_PX))
        .pl(px(m::MODEL_SUMMARY_PAD_LEFT_PX))
        .cursor_pointer()
        .on_click(move |_, _, cx| {
            t_toggle.update(cx, |v, cx| v.model_row_toggle(scope, ix, cx));
        })
        .on_hover(move |hovered: &bool, _, cx| {
            let hovered = *hovered;
            t_hover.update(cx, |v, cx| v.model_row_hover(scope, ix, hovered, cx));
        })
        .child(
            div()
                .flex_grow_0()
                .flex_shrink_1()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_size(px(m::MODEL_SUMMARY_ID_FONT_PX))
                .line_height(px(m::MODEL_SUMMARY_ID_LEADING_PX))
                .text_color(if id_text.is_empty() { tk.text_3 } else { tk.text })
                .child(if id_text.is_empty() { "模型 ID".to_string() } else { id_text }),
        )
        .when(!name_text.is_empty(), |d| {
            d.child(
                div()
                    .flex_grow_0()
                    .flex_shrink_1()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .text_size(px(m::MODEL_SUMMARY_NAME_FONT_PX))
                    .line_height(px(m::MODEL_SUMMARY_NAME_LEADING_PX))
                    .text_color(tk.text_2)
                    .child(name_text),
            )
        });

    // 主区（前两列）：折叠放摘要，展开放 ID / 显示名称两个字段（占位「模型 ID」/
    // 「显示名称」设在各自的 InputState 上；宽布局不带标签——行宽恒大于 440，
    // web 的窄容器查询在这里到不了）。
    let main = div().flex_1().min_w_0().when(!open, |d| d.child(summary)).when(open, |d| {
        d.flex()
            .gap(px(m::MODEL_ENTRY_GAP_PX))
            .child(div().flex_1().min_w_0().child(Input::new(&row.id_in).w_full()))
            .child(div().flex_1().min_w_0().child(Input::new(&row.name_in).w_full()))
    });

    div()
        .id(SharedString::from(format!("{prefix}-model-row-{ix}")))
        .v_flex()
        .rounded(px(m::MODEL_ENTRY_RADIUS_PX))
        .border(px(0.5))
        .border_color(tk.border_l4)
        .pl(px(m::MODEL_ENTRY_PAD_LEFT_PX))
        .pr(px(m::MODEL_ENTRY_PAD_RIGHT_PX))
        .py(px(m::MODEL_ENTRY_PAD_TOP_PX))
        .when(hovered, |d| d.bg(tk.hover))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(m::MODEL_ENTRY_GAP_PX))
                .child(main)
                .child(
                    model_icon_button(
                        SharedString::from(format!("{prefix}-row-chev-{ix}")),
                        Icon::new(if open { IconName::ChevronDown } else { IconName::ChevronRight })
                            .size(px(m::SETTINGS_FOLD_CHEVRON_PX)),
                        SharedString::from(format!("模型选项 {position}")),
                        "模型选项".into(),
                        false,
                        cx,
                        {
                            let t_toggle = this.clone();
                            move |_, _, cx| t_toggle.update(cx, |v, cx| v.model_row_toggle(scope, ix, cx))
                        },
                    )
                    .aria_expanded(open),
                )
                .child(
                    model_icon_button(
                        SharedString::from(format!("{prefix}-row-del-{ix}")),
                        Icon::default().path("icons/trash.svg").size(px(14.0)),
                        SharedString::from(format!("删除模型 {position}")),
                        "删除模型".into(),
                        true,
                        cx,
                        {
                            let t_remove = this.clone();
                            move |_, _, cx| t_remove.update(cx, |v, cx| v.model_row_remove(scope, ix, cx))
                        },
                    ),
                ),
        )
        .when(open, |d| d.child(model_advanced(this, scope, ix, row, cx)))
}

/// 模型行的 28×28 图标钮（web `.iconButton`：无边框、R-sm、三级字；hover 铺底
/// 并升一级字；删除钮 hover 换危险底 + 错误色字）。字形随按钮前景走（含 hover
/// 升色）；无障碍名与提示照 web 的 `aria-label` / `title`。
#[allow(clippy::too_many_arguments)]
fn model_icon_button(
    id: SharedString,
    icon: impl IntoElement,
    label: SharedString,
    tooltip: SharedString,
    danger: bool,
    cx: &App,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Button {
    use dsh_gpui::ui_metrics as m;
    let tk = theme::t();
    let variant = if danger {
        ButtonCustomVariant::new(cx)
            .foreground(tk.text_3.into())
            .hover_foreground(tk.error.into())
            .hover(tk.danger_hover)
            .active(tk.danger_hover)
    } else {
        kit::quiet_hover_fg(cx, tk.text_3, tk.text)
    };
    Button::new(id)
        .custom(variant)
        .size(px(m::MODEL_ROW_BUTTON_PX))
        .flex_none()
        .p_0()
        .rounded(px(m::RADIUS_SM_PX))
        .cursor_pointer()
        .accessibility_label(label)
        .tooltip(tooltip)
        .on_click(on_click)
        .child(icon)
}

/// `.modelField`：标签（`.modelFieldLabel` 12/18 三级字）+ 控件，gap 6；占网格的
/// 一列（两列并排时各半）。
fn model_field(label: &'static str, control: impl IntoElement) -> Div {
    use dsh_gpui::ui_metrics as m;
    div()
        .flex_1()
        .min_w_0()
        .v_flex()
        .gap(px(m::MODEL_FIELD_GAP_PX))
        .child(model_field_label(label))
        .child(control)
}

fn model_field_label(text: impl Into<SharedString>) -> Div {
    use dsh_gpui::ui_metrics as m;
    div()
        .text_size(px(m::MODEL_FIELD_LABEL_FONT_PX))
        .line_height(px(m::MODEL_FIELD_LABEL_LEADING_PX))
        .text_color(theme::t().text_3)
        .child(text.into())
}

/// `.modelEmpty`：12 内距、1px l3 虚线、R-lg 的三级字说明段（12/18）。
fn model_empty(text: impl Into<SharedString>) -> Div {
    use dsh_gpui::ui_metrics as m;
    div()
        .p(px(m::MODEL_EMPTY_PAD_PX))
        .rounded(px(m::MODEL_EMPTY_RADIUS_PX))
        .border_1()
        .border_dashed()
        .border_color(theme::t().border_l3)
        .text_size(px(m::MODEL_EMPTY_FONT_PX))
        .line_height(px(m::MODEL_EMPTY_LEADING_PX))
        .text_color(theme::t().text_3)
        .child(text.into())
}

/// `.addModelButton`（「添加模型」）：h32、pad 0 10、0.5px l3 描边、R-md、12/18
/// 一级字、加号 14 与文字 gap 6、上距 4、贴起边（不拉伸）。官方 `Button` 承载
/// hover / 焦点环 / 激活。web 的 `align-self: flex-start` gpui 没有（纵向 flex
/// 的子元素在交叉轴上默认拉伸），包一层横向 flex 行让钮按内容宽。
fn add_model_button(
    id: &'static str,
    cx: &App,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    use dsh_gpui::ui_metrics as m;
    let tk = theme::t();
    let button = Button::new(id)
        .custom(kit::quiet(cx, tk.text))
        .h(px(m::ADD_MODEL_BUTTON_H_PX))
        .px(px(m::ADD_MODEL_BUTTON_PAD_X_PX))
        .flex_none()
        .rounded(px(m::ADD_MODEL_BUTTON_RADIUS_PX))
        .border(px(0.5))
        .border_color(tk.border_l3)
        .bg(gpui::transparent_black())
        .cursor_pointer()
        .on_click(on_click)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(m::ADD_MODEL_BUTTON_GAP_PX))
                .child(
                    Icon::default()
                        .path("icons/plus.svg")
                        .size(px(m::ADD_MODEL_BUTTON_ICON_PX)),
                )
                .child(kit::label(
                    "添加模型",
                    m::ADD_MODEL_BUTTON_FONT_PX,
                    m::ADD_MODEL_BUTTON_LEADING_PX,
                )),
        );
    div()
        .flex()
        .items_center()
        .mt(px(m::ADD_MODEL_BUTTON_MARGIN_TOP_PX))
        .child(button)
}
/// 紧凑档行内按钮（web `Button.sm`：高 28、pad 0 10、R8、12/18）——
/// 提供方行卡的编辑/删除，不占页脚 md 档的尺寸。`danger` 走 web
/// `.dangerButton`：无描边、错误色文字、红色 hover 底。
fn compact_action_button(
    id: impl Into<ElementId>,
    label: &'static str,
    danger: bool,
    cx: &App,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Button {
    use dsh_gpui::ui_metrics as m;
    let tk = theme::t();
    let variant = if danger {
        kit::filled(cx, tk.error, tk.danger_hover)
    } else {
        kit::outlined(cx, tk.text, tk.border_l3)
    };
    Button::new(id)
        .custom(variant)
        .h(px(m::SETTINGS_BUTTON_SM_H_PX))
        .px(px(m::SETTINGS_BUTTON_SM_PAD_X_PX))
        .rounded(px(m::SETTINGS_BUTTON_SM_RADIUS_PX))
        .cursor_pointer()
        .bg(gpui::transparent_black())
        .when(!danger, |b| b.border(px(0.5)).border_color(tk.border_l3))
        .on_click(on_click)
        .child(kit::label(
            label,
            m::SETTINGS_BUTTON_SM_FONT_PX,
            m::SETTINGS_BUTTON_SM_LEADING_PX,
        ))
}

/// 添加区虚线按钮（web .addButton：等宽、h44、r16、l3 虚线、+ 图标）。
fn add_button(
    id: &'static str,
    label: &'static str,
    cx: &App,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Button {
    let tk = theme::t();
    Button::new(id)
        .custom(kit::quiet(cx, tk.text))
        .flex_1()
        .min_w(px(180.0))
        .h(px(44.0))
        // web .addCard（alpha.4）：r12→16（虚线描边保持 1px l3）
        .rounded(px(16.0))
        .border_1()
        .border_dashed()
        .border_color(tk.border_l3)
        .cursor_pointer()
        .on_click(on_click)
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .child(Icon::new(IconName::Plus).size(px(14.0)).text_color(tk.text_2))
                .child(kit::label(label, theme::FONT_ROW, 22.0)),
        )
}



/// 空态页（插件 / Agent 预设）。
fn placeholder_page(title: &str, desc: &str) -> Div {
    let tk = theme::t();
    div()
        .v_flex()
        .pt_2()
        .gap_2()
        .child(
            div()
                .text_size(px(16.0))
                .line_height(px(24.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(tk.text)
                .child(title.to_string()),
        )
        .child(
            div()
                .text_size(px(theme::FONT_ROW))
                .line_height(px(22.0))
                .text_color(tk.text_3)
                .child(desc.to_string()),
        )
}

// --- 获取可用模型（web ModelListEditor 的 fetch 流程） -----------------------

/// 卡内失败行（web ModelListEditor 的 p.error）：Host 诊断按原样展示。
fn fetch_error_line(message: &str) -> Div {
    let tk = theme::t();
    div()
        .text_size(px(theme::FONT_CAPTION))
        .line_height(px(theme::FONT_CAPTION_LEADING))
        .text_color(tk.error)
        .child(message.to_string())
}

/// web ModelListEditor 节头的获取钮：`Button variant="outline" size="sm"`，右对齐
/// （`.foldActions`）；busy 显「正在询问提供商…」并禁用；不可探测（没有 API
/// 地址）时禁用，提示说明原因（web 的 `title` = `fetchNeedsBaseUrl`）。点下去用
/// 表单里当前的地址 / 密钥问端点，成功后弹候选层。
fn fetch_button(app: &AppView, this: &Entity<AppView>, target: &FetchTarget, cx: &App) -> Button {
    let busy = app.fetch_pending.as_ref() == Some(target);
    let askable = app.fetch_askable(target, cx);
    let key = match target {
        FetchTarget::Declare => "declare".to_string(),
        FetchTarget::Edit(id) => format!("edit-{id}"),
    };
    let run = {
        let t_run = this.clone();
        let target_run = target.clone();
        move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
            t_run.update(cx, |v, cx| v.fetch_models(target_run.clone(), cx));
            // web fetchModels 前 setCandidateQuery('')：搜索词清空。
            let query = t_run.read_with(cx, |v, _| v.fetch_query.clone());
            query.update(cx, |s: &mut InputState, cx| s.set_value("", window, cx));
        }
    };
    let id = SharedString::from(format!("fetch-models-{key}"));
    let label = if busy { "正在询问提供商…" } else { "获取可用模型" };
    let button = if busy || !askable {
        compact_action_button(id, label, false, cx, |_, _, _| {})
            .disabled(true)
            .cursor_default()
    } else {
        compact_action_button(id, label, false, cx, run)
    };
    button.when(!busy && !askable, |b| b.tooltip("请先填写 API 地址，再获取。"))
}
/// 候选行勾选框（web 原生 checkbox 的等价物：14px 圆角方，勾选填充反色）。
fn fetch_check(picked: bool) -> Div {
    let tk = theme::t();
    let base = div()
        .flex_none()
        .w(px(14.0))
        .h(px(14.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(3.0));
    if picked {
        base.bg(tk.text)
            .child(Icon::new(IconName::Check).size(px(10.0)).text_color(tk.bg_base))
    } else {
        base.border(px(0.5)).border_color(tk.border_l4)
    }
}

/// 获取可用模型的候选弹层（web ModelListEditor 的 fetchDialog Modal）：头行 +
/// 描述 + 搜索框 / 全选切换 + 勾选列表（上限 320px 滚动）+ 取消 / 添加所选。
/// 模态层是独立的官方 Dialog（`ModalKind::SettingsFetch`），这里只是内容。
pub(crate) fn fetch_body(app: &AppView, this: &Entity<AppView>, cx: &App) -> AnyElement {
    let tk = theme::t();
    let visible = app.fetch_visible(cx);
    let any_visible = !visible.is_empty();
    let all_picked = any_visible
        && visible
            .iter()
            .all(|i| app.fetch_picked.contains(&app.fetch_candidates[*i].id));

    // 候选行（web .candidate：r6 行 + 原生 checkbox + id）
    let mut list = div().v_flex().gap(px(2.0));
    for i in visible {
        let model = app.fetch_candidates[i].clone();
        let picked = app.fetch_picked.contains(&model.id);
        let t = this.clone();
        let cid = model.id.clone();
        list = list.child(
            div()
                .id(SharedString::from(format!("fetch-cand-{i}")))
                .flex()
                .items_center()
                .gap(px(10.0))
                .px(px(8.0))
                .py(px(6.0))
                .rounded(px(6.0))
                .cursor_pointer()
                .hover(|s| s.bg(tk.hover))
                .on_click(move |_, _, cx| {
                    t.update(cx, |v, cx| v.fetch_toggle(&cid, cx));
                })
                .child(fetch_check(picked))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_size(px(theme::FONT_ROW))
                        .line_height(px(20.0))
                        .text_color(tk.text)
                        .child(model.id.clone()),
                ),
        );
    }

    // web 工具条右侧是 ghost 小钮（28 / 12·18）；没有可见候选时禁用
    let t_toggle = this.clone();
    let toggle = Button::new("fetch-toggle-all")
        .custom(kit::quiet(cx, tk.text_2))
        .h(px(28.0))
        .px(px(10.0))
        .rounded(px(8.0))
        .cursor_pointer()
        .when(!any_visible, |b| b.disabled(true))
        .on_click(move |_, _, cx| {
            t_toggle.update(cx, |v, cx| v.fetch_toggle_visible(cx));
        })
        .child(kit::label(
            if all_picked { "取消全选" } else { "全选" },
            12.0,
            18.0,
        ));

    div()
        .v_flex()
        .child(kit::modal_header("选择要添加的模型", false, cx))
        .child(kit::modal_description(
            "以下是模型提供方的可用模型，勾选要添加的模型。",
        ))
        .child(
            kit::modal_body(false)
                // web .candidateToolbar：搜索框（flex-1）+ 全选切换
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .mb(px(6.0))
                        .child(div().flex_1().min_w_0().child(Input::new(&app.fetch_query).w_full()))
                        .child(toggle),
                )
                .child(if !any_visible {
                    div()
                        .id("fetch-empty")
                        .text_size(px(theme::FONT_CAPTION))
                        .line_height(px(theme::FONT_CAPTION_LEADING))
                        .text_color(tk.text_3)
                        .child("没有匹配的模型。")
                } else {
                    div()
                        .id("fetch-cand-list")
                        .max_h(px(320.0))
                        .overflow_y_scroll()
                        .child(list)
                }),
        )
        .child(
            // web 两枚都是 outline
            kit::modal_footer()
                .child(kit::button_md(
                    "modal-cancel",
                    "取消",
                    false,
                    cx,
                    kit::cancel,
                ))
                .child(kit::button_md(
                    "modal-confirm",
                    "添加所选",
                    false,
                    cx,
                    kit::confirm,
                )),
        )
        .into_any_element()
}


/// 「模型选项」体（web `.modelAdvanced`：row-gap 16、pad(16,0,6)，占行的两列）：
/// 上下文窗口 / 最大输出两个容量字段并排（占位设在 InputState 上：目录兜底的
/// 数或「使用提供商默认值」），下面是输入类型与推理等级。
fn model_advanced(
    this: &Entity<AppView>,
    scope: ModelRowScope,
    ix: usize,
    row: &EditModelRow,
    cx: &App,
) -> Div {
    use dsh_gpui::ui_metrics as m;
    let reason_on = !row.reason_in.read_with(cx, |s, _| s.value().trim().is_empty());
    let image_on = row.modalities.iter().any(|kind| kind == "image");
    div()
        .w_full()
        .v_flex()
        .gap(px(m::MODEL_ADVANCED_ROW_GAP_PX))
        .pt(px(m::MODEL_ADVANCED_PAD_TOP_PX))
        .pb(px(m::MODEL_ADVANCED_PAD_BOTTOM_PX))
        .child(
            div()
                .flex()
                .items_start()
                .gap(px(m::MODEL_ENTRY_GAP_PX))
                .child(model_field("上下文窗口", Input::new(&row.ctx_in).w_full()))
                .child(model_field("最大输出 token 数", Input::new(&row.max_in).w_full())),
        )
        .child(model_input_types(this, scope, ix, image_on))
        .child(model_reasoning(this, scope, ix, row, reason_on, cx))
}

/// 「输入类型」（web `ModelInputTypes` 的 fieldset：图例 12/18 三级字，图例下 6；
/// 下方 gap 16、最小高 32 的两个官方复选框）。web 的「文本」只在它是唯一勾选项
/// 时禁用（图片也勾着时可以取消文本）；本仓的模态只落盘、引擎不据此改请求，
/// 文本恒选恒禁用——取消文本没有可观察的效果，不给假开关。
fn model_input_types(
    this: &Entity<AppView>,
    scope: ModelRowScope,
    ix: usize,
    image_on: bool,
) -> Div {
    use dsh_gpui::ui_metrics as m;
    let prefix = if scope == ModelRowScope::Declare { "dc" } else { "edit" };
    let t_img = this.clone();
    div()
        .v_flex()
        .child(model_field_label("输入类型").mb(px(m::MODEL_FIELD_GAP_PX)))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(m::MODEL_INPUT_CHOICES_GAP_PX))
                .min_h(px(m::MODEL_INPUT_CHOICES_MIN_H_PX))
                .child(
                    Checkbox::new(SharedString::from(format!("{prefix}-row-text-{ix}")))
                        .checked(true)
                        .label("文本")
                        .disabled(true),
                )
                .child(
                    Checkbox::new(SharedString::from(format!("{prefix}-row-image-{ix}")))
                        .checked(image_on)
                        .label("图片")
                        .on_click(move |_checked, _, cx| {
                            t_img.update(cx, |v, cx| v.model_row_toggle_image(scope, ix, cx));
                        }),
                ),
        )
}

/// 推理等级说明（上游 `modelReasoningHelpText`，逐字）。
const REASONING_HELP_TEXT: &str = "API 参数值会写入请求的推理强度字段（如 OpenAI 的 reasoning_effort），默认与档位名相同；如有不同，以模型提供商的 API 文档为准。只有模型支持关闭思考时才添加 Off。它的参数值可以留空：留空时发送 API 协议自带的关闭指令，协议没有则不发送；填写后，接受参数值的协议会原样发送。";

/// 「推理等级」（web `ModelReasoningEfforts`）：头行是图例文字 +「?」说明钮
/// （图例与钮 gap 6）和靠右的开关（头行 gap 8、两端对齐），组内 gap 6。开关
/// 之下 web 是逐档的「档位 | API 参数值 | 删除」表格（#42② 待定向）——本仓现
/// 为单行声明输入（`off,low,medium,high`；自定义发送值写作 `low=low_v2`）。
#[allow(clippy::too_many_arguments)]
fn model_reasoning(
    this: &Entity<AppView>,
    scope: ModelRowScope,
    ix: usize,
    row: &EditModelRow,
    reason_on: bool,
    cx: &App,
) -> Div {
    use dsh_gpui::ui_metrics as m;
    let prefix = if scope == ModelRowScope::Declare { "dc" } else { "edit" };
    div()
        .v_flex()
        .gap(px(m::MODEL_REASONING_GAP_PX))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(m::MODEL_REASONING_HEAD_GAP_PX))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(model_field_label("推理等级"))
                        .child(help_button(
                            SharedString::from(format!("{prefix}-row-reason-help-{ix}")),
                            "推理等级说明",
                            REASONING_HELP_TEXT,
                            cx,
                        )),
                )
                .child(
                    Switch::new(SharedString::from(format!("{prefix}-row-reason-{ix}")))
                        .checked(reason_on)
                        .on_click({
                            let t_sw = this.clone();
                            move |_, window, cx| {
                                t_sw.update(cx, |v, cx| {
                                    v.model_row_toggle_reasoning(scope, ix, window, cx)
                                });
                            }
                        }),
                ),
        )
        .when(reason_on, |d| {
            d.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(Input::new(&row.reason_in).w_full()),
            )
            .child(hint("档位声明：off,low,medium,high；自定义发送值写作 low=low_v2。"))
        })
}

/// `.helpButton`：16×16 圆钮，0.5px l3 描边、三级字 11/15 的「?」；hover 升一级
/// 字。提示在右侧、不设延迟（web `Tooltip side="right" delayMs={0}`），长文案限宽
/// 折行。官方 `Button` 承载焦点环与提示。
fn help_button(id: SharedString, label: &'static str, text: &'static str, cx: &App) -> Button {
    let tk = theme::t();
    Button::new(id)
        .custom(
            ButtonCustomVariant::new(cx)
                .color(tk.border_l3)
                .foreground(tk.text_3.into())
                .hover_foreground(tk.text.into())
                .hover(gpui::transparent_black())
                .active(gpui::transparent_black()),
        )
        .size(px(16.0))
        .flex_none()
        .p_0()
        .rounded_full()
        .border(px(0.5))
        .border_color(tk.border_l3)
        .bg(gpui::transparent_black())
        .accessibility_label(label)
        .tooltip(text)
        .tooltip_placement(Placement::Right)
        .tooltip_show_delay(std::time::Duration::ZERO)
        .tooltip_max_width(px(280.0))
        .child(kit::label("?", 11.0, 15.0))
}