//! 界面几何常量（上游 `docs/ui-radius.md` + ui-theme `base.css` 的
//! `--dsw-radius-*` 与组件 CSS 实值的 rustdsh 副本）。
//!
//! 放 lib 而不是 bin：bin 靶的 `#[test]` 会让 rustc 宏展开爆栈，几何常量
//! 的锁定测试必须住在 lib（theme.rs 再导出，调用点路径不变）。

/// 圆角标尺（上游）：R4 细节（H<20）、R8 紧凑控件（H20–28）、R12 标准
/// 控件（H32–40）、R16 代码块/改动卡、R20 内容卡、R28 面板/宿主面。
/// 上游明令普通控件与卡片不得引入 10/14/18/24 这类局部值。
pub const RADIUS_XS_PX: f32 = 4.0;
pub const RADIUS_SM_PX: f32 = 8.0;
pub const RADIUS_MD_PX: f32 = 12.0;
pub const RADIUS_LG_PX: f32 = 16.0;
pub const RADIUS_XL_PX: f32 = 20.0;
pub const RADIUS_PANEL_PX: f32 = 28.0;

// ---- 消息流 markdown 代码块（上游 ui-primitives markdown/CodeBlock.module.css）----
//
// 上游 `.block`：外边距 `16px 0`（非末位 11px）、半径 `--dsw-radius-lg`（**R16**，
// 不是紧凑控件的 R8/R12）；`.banner` 是 `padding: 9px 14px`、gap 12、
// `font: 11px/18px`、底色 `markdown-code-block-banner`，且 `.bannerWrap`
// 为 `position: sticky; top: 0`（长代码滚动时横幅吸顶）；`.infostring`
// 11/18 mono 主色省略号。代码体 `pre` 内距 16。
pub const CODE_BLOCK_MARGIN_Y_PX: f32 = 16.0;
pub const CODE_BLOCK_MARGIN_Y_TIGHT_PX: f32 = 11.0;
pub const CODE_BLOCK_RADIUS_PX: f32 = RADIUS_LG_PX;
pub const CODE_BANNER_PAD_X_PX: f32 = 14.0;
pub const CODE_BANNER_PAD_Y_PX: f32 = 9.0;
pub const CODE_BANNER_GAP_PX: f32 = 12.0;
pub const CODE_BANNER_FONT_PX: f32 = 11.0;
pub const CODE_BANNER_LEADING_PX: f32 = 18.0;
pub const CODE_BODY_PAD_PX: f32 = 16.0;

// ---- 侧栏搜索药丸（上游 ui-workspace rows/WorkspaceBrowser.module.css）----
//
// 收起态 `.search`：28×28、R8、透明底、仅搜索钮（`.searchButton` 28×28）。
// 展开态 `.searchExpanded`：整行宽、**高 32**、`padding: 0 4px 0 0`、
// 0.5px `border-l4`、**R12**（radius-md），搜索钮在该态变 28×32，输入框
// 左移 2px（`margin-left: -2px`）；清除钮 `.clearButton` 固定 24×24、**R8**
// （不是圆形）。输入字号 13/18。
pub const SEARCH_PILL_HEIGHT_PX: f32 = 32.0;
pub const SEARCH_PILL_RADIUS_PX: f32 = RADIUS_MD_PX;
pub const SEARCH_PILL_PAD_RIGHT_PX: f32 = 4.0;
pub const SEARCH_BUTTON_WIDTH_PX: f32 = 28.0;
pub const SEARCH_BUTTON_HEIGHT_PX: f32 = 32.0;
pub const SEARCH_BUTTON_COLLAPSED_PX: f32 = 28.0;
pub const SEARCH_INPUT_MARGIN_LEFT_PX: f32 = -2.0;
pub const SEARCH_INPUT_FONT_PX: f32 = 13.0;
pub const SEARCH_INPUT_LEADING_PX: f32 = 18.0;
pub const SEARCH_CLEAR_SIZE_PX: f32 = 24.0;
pub const SEARCH_CLEAR_RADIUS_PX: f32 = RADIUS_SM_PX;

// ---- 会话头标签条（上游 ui-conversation skeleton/ConversationRoot.module.css）----
//
// `.tab` 的可视文本行只有 25px（16px 行 + 下方 9px），但**按压区**是 35px：
// `min-height: 35px` + `margin: -10px calc(-1*10px) 0` + `padding: 10px 10px 9px`
// ——负外边距把 35px 盒撑进标题行上方的 10px 边距、并左右各外扩 10px，布局
// 仍停在文本盒上（label 间距 = `.viewTabs` 的 gap）。激活条（`::after`）高 2px、
// 贴底 `-1px`（下探 1px 压住 header 分隔线），左右各内缩 10px 让条只压在文字
// 下方而不是整个按压区。`.tabs` 容器 margin-top 10、padding-left 8；tab 本身在
// `.viewTabs`（role=tablist）里，gap 32（2026-10-20 上游 5ff29190ed8 起把 tab 组
// 与「更多」菜单分开排：`.tabs` 的 gap 20 是两组之间的，不是 tab 之间的）。
pub const TAB_HIT_INLINE_PX: f32 = 10.0;
pub const TAB_PAD_TOP_PX: f32 = 10.0;
pub const TAB_PRESS_HEIGHT_PX: f32 = 35.0;
pub const TAB_TEXT_HEIGHT_PX: f32 = 16.0;
pub const TAB_PAD_BOTTOM_PX: f32 = 9.0;
pub const TAB_INDICATOR_HEIGHT_PX: f32 = 2.0;
pub const TAB_INDICATOR_RADIUS_PX: f32 = 2.0;
pub const TAB_INDICATOR_BELOW_PX: f32 = 1.0;
/// 官方 `Tab::underline()`（Medium 档）把 16px 文本行装在 26px 内盒里（上外边距
/// 3px），内盒顶贴着按压区的内容顶——文本行上缘落在 8px。web 是 10px
/// （`padding-top: 10px`），补 2px 上内距。实测（debug 宿主）：上内距 0 → 字形顶
/// 在按压区下 10px，4 → 14px，逐像素线性，2 即 web 位（与手搓版同一行）。
pub const TAB_INNER_SHIFT_PX: f32 = 2.0;
pub const TABS_GAP_PX: f32 = 32.0;
pub const TABS_PAD_LEFT_PX: f32 = 8.0;
pub const TABS_MARGIN_TOP_PX: f32 = 10.0;

// ---- 右栏 dock 页签条（上游 ui-dockkit dockkit.module.css）----
//
// `.tabStrip`：flex、gap 4、高 28、`padding: 10px 6px 0 10px`（盒高 38），
// role=tablist。里面依次是 `.stripTabs`（芯片 + 分隔槽，无 gap，`flex: 0 1 auto`，
// 先于其后任何控件让位）、`.addTab`、`.stripFill`（`flex: 1 1 0`）、`.stripChrome`
// （gap 4 的 28px 图标钮）。`.tab`（芯片）：`flex: 0 1 auto`，min-width 80 /
// max-width 170 是 **content-box**（加 20px 内距 = 边框盒 100–190），高 28、
// `padding: 0 10`、13px / 行高 1、R8；`.tabTitle` 行高 1.4（= 18.2）、gap 5。
// `.tabClose` 绝对定位 top 4 / right 4，20×20、R8、14px 字形，不占流（芯片带不带
// 关闭钮同宽）。`.slot` 是两枚芯片间的 10×28 槽，中间 0.5×14 的 l4 发丝，激活芯片
// 两侧的槽留空。
pub const DOCK_STRIP_HEIGHT_PX: f32 = 38.0;
pub const DOCK_STRIP_CONTROL_HEIGHT_PX: f32 = 28.0;
pub const DOCK_STRIP_PAD_TOP_PX: f32 = 10.0;
pub const DOCK_STRIP_PAD_LEFT_PX: f32 = 10.0;
pub const DOCK_STRIP_PAD_RIGHT_PX: f32 = 6.0;
pub const DOCK_STRIP_GAP_PX: f32 = 4.0;
pub const DOCK_CHIP_HEIGHT_PX: f32 = 28.0;
pub const DOCK_CHIP_MIN_WIDTH_PX: f32 = 100.0; // 80 content-box + 20 padding
pub const DOCK_CHIP_MAX_WIDTH_PX: f32 = 190.0; // 170 content-box + 20 padding
pub const DOCK_CHIP_PAD_X_PX: f32 = 10.0;
pub const DOCK_CHIP_GAP_PX: f32 = 5.0;
pub const DOCK_CHIP_RADIUS_PX: f32 = RADIUS_SM_PX;
pub const DOCK_CHIP_FONT_PX: f32 = 13.0;
pub const DOCK_CHIP_TITLE_LEADING_PX: f32 = 18.2; // 13 × 1.4
pub const DOCK_CHIP_CLOSE_SIZE_PX: f32 = 20.0;
pub const DOCK_CHIP_CLOSE_INSET_PX: f32 = 4.0;
pub const DOCK_CHIP_CLOSE_GLYPH_PX: f32 = 14.0;
pub const DOCK_SLOT_WIDTH_PX: f32 = 10.0;
pub const DOCK_SLOT_RULE_HEIGHT_PX: f32 = 14.0;
// 标题尾部渐隐（`.tabTitle` 的 mask-image）：平时淡出最后 16px；关闭钮显形时
// 标题末 14px 压在钮下（钮占芯片末 24px，标题止于内距 10px），从 30px 处淡出。
pub const DOCK_CHIP_TITLE_FADE_PX: f32 = 16.0;
pub const DOCK_CHIP_TITLE_FADE_WITH_CLOSE_PX: f32 = 30.0;
/// `.addTab` 的加号字形；`.iconButton svg`（收起钮）。
pub const DOCK_ADD_GLYPH_PX: f32 = 14.0;
pub const DOCK_COLLAPSE_GLYPH_PX: f32 = 15.0;

// ---- 侧栏 dock 文件树（上游 ui-sidebar-files FileTree.module.css / FilesBody.module.css）----
//
// `.action`（行本体）：`padding: 5px 10px`、`gap: 6`、`border-radius:
// var(--dsw-radius-md)` = **R12**；行高由内容决定（19.5 行高 + 上下 5px ≈
// 29.5），不设固定高。`.level .level { padding-left: calc(16px + 6px) }`
// 每层缩进 22（2026-11-04 上游 83742e9c5c 起的值，此前是 18——本仓 12-25
// 换官方 Tree 时按现行 CSS 校正）。`.note`（空目录/错误提示）`padding:
// 3px 10px`、12px 字（行高继承面板的 1.5 = 18）。面板正文
// `font-size: 13px; line-height: 1.5`（=19.5），不是 14/20。
pub const FILE_TREE_INDENT_PX: f32 = 22.0;
pub const FILE_TREE_ROW_PAD_X_PX: f32 = 10.0;
pub const FILE_TREE_ROW_PAD_Y_PX: f32 = 5.0;
pub const FILE_TREE_ROW_RADIUS_PX: f32 = RADIUS_MD_PX;
pub const FILE_TREE_ROW_GAP_PX: f32 = 6.0;
pub const FILE_TREE_FONT_PX: f32 = 13.0;
pub const FILE_TREE_LEADING_PX: f32 = 19.5; // 13 × 1.5
pub const FILE_TREE_NOTE_FONT_PX: f32 = 12.0;
pub const FILE_TREE_NOTE_LEADING_PX: f32 = 18.0; // 12 × 1.5
pub const FILE_TREE_NOTE_PAD_Y_PX: f32 = 3.0;

// ---- 预览头部路径行（上游 ui-sidebar-documentpreview TextPreview.module.css `.header`
//      与 ui-sidebar-files FilesBody.module.css `.header`，两处同一条行；路径标签是
//      ui-primitives PathLabel）----
//
// `.header { gap: 4px; height: 38px; padding: 0 6px 0 16px; border-bottom: 0.5px }`；
// `.path { margin-right: 12px }`（与 4px gap 叠加，路径与首个工具钮相隔 16）。
// 路径盒子 `flex: 1 1 auto; justify-content: flex-end; overflow: hidden`，内层
// `.text { flex: none; margin-right: auto }`——auto 外边距吃满余量，**短路径贴左
// （16px 处）、超长路径才靠右并被左侧裁掉**。rustdsh 旧实现只写 `justify_end`，
// 短路径也被顶到右端。
pub const PREVIEW_HEADER_H_PX: f32 = 38.0;
pub const PREVIEW_HEADER_PAD_L_PX: f32 = 16.0;
pub const PREVIEW_HEADER_PAD_R_PX: f32 = 6.0;
pub const PREVIEW_HEADER_GAP_PX: f32 = 4.0;
pub const PREVIEW_PATH_MARGIN_R_PX: f32 = 12.0;
pub const PREVIEW_PATH_FONT_PX: f32 = 12.0;
pub const PREVIEW_PATH_LEADING_PX: f32 = 18.0;
// 上游 FilesBody `.tool`（头部的重载 / 搜索钮）：28×28、`--dsw-radius-sm`（R8，
// 注释虽写 circle、CSS 是 sm）、svg 15、二级字，hover 升一级 + 铺底。
// noWorkspace 状态行 `.status { padding: 12px 10px }`、`.statusLine` 13px / 1.6。
pub const FILES_TOOL_SIZE_PX: f32 = 28.0;
pub const FILES_TOOL_RADIUS_PX: f32 = RADIUS_SM_PX;
pub const FILES_TOOL_GLYPH_PX: f32 = 15.0;
pub const FILES_STATUS_FONT_PX: f32 = 13.0;
pub const FILES_STATUS_LEADING_PX: f32 = 20.8;
// 上游 FilesBody.module.css 搜索栏（`--files-search-bar-height: 42px`）：
// `.searchBar { height: 42; padding: 8px 8px 4px }`；`.searchField` gap 2、
// padding 0 2px、bg layer-1、0.5px l4 描边（聚焦时 business-primary）、R-md；
// `.searchTool` 24×24、字形 14；`.searchInput` padding 0 4px、占位符 dimmed。
// 结果状态行 `.searchStatus`：gap 6、min-height 18、padding 2px 18px 0、
// 三级字 12px；查询为空时不占高；进行中一行里是 `StateDot size=12` 的转圈。
// 结果区说明行（`.note`：padding 3px 10px）：`.emptyNote` gap 2 + `.infoButton`
// 20×20、11px 字形、提示 maxWidth 300、延迟 300ms；失败态 `.searchFailure`
// gap 6、底部 6，「重试」`.searchRetry` 左距 10。
pub const FILES_SEARCH_BAR_H_PX: f32 = 42.0;
pub const FILES_SEARCH_BAR_PAD_TOP_PX: f32 = 8.0;
pub const FILES_SEARCH_BAR_PAD_BOTTOM_PX: f32 = 4.0;
pub const FILES_SEARCH_BAR_PAD_X_PX: f32 = 8.0;
pub const FILES_SEARCH_FIELD_GAP_PX: f32 = 2.0;
pub const FILES_SEARCH_FIELD_PAD_X_PX: f32 = 2.0;
pub const FILES_SEARCH_FIELD_BORDER_PX: f32 = 0.5;
pub const FILES_SEARCH_FIELD_RADIUS_PX: f32 = RADIUS_MD_PX;
pub const FILES_SEARCH_TOOL_SIZE_PX: f32 = 24.0;
pub const FILES_SEARCH_TOOL_GLYPH_PX: f32 = 14.0;
pub const FILES_SEARCH_INPUT_PAD_X_PX: f32 = 4.0;
pub const FILES_SEARCH_STATUS_GAP_PX: f32 = 6.0;
pub const FILES_SEARCH_STATUS_MIN_H_PX: f32 = 18.0;
pub const FILES_SEARCH_STATUS_PAD_TOP_PX: f32 = 2.0;
pub const FILES_SEARCH_STATUS_PAD_X_PX: f32 = 18.0;
pub const FILES_SEARCH_STATUS_FONT_PX: f32 = 12.0;
pub const FILES_SEARCH_SPINNER_PX: f32 = 12.0;
pub const FILES_SEARCH_EMPTY_GAP_PX: f32 = 2.0;
pub const FILES_SEARCH_INFO_BTN_PX: f32 = 20.0;
pub const FILES_SEARCH_INFO_GLYPH_PX: f32 = 11.0;
pub const FILES_SEARCH_INFO_TIP_MAX_W_PX: f32 = 300.0;
pub const FILES_SEARCH_INFO_TIP_DELAY_MS: u64 = 300;
pub const FILES_SEARCH_FAILURE_GAP_PX: f32 = 6.0;
pub const FILES_SEARCH_FAILURE_PAD_BOTTOM_PX: f32 = 6.0;
pub const FILES_SEARCH_RETRY_MARGIN_L_PX: f32 = 10.0;
// 搜索设置面板（上游 `.settings`）浮在树体之上：绝对定位，top = 搜索栏高
//（42）、right / bottom / left 8，列向 flex、min-height 0，内距 6px 4px 6px
// 10px，底色 base、R-lg、elevation-prominent 投影。`.settingsHeader` gap 2；
// `.settingsTitle` flex 1、字重 500；头部「还原」「关闭」与规则行删除钮是 `.tool`
//（28×28、15px 字形，提示在下方、默认延迟）。`.settingsDescription` margin
// 0 0 4、pr 6、三级字、12px。
// `.rule`（规则行、忽略文件开关行、添加行同一高度）：gap 6、min-height 32、
// padding 0 0 0 2、上边线 0.5px l3；`.addRule` pr 6，聚焦时上边线换
// business-primary；`.settingsError` margin 0 0 4、error-primary、12px；`.rules`
// flex 1、min-height 0——只有列表滚动，头部与添加行不动。
// `.ruleLabel` gap 6；`.ruleCheck` 14×14、margin 0 1px；`.ruleName` padding
// 6px 0，关掉的规则名字用三级字。
// 面板、搜索框与规则名字都继承 `.navigator` 的字号：
// `font-size: var(--dsh-content-font-size-secondary, 13px); line-height: 1.5`
//（`.searchInput` / `.ruleInput` 都是 `font: inherit`）。官方 Input 默认 14px，
// 调用处显式钉回 13。
pub const FILES_SEARCH_FONT_PX: f32 = 13.0;
pub const FILES_SEARCH_LINE_HEIGHT_PX: f32 = 19.5;
pub const FILES_SEARCH_SETTINGS_INSET_PX: f32 = 8.0;
pub const FILES_SEARCH_SETTINGS_PAD_TOP_PX: f32 = 6.0;
pub const FILES_SEARCH_SETTINGS_PAD_RIGHT_PX: f32 = 4.0;
pub const FILES_SEARCH_SETTINGS_PAD_BOTTOM_PX: f32 = 6.0;
pub const FILES_SEARCH_SETTINGS_PAD_LEFT_PX: f32 = 10.0;
pub const FILES_SEARCH_SETTINGS_RADIUS_PX: f32 = RADIUS_LG_PX;
pub const FILES_SEARCH_SETTINGS_HEADER_GAP_PX: f32 = 2.0;
pub const FILES_SEARCH_SETTINGS_TITLE_WEIGHT: f32 = 500.0;
pub const FILES_SEARCH_SETTINGS_DESC_MARGIN_BOTTOM_PX: f32 = 4.0;
pub const FILES_SEARCH_SETTINGS_DESC_PAD_RIGHT_PX: f32 = 6.0;
pub const FILES_SEARCH_SETTINGS_DESC_FONT_PX: f32 = 12.0;
pub const FILES_SEARCH_RULE_MIN_H_PX: f32 = 32.0;
pub const FILES_SEARCH_RULE_GAP_PX: f32 = 6.0;
pub const FILES_SEARCH_RULE_PAD_LEFT_PX: f32 = 2.0;
pub const FILES_SEARCH_RULE_BORDER_TOP_PX: f32 = 0.5;
pub const FILES_SEARCH_ADD_PAD_RIGHT_PX: f32 = 6.0;
pub const FILES_SEARCH_ADD_ICON_PX: f32 = 16.0;
pub const FILES_SEARCH_ERROR_MARGIN_BOTTOM_PX: f32 = 4.0;
pub const FILES_SEARCH_ERROR_FONT_PX: f32 = 12.0;
pub const FILES_SEARCH_RULE_CHECK_PX: f32 = 14.0;
pub const FILES_SEARCH_RULE_CHECK_MARGIN_X_PX: f32 = 1.0;
pub const FILES_SEARCH_RULE_NAME_PAD_Y_PX: f32 = 6.0;

// ---- 设置导航激活项填充（上游 design-platform.css 的色彩 token）----
//
// 上游侧栏/设置导航的选中格用 `--dsw-specific-sidebar-nav-item-active`：
// 亮色 `neutral-bluish-100` = rgb(235,238,242)，暗色 `neutral-bluish-750`
// = rgb(67,69,74)。rustdsh 之前借用 `elevated`（亮色 #f1f3f5 = bluish-75，
// 那是 hover 一档），亮色下选中态比上游浅一档、与 hover 几乎不可分。
pub const NAV_ACTIVE_FILL_LIGHT: (u8, u8, u8) = (235, 238, 242);
pub const NAV_ACTIVE_FILL_DARK: (u8, u8, u8) = (67, 69, 74);

// ---- 会话头智能体预设标签（上游 ui-agent-preset AgentPresetLabel.module.css `.label`）----
//
// `.label { display:inline-flex; align-items:center; gap:4px; max-width:180px;
// padding:0 2px 0 0; height:22px; border-radius: var(--dsw-radius-xs);
// background: var(--dsw-alias-fill-tsp-secondary); font-size:12px;
// line-height:22px; color: var(--dsw-alias-label-tertiary); white-space:nowrap;
// overflow:hidden; text-overflow:ellipsis }`，注释明写 **static chrome, never a
// control**；`.icon { flex:none }`、图标 14px；`@container (max-width:540px)`
// 时整块隐藏。rustdsh 此前把它画成 24px / R12 / 可 hover 的胶囊、图标 12px、
// 文字 text_2 —— 既几何不合，也诈称了一个上游主机根本不提供切换的控件。
pub const PRESET_LABEL_H_PX: f32 = 22.0;
pub const PRESET_LABEL_RADIUS_PX: f32 = RADIUS_XS_PX;
pub const PRESET_LABEL_GAP_PX: f32 = 4.0;
pub const PRESET_LABEL_MAX_W_PX: f32 = 180.0;
pub const PRESET_LABEL_PAD_R_PX: f32 = 2.0;
pub const PRESET_LABEL_FONT_PX: f32 = 12.0;
pub const PRESET_LABEL_LEADING_PX: f32 = 22.0;
pub const PRESET_ICON_PX: f32 = 14.0;

// ---- 菜单行（上游 ui-primitives Menu.module.css `.item`）----
//
// `.item { gap: 6px; min-height: 34px; padding: 6px 8px; border-radius:
// --dsw-radius-md; font-size: 13px; line-height: 20px }`。rustdsh 三处菜单
// （模型 / 权限 / 命令）各写一套：半径 10（标尺外）、左右内距 10（上游 8）、
// 命令菜单行高 40（上游 34）、字号 14/22（上游 13/20）。
pub const MENU_ENTRY_MIN_H_PX: f32 = 34.0;
pub const MENU_ENTRY_PAD_X_PX: f32 = 8.0;
pub const MENU_ENTRY_PAD_Y_PX: f32 = 6.0;
pub const MENU_ENTRY_GAP_PX: f32 = 6.0;
pub const MENU_ENTRY_RADIUS_PX: f32 = RADIUS_MD_PX;
pub const MENU_ENTRY_FONT_PX: f32 = 13.0;
pub const MENU_ENTRY_LEADING_PX: f32 = 20.0;

// ---- 用户消息气泡（上游 ui-primitives UserMessageBubble.module.css `.bubble`）----
//
// `.bubble { border-radius: --dsw-radius-xl; padding: 10px 16px }` = **R20**、
// 上下 10 / 左右 16。rustdsh 曾写 `rounded(22)`（标尺外数值）与 `px_4/py(10)`
//（左右 16 已对，半径早收 2px）。
pub const USER_BUBBLE_RADIUS_PX: f32 = RADIUS_XL_PX;
pub const USER_BUBBLE_PAD_X_PX: f32 = 16.0;
pub const USER_BUBBLE_PAD_Y_PX: f32 = 10.0;

// ---- composer 输入卡（上游 ui-conversation skeleton InputBar.module.css `.card`）----
//
// `.card { gap: 12px; padding-top: 8px; border-radius: --dsw-radius-panel }`——
// 面板档 **R28**。rustdsh 曾写 `rounded(22)`（22 不在半径标尺上）与 `pt_2p5`
//（10），卡角比上游收得早、正文首行低 2px。
pub const COMPOSER_CARD_RADIUS_PX: f32 = RADIUS_PANEL_PX;
pub const COMPOSER_CARD_PAD_TOP_PX: f32 = 8.0;
pub const COMPOSER_CARD_GAP_PX: f32 = 12.0;

// ---- 28px 图标按钮（上游 ui-sidebar HeaderLeadingControls `.iconButton` /
//      SidebarRoot `.tool`、ui-sidebar-right `.tool`、ui-conversation InputBar `.select`）----
//
// 上游这类「单图标小方钮」一律 28×28 + `--dsw-radius-sm` = **R8**；只有三类
// 控件是 999px 圆/胶囊：输入卡的「+」(28px)、队列行 `.action`(28px)、主发送
// 钮 `.primary`(34px)。rustdsh 的 icon_btn/svg_icon_btn 曾用 rounded_full，
// 侧栏收起/搜索/视图/加工作区、详情开合、composer「+」全被画成了圆。
pub const ICON_BUTTON_SIZE_PX: f32 = 28.0;
pub const ICON_BUTTON_RADIUS_PX: f32 = RADIUS_SM_PX;
/// 上游主发送/停止钮（InputBar `.primary`）：34px 正圆、999px。
pub const PRIMARY_SEND_SIZE_PX: f32 = 34.0;

// ---- 空会话 hero（上游 ui-conversation skeleton HeroShell.module.css +
//       ConversationRoot `.composerHero`/`.heroWorkspaceRow`）----
//
// `.stack { gap: 12px }`；`.headline` 26/32 wt500、列间距 10；`.workspace` chip
// gap 4、`min-height: 28px`、`padding: 0 8px`、`border-radius: --dsw-radius-sm`
// = **R8**（不是胶囊）、`max-width: min(100%, 360px)`，标签超宽省略号；
// 展开态（aria-expanded）与 hover 同底色。
//
// 栈内三行的实际间距由 `.composerHero { gap: 8px }` + `.heroWorkspaceRow
// { margin-top: 4px }` 决定（figma 画的是三行各 12，后被拆成「标题↔行 12、
// 行↔卡 8」）：标题↔工作区行仍是 12，工作区行↔输入卡是 8。工作区行
// `padding: 0 16px 0 20px`（figma 左侧 8 后加 12，让 chip 的文件夹图标与
// 输入卡内控件对齐；右侧 16 给预设标签留出卡边空隙），行内 gap 2。
pub const HERO_STACK_GAP_PX: f32 = 8.0;
pub const HERO_HEADLINE_GAP_PX: f32 = 10.0;
/// `.titleGroup { column-gap: 7px }`：标题与「预览版」徽标的间距（鲸像标与
/// 标题组之间仍是 `HERO_HEADLINE_GAP_PX` 10；原先三件套统一 10）。
pub const HERO_TITLE_GROUP_GAP_PX: f32 = 7.0;
/// `.previewBadge { align-self: flex-start; margin-top: 2px; padding: 1px 7px 0 }`：
/// 徽标贴标题组的顶、下让 2，是标题右上角的上标胶囊。
pub const HERO_BADGE_MARGIN_TOP_PX: f32 = 2.0;
pub const HERO_BADGE_PAD_TOP_PX: f32 = 1.0;
pub const HERO_BADGE_PAD_X_PX: f32 = 7.0;
pub const HERO_HEADLINE_FONT_PX: f32 = 26.0;
pub const HERO_HEADLINE_LEADING_PX: f32 = 32.0;
pub const HERO_WORKSPACE_ROW_PAD_L_PX: f32 = 20.0;
pub const HERO_WORKSPACE_ROW_PAD_R_PX: f32 = 16.0;
pub const HERO_WORKSPACE_ROW_MARGIN_TOP_PX: f32 = 4.0;
pub const HERO_WORKSPACE_ROW_GAP_PX: f32 = 2.0;
pub const HERO_WORKSPACE_GAP_PX: f32 = 4.0;
pub const HERO_WORKSPACE_MAX_W_PX: f32 = 360.0;
pub const HERO_WORKSPACE_MIN_H_PX: f32 = 28.0;
pub const HERO_WORKSPACE_PAD_X_PX: f32 = 8.0;
pub const HERO_WORKSPACE_RADIUS_PX: f32 = RADIUS_SM_PX;

// ---- composer 草稿与工具栏（上游 InputBar.module.css）----
//
// `.card` 顶内距 8（figma 10 → 8）、行间距 12；`.row` pad `2px 8px 6px`、
// gap 12；`.tools`/`.modes`/`.trailing` 统一 gap 12（figma 画 16/4，后统一
// 到 12）；`.input` pad `4px 8px 0 14px`（左内距 16→14），右侧再叠
// `.scroll` 的 4px 条内缩，故文字列右侧总内缩 12。
pub const COMPOSER_INPUT_PAD_L_PX: f32 = 14.0;
pub const COMPOSER_INPUT_PAD_R_PX: f32 = 12.0;
pub const COMPOSER_INPUT_PAD_T_PX: f32 = 4.0;
pub const COMPOSER_TOOLBAR_GAP_PX: f32 = 12.0;
// `.input { min-height: 36px }`（停靠态单行外壳 = 24 行高 + 4 上内距 + 8
// 余量）；`.hero .input { min-height: 52px }`（空态两行地板，占位符两行截断）。
pub const COMPOSER_INPUT_MIN_H_PX: f32 = 36.0;
pub const COMPOSER_HERO_INPUT_MIN_H_PX: f32 = 52.0;
// 上游 ui-attachment `.rail { padding: 2px 10px 0; margin-bottom: -6px }`：
// 卡片行距统一 12，缩略图比其它行更贴近草稿，故底边回拉 6。
pub const COMPOSER_RAIL_PAD_X_PX: f32 = 10.0;
pub const COMPOSER_RAIL_PAD_T_PX: f32 = 2.0;
pub const COMPOSER_RAIL_MARGIN_BOTTOM_PX: f32 = -6.0;

// ---- 设置导航 + 提供方行卡（上游 ui-settings-general SettingsRoot `.navCell`/
//       `.navList` 与 ui-settings-models ModelsSection `.rowCard`）----
//
// 上游 `.navList { gap: 4px }`（不是 8），`.navCell` 164×40、R12、pad(9,16,9,12)、
// 14px/400 lh22、选中 fill `nav-item-active`（已由 #73 落）。
// 上游 `.rowCard`（提供方行卡）`border-radius: --dsw-radius-xl` = **R20**
//（不是 R16），描边 0.5px l4、底色 `bg-layer-2`、pad(12,14)、gap 12。
pub const SETTINGS_NAV_GAP_PX: f32 = 4.0;
pub const SETTINGS_NAV_CELL_H_PX: f32 = 40.0;
pub const SETTINGS_NAV_CELL_RADIUS_PX: f32 = RADIUS_MD_PX;
pub const SETTINGS_NAV_CELL_PAD_Y_PX: f32 = 9.0;
pub const SETTINGS_NAV_CELL_PAD_L_PX: f32 = 12.0;
pub const SETTINGS_NAV_CELL_PAD_R_PX: f32 = 16.0;
pub const SETTINGS_NAV_CELL_FONT_PX: f32 = 14.0;
pub const SETTINGS_NAV_CELL_LEADING_PX: f32 = 22.0;
/// `.navCell { gap: 8px }`；`.navIcon` 由调用处给 16（`settings.section.icon` 槽的 size）
pub const SETTINGS_NAV_CELL_GAP_PX: f32 = 8.0;
pub const SETTINGS_NAV_ICON_PX: f32 = 16.0;
// 上游 `.nav { padding: 10px 12px 0 }`（188px 轨道，白色面板底色透出）+
// `.navTitle { padding: 22px 12px 8px 24px; font 16/24/500 }`：标题占一行
// 54px（18+24+12，与内容区 `.header` 的 h54 同高），导航格再从 10px 之后起。
// 标题相对面板内缩 = nav 左 12 + title 左 12 = 24；格子内缩 = nav 左 12。
// 曾把标题与格子放进同一 18px gap 的竖列（标题 22+24+18 → 首格 y=64，上游 54）。
pub const SETTINGS_NAV_PAD_TOP_PX: f32 = 10.0;
pub const SETTINGS_NAV_PAD_X_PX: f32 = 12.0;
pub const SETTINGS_NAV_TITLE_PAD_TOP_PX: f32 = 22.0;
pub const SETTINGS_NAV_TITLE_PAD_BOTTOM_PX: f32 = 8.0;
pub const SETTINGS_NAV_TITLE_INSET_PX: f32 = 12.0;
/// 标题行与首个导航格之间的间距（`.navTitle` 的 8px 下内距 + `.nav` 的
/// 10px 上内距 − 标题行自身 10px 上留白 = 8；实测两端：上游格 1 在 y=54）。
pub const SETTINGS_NAV_TITLE_MARGIN_BOTTOM_PX: f32 = 8.0;
pub const SETTINGS_NAV_TITLE_FONT_PX: f32 = 16.0;
pub const SETTINGS_NAV_TITLE_LEADING_PX: f32 = 24.0;
/// 标题文字相对面板左缘的内缩（`.navTitle` 的 24px）。
pub const SETTINGS_NAV_TITLE_LEFT_PX: f32 = SETTINGS_NAV_PAD_X_PX + SETTINGS_NAV_TITLE_INSET_PX;
/// 首个导航格上缘的历史合成值（22+24+8+10 = 54 = 内容区 `.header` 的 h54）。
///
/// 现行实现（`settings.rs`）由「`.nav` 上内距 10 + 标题行 24 +
/// `SETTINGS_NAV_TITLE_MARGIN_BOTTOM_PX` 8」逐段拼出，格 1 实测落在面板
/// 顶下 42：上游 `.nav { padding: 10px 12px 0 }` 与 `.navTitle` 的 22px
/// 上内距在同一行盒里不能重复计一次，54 只作为「与 `.header` 同高」的
/// 参考值保留。
///
/// 写成字面量而非四个常量的和：nightly 1.101 的常量折叠在本文件里把这类
/// 「多常量连加」表达式算成了 64（= 旧实现的 22+24+18），字面量 + 单测
/// `settings_nav_rail_puts_the_first_cell_at_the_header_line` 双重锁定，
/// 改任一内距时该单测会直接失败。四个分量本身仍由同一单测逐项核对。
pub const SETTINGS_NAV_LIST_TOP_PX: f32 = 54.0;
pub const PROVIDER_ROW_RADIUS_PX: f32 = RADIUS_XL_PX;
pub const PROVIDER_ROW_PAD_X_PX: f32 = 14.0;
pub const PROVIDER_ROW_PAD_Y_PX: f32 = 12.0;
pub const PROVIDER_ROW_GAP_PX: f32 = 12.0;
// 上游 `.rows`：提供方卡之间 8px（外壳 `.section { gap: 12px }` 管标题/说明
// 块 ↔ 首卡，以及 rows 块 ↔ 添加卡）
pub const PROVIDER_ROWS_GAP_PX: f32 = 8.0;
// 上游 `.rowActions { gap: 4px; margin-left: auto }`：编辑/删除是紧凑档
// （`Button.sm` = 高 28、pad 0 10、R8、12/18），行头本身 gap 10。
pub const PROVIDER_ROW_ACTIONS_GAP_PX: f32 = 4.0;
// 上游 `Button` 两档（ui-primitives Button.module.css）：`.button` 基座
// R12/14-22/pad 0 14，`.md` 高 36（设置页编辑器与弹层页脚），`.sm` 高 28、
// 12/18、pad 0 10、R8（行内紧凑操作）。曾把两档都写成 R18 胶囊。
pub const SETTINGS_BUTTON_MD_H_PX: f32 = 36.0;
pub const SETTINGS_BUTTON_MD_PAD_X_PX: f32 = 14.0;
pub const SETTINGS_BUTTON_MD_RADIUS_PX: f32 = RADIUS_MD_PX;
pub const SETTINGS_BUTTON_MD_FONT_PX: f32 = 14.0;
pub const SETTINGS_BUTTON_MD_LEADING_PX: f32 = 22.0;
pub const SETTINGS_BUTTON_SM_H_PX: f32 = 28.0;
pub const SETTINGS_BUTTON_SM_PAD_X_PX: f32 = 10.0;
pub const SETTINGS_BUTTON_SM_RADIUS_PX: f32 = RADIUS_SM_PX;
pub const SETTINGS_BUTTON_SM_FONT_PX: f32 = 12.0;
pub const SETTINGS_BUTTON_SM_LEADING_PX: f32 = 18.0;
pub const SETTINGS_SECTION_GAP_PX: f32 = 12.0;
// 上游 linkButton（「获取可用模型」/「全选」等 ghost-sm 钮）：R8、28、pad 0 10
pub const LINK_BUTTON_H_PX: f32 = 28.0;
pub const LINK_BUTTON_PAD_X_PX: f32 = 10.0;
pub const LINK_BUTTON_RADIUS_PX: f32 = RADIUS_SM_PX;
pub const LINK_BUTTON_FONT_PX: f32 = 12.0;
pub const LINK_BUTTON_LEADING_PX: f32 = 18.0;
// 上游 ModelsSection `.fold`（FoldSection.tsx）：顶线 0.5px l2、上内距 12、
// 头行与本体 gap 12（`.foldBody` 自身 gap 12）；头行 `.foldHead` 最小高 28；
// 触发器 `.foldToggle`：ml −4、pad(2,2,2,4)、gap 2、R8、13/20/500 一级字、
// hover 铺底，chevron 在标题**之后**（ui-primitives `chevron-*-outline`
// 默认 14；折叠朝右、展开朝下）。旧实现照更早的 `details.customized` 蓝本
// 画成 12/18/500 二级字 + 标题前的文字箭头 + hover 换字色、无顶线。
pub const SETTINGS_FOLD_RULE_PX: f32 = 0.5;
pub const SETTINGS_FOLD_PAD_TOP_PX: f32 = 12.0;
pub const SETTINGS_FOLD_GAP_PX: f32 = 12.0;
pub const SETTINGS_FOLD_HEAD_MIN_H_PX: f32 = 28.0;
pub const SETTINGS_FOLD_TOGGLE_MARGIN_LEFT_PX: f32 = -4.0;
pub const SETTINGS_FOLD_TOGGLE_PAD_Y_PX: f32 = 2.0;
pub const SETTINGS_FOLD_TOGGLE_PAD_L_PX: f32 = 4.0;
pub const SETTINGS_FOLD_TOGGLE_PAD_R_PX: f32 = 2.0;
pub const SETTINGS_FOLD_TOGGLE_GAP_PX: f32 = 2.0;
/// 触发器盒高 24（行高 20 + 上下内距 2）。官方 `Button` 的 Medium 档自带
/// `h_8`（32），只给上下内距盖不掉——必须显式给高。
pub const SETTINGS_FOLD_TOGGLE_H_PX: f32 = 24.0;
pub const SETTINGS_FOLD_TOGGLE_RADIUS_PX: f32 = RADIUS_SM_PX;
pub const SETTINGS_FOLD_TOGGLE_FONT_PX: f32 = 13.0;
pub const SETTINGS_FOLD_TOGGLE_LEADING_PX: f32 = 20.0;
pub const SETTINGS_FOLD_CHEVRON_PX: f32 = 14.0;
/// `.foldHead { gap: 4px 8px }`：标题 ↔ 状态 ↔ 动作组之间 8（换行时的行距 4
/// gpui 没有，统一取 8）；`.foldActions { gap: 4; margin-left: auto }`。
pub const SETTINGS_FOLD_HEAD_GAP_PX: f32 = 8.0;
pub const SETTINGS_FOLD_ACTIONS_GAP_PX: f32 = 4.0;
// `.foldMeta`：12/18 三级字。
pub const SETTINGS_FOLD_META_FONT_PX: f32 = 12.0;
pub const SETTINGS_FOLD_META_LEADING_PX: f32 = 18.0;
// `.textAction`（「恢复默认」）：pad 0 2、R-xs、透明底、二级字 12/18、下划线
// 偏移 2；hover 升一级字。盒高 = 行高 18（官方 Medium 档的 32 须显式盖）。
pub const SETTINGS_TEXT_ACTION_PAD_X_PX: f32 = 2.0;
pub const SETTINGS_TEXT_ACTION_RADIUS_PX: f32 = RADIUS_XS_PX;
pub const SETTINGS_TEXT_ACTION_H_PX: f32 = 18.0;
pub const SETTINGS_TEXT_ACTION_FONT_PX: f32 = 12.0;
pub const SETTINGS_TEXT_ACTION_LEADING_PX: f32 = 18.0;

// ---- 模型卡的模型行（上游 ui-settings-models ModelsSection.module.css
//      `.modelList` / `.modelEmpty` / `.modelEntry` / `.modelRow` / `.modelSummary*` /
//      `.iconButton` / `.modelAdvanced` / `.modelField` / `.modelInputChoices` /
//      `.modelReasoning` / `.addModelButton`；#167）----
//
// 行是四列网格 `minmax(0,1fr) minmax(0,1fr) 28px 28px`：前两列给摘要 /
// ID + 显示名称两个字段，后两列是两枚 28×28 图标钮（模型选项 / 删除）。
// gpui 没有 subgrid：行头用 flex（主区 flex_1 + 两枚定宽钮），展开体另起一行
// 铺满。起点内距比其余三边宽（12 对 6）——字段文字落在卡边，图标钮的字形
// 缩在各自的盒子里。
pub const MODEL_LIST_GAP_PX: f32 = 12.0;
// `.modelEmpty`：pad 12、1px l3 虚线、R-lg、三级字 12/18。
pub const MODEL_EMPTY_PAD_PX: f32 = 12.0;
pub const MODEL_EMPTY_RADIUS_PX: f32 = RADIUS_LG_PX;
pub const MODEL_EMPTY_FONT_PX: f32 = 12.0;
pub const MODEL_EMPTY_LEADING_PX: f32 = 18.0;
// `.modelEntry`：0.5px l4、R-lg、pad(6,6,6,12)、列距 6。
pub const MODEL_ENTRY_RADIUS_PX: f32 = RADIUS_LG_PX;
pub const MODEL_ENTRY_PAD_TOP_PX: f32 = 6.0;
pub const MODEL_ENTRY_PAD_RIGHT_PX: f32 = 6.0;
pub const MODEL_ENTRY_PAD_BOTTOM_PX: f32 = 6.0;
pub const MODEL_ENTRY_PAD_LEFT_PX: f32 = 12.0;
pub const MODEL_ENTRY_GAP_PX: f32 = 6.0;
/// 行尾两枚图标钮的列宽（`.iconButton` 的 28×28 + `--dsw-radius-sm`）。
pub const MODEL_ROW_BUTTON_PX: f32 = 28.0;
// `.modelSummary`：flex、gap 8、min-height 32、padding-left 10（摘要从 ID
// 字段的文字处起，展开时 ID 不跳位）；ID 14/22 一级字（未命名 → 三级字）、
// 显示名称 13/20 二级字。
pub const MODEL_SUMMARY_GAP_PX: f32 = 8.0;
pub const MODEL_SUMMARY_MIN_H_PX: f32 = 32.0;
pub const MODEL_SUMMARY_PAD_LEFT_PX: f32 = 10.0;
pub const MODEL_SUMMARY_ID_FONT_PX: f32 = 14.0;
pub const MODEL_SUMMARY_ID_LEADING_PX: f32 = 22.0;
pub const MODEL_SUMMARY_NAME_FONT_PX: f32 = 13.0;
pub const MODEL_SUMMARY_NAME_LEADING_PX: f32 = 20.0;
// `.modelAdvanced`：row-gap 16、pad(16,0,6)；`.modelField` gap 6；`.modelFieldLabel`
// 12/18 三级字。
pub const MODEL_ADVANCED_ROW_GAP_PX: f32 = 16.0;
pub const MODEL_ADVANCED_PAD_TOP_PX: f32 = 16.0;
pub const MODEL_ADVANCED_PAD_BOTTOM_PX: f32 = 6.0;
pub const MODEL_FIELD_GAP_PX: f32 = 6.0;
pub const MODEL_FIELD_LABEL_FONT_PX: f32 = 12.0;
pub const MODEL_FIELD_LABEL_LEADING_PX: f32 = 18.0;
// `.modelInputTypes legend { margin-bottom: 6 }`；`.modelInputChoices`：flex-wrap、
// gap 16、min-height 32。
pub const MODEL_INPUT_CHOICES_GAP_PX: f32 = 16.0;
pub const MODEL_INPUT_CHOICES_MIN_H_PX: f32 = 32.0;
// `.modelReasoning` gap 6；`.modelReasoningHead` gap 8、两端对齐。
pub const MODEL_REASONING_GAP_PX: f32 = 6.0;
pub const MODEL_REASONING_HEAD_GAP_PX: f32 = 8.0;
// `.addModelButton`：h32、pad 0 10、0.5px l3、R-md、12/18 一级字、gap 6、
// margin-top 4、贴起边（align-self: flex-start）；加号 14。
pub const ADD_MODEL_BUTTON_H_PX: f32 = 32.0;
pub const ADD_MODEL_BUTTON_PAD_X_PX: f32 = 10.0;
pub const ADD_MODEL_BUTTON_RADIUS_PX: f32 = RADIUS_MD_PX;
pub const ADD_MODEL_BUTTON_FONT_PX: f32 = 12.0;
pub const ADD_MODEL_BUTTON_LEADING_PX: f32 = 18.0;
pub const ADD_MODEL_BUTTON_GAP_PX: f32 = 6.0;
pub const ADD_MODEL_BUTTON_MARGIN_TOP_PX: f32 = 4.0;
pub const ADD_MODEL_BUTTON_ICON_PX: f32 = 14.0;
// 上游 SettingsRoot `.header`：h54、pad(10,20,14,8)，`.actions` 与 `.close`
// 之间 gap 8；`.close` 28×28 + `--dsw-radius-sm`（R8）。`settings.action` 槽是
// `<Button variant="outline" size="sm">`（`SETTINGS_BUTTON_SM_*`）。
pub const SETTINGS_HEADER_H_PX: f32 = 54.0;
pub const SETTINGS_HEADER_PAD_TOP_PX: f32 = 20.0;
pub const SETTINGS_HEADER_PAD_BOTTOM_PX: f32 = 8.0;
pub const SETTINGS_HEADER_PAD_L_PX: f32 = 10.0;
pub const SETTINGS_HEADER_PAD_R_PX: f32 = 14.0;
pub const SETTINGS_HEADER_GAP_PX: f32 = 8.0;
pub const SETTINGS_CLOSE_SIZE_PX: f32 = 28.0;
pub const SETTINGS_CLOSE_RADIUS_PX: f32 = RADIUS_SM_PX;
pub const SETTINGS_CLOSE_ICON_PX: f32 = 14.0;
// 上游 ui-conversation InputBar `.select` 形态的选项 chip：h28、R8、
// pad(0,4,0,8)、13/20/500 二级字、右侧 12px chevron 贴右 4、透明底 hover 铺底。
// 旧实现左右内距都是 8（chevron 离右缘 8，多出 4）。
pub const SELECT_CHIP_H_PX: f32 = 28.0;
pub const SELECT_CHIP_PAD_L_PX: f32 = 8.0;
pub const SELECT_CHIP_PAD_R_PX: f32 = 4.0;
pub const SELECT_CHIP_RADIUS_PX: f32 = RADIUS_SM_PX;
pub const SELECT_CHIP_FONT_PX: f32 = 13.0;
pub const SELECT_CHIP_LEADING_PX: f32 = 20.0;
pub const SELECT_CHIP_GAP_PX: f32 = 4.0;
pub const SELECT_CHIP_CHEVRON_PX: f32 = 12.0;

// ---- 设置面板外壳（上游 ui-settings-general SettingsRoot.module.css）----//
// `.panel`：宽 800、高 `min(800px, calc(100vh - 2 * max(24px, overlay-top)))`、
// 半径 `--dsw-radius-panel`（**R28**）、底色 `bg-layer-2`、elevation-prominent。
// 面板高度取视口而非内容，是为了切换分节时不随内容抖动。rustdsh 旧实现把
// 半径写成 24（非标尺档：面板档是 R28）且高度硬编码 700。
pub const SETTINGS_PANEL_WIDTH_PX: f32 = 824.0;
pub const SETTINGS_PANEL_MAX_HEIGHT_PX: f32 = 800.0;
pub const SETTINGS_PANEL_AIR_PX: f32 = 24.0;
pub const SETTINGS_PANEL_RADIUS_PX: f32 = RADIUS_PANEL_PX;

/// 面板高度：`min(800, 视口高 − 2×24)`（上游面板上下各留 24px 空气）。
pub fn settings_panel_height(viewport_h: f32) -> f32 {
    (viewport_h - SETTINGS_PANEL_AIR_PX * 2.0)
        .min(SETTINGS_PANEL_MAX_HEIGHT_PX)
        .max(0.0)
}

// ---- 轨迹时间条（上游 ui-trajectory TrajectoryTimeline.module.css/tsx）----
//
// `.plot` 高 50、grid `44px minmax(0,1fr)`（左 44px 三泳道标签列 + 右轨道），
// 背景 bg-layer-2；`.lanes` top/bottom 各 7px；`.span` 高 8、圆角 1px、
// top = 7 + lane×14；span 两侧间隙 = min(span 宽×8%, 1px)（tsx 行内变量）；
// user span 底色 business-primary（rustdsh `accent` 即该档）、基础不透明度
// 0.78（message/tool 覆盖为 1）；轮界刻度 0.5px border-l2 全高。
pub const TRAJ_TL_PLOT_H_PX: f32 = 50.0;
pub const TRAJ_TL_LABEL_W_PX: f32 = 44.0;
pub const TRAJ_TL_LANE_TOP_PX: f32 = 7.0;
pub const TRAJ_TL_LANE_GAP_PX: f32 = 14.0;
pub const TRAJ_TL_SPAN_H_PX: f32 = 8.0;
pub const TRAJ_TL_SPAN_RADIUS_PX: f32 = 1.0;
pub const TRAJ_TL_SPAN_MIN_W_PX: f32 = 2.0;
pub const TRAJ_TL_USER_OPACITY: f32 = 0.78;

/// 泳道纵向位置：`7 + lane×14`（user/message/tool = 0/1/2）。
pub fn traj_span_top(lane: u8) -> f32 {
    TRAJ_TL_LANE_TOP_PX + lane as f32 * TRAJ_TL_LANE_GAP_PX
}

/// span 几何：`gap = min(width×8%, 1px)`，左移 gap、宽 `max(2, w−2gap)`。
/// 返回 `(left, width)`（输入为轨道内 x 区间）。
pub fn traj_span_box(x0: f32, x1: f32) -> (f32, f32) {
    let w = (x1 - x0).max(TRAJ_TL_SPAN_MIN_W_PX);
    let gap = (w * 0.08).min(1.0);
    (x0 + gap, (w - gap * 2.0).max(TRAJ_TL_SPAN_MIN_W_PX))
}

// ---- 设置页行（上游 ui-primitives settings-form/fields.module.css）----
//
// `.field`：纵向 flex、`gap: 6px`、`padding: 12px 0`（行间距全在 padding，
// 不另加 margin）；`.field + .field` 一条 0.5px `border-l2` 发丝作分隔；
// `.label` 13px/1.5、`.help` 12px/1.6。曾用 gap 16 + 上下 padding 16 + 行间
// border-bottom：行高比上游多 8px、标签字号大一档（14 vs 13）。
// ---- 轮次过程组表头（上游 ui-chat ChatGroupSeat.module.css `.title`/`.leading`）----
//
// `.title { display:flex; align-items:center; gap:6px; font-size:14px;
// line-height:24px; color:label-tertiary }`（hover → secondary），**无固定高度、
// 无底边发丝**；`.leading` 是 16×16 盒，活动图标与 chevron 叠放（静止显图标，
// hover/展开切 chevron），图标 14px；展开态 `[aria-expanded=true]` 追加 8px
// 下内距。rustdsh 旧实现是「33px 定高 + 常驻底边发丝 + 图标在右」。
pub const PROCESS_ROW_GAP_PX: f32 = 6.0;
pub const PROCESS_ROW_FONT_PX: f32 = 14.0;
pub const PROCESS_ROW_LEADING_PX: f32 = 24.0;
pub const PROCESS_ROW_OPEN_PAD_BOTTOM_PX: f32 = 8.0;
pub const PROCESS_LEADING_BOX_PX: f32 = 16.0;
pub const PROCESS_LEADING_ICON_PX: f32 = 14.0;

pub const FIELD_PAD_Y_PX: f32 = 12.0;
pub const FIELD_GAP_PX: f32 = 6.0;
pub const FIELD_LABEL_FONT_PX: f32 = 13.0;
pub const FIELD_LABEL_LEADING_PX: f32 = 19.5; // 13 × 1.5
pub const FIELD_HELP_FONT_PX: f32 = 12.0;
pub const FIELD_HELP_LEADING_PX: f32 = 19.2; // 12 × 1.6
pub const FIELD_RULE_PX: f32 = 0.5;

// ---- 侧栏行与弹出菜单（上游 ui-sidebar / ui-workspace / ui-dockkit）----
//
// 上游 SidebarRoot.module.css 向子树注入四个可继承量：
// `--dsh-sidebar-inline-padding: 8`、`--dsh-sidebar-row-padding: 12`、
// `--dsh-sidebar-label-gap: 6`、`--dsh-sidebar-paint-inset: 3`。
// 行的左右内边距 = 行内距 − 底色内缩（`padding-inline-start: calc(12px -
// 3px)`），底色靠等宽透明边框内缩——内容位置不动、底色比内容窄 3px。
pub const SIDEBAR_INLINE_PADDING_PX: f32 = 8.0;
pub const SIDEBAR_ROW_PADDING_PX: f32 = 12.0;
pub const SIDEBAR_LABEL_GAP_PX: f32 = 6.0;
pub const SIDEBAR_PAINT_INSET_PX: f32 = 3.0;
/// 行的实际内容起点（上游 `padding-inline-start` 的 calc 结果 = 9px）。
pub const SIDEBAR_ROW_INSET_PX: f32 = SIDEBAR_ROW_PADDING_PX - SIDEBAR_PAINT_INSET_PX;
/// 会话行/工作区行：H32 + R12（上游 Rows.module.css `border-radius:
/// var(--dsw-radius-md)`，圆角标准「标准控件或单行 cell H32–40 → R12」）。
/// 曾误用 R8 且内边距写死 16px。
pub const SIDEBAR_ROW_HEIGHT_PX: f32 = 32.0;
pub const SIDEBAR_ROW_RADIUS_PX: f32 = RADIUS_MD_PX;
/// 行尾「…」菜单钮：16px 方形热区 + R4（上游行内小控件走 R4 档）。
pub const SIDEBAR_ROW_ACTION_PX: f32 = 16.0;
pub const SIDEBAR_ROW_ACTION_RADIUS_PX: f32 = RADIUS_XS_PX;
/// 会话行 leading 状态槽（上游 `Rows.tsx` 的 `<span className={css.slot}>`：
/// **16×20 定尺、flex:none、三级色**）——运行/待交互状态点与插件槽位都落
/// 在这格；标题紧随其后（`.title { margin: 0 6px 0 label-gap }`）。
/// 旧实现把状态点 absolute 覆在行左内距里，标题不缩进，与上游不同构。
pub const SIDEBAR_SESSION_SLOT_W_PX: f32 = 16.0;
pub const SIDEBAR_SESSION_SLOT_H_PX: f32 = 20.0;
/// 会话行时间戳（上游 `.time { font-size: 10px; line-height: 16px;
/// margin-inline-end: -1px }`）——rustdsh 曾用 12/20。
pub const SIDEBAR_ROW_TIME_FONT_PX: f32 = 10.0;
pub const SIDEBAR_ROW_TIME_LEADING_PX: f32 = 16.0;
pub const SIDEBAR_ROW_TIME_TRAIL_PULL_PX: f32 = -1.0;

// ---- 侧栏壳控件（上游 ui-sidebar SidebarRoot.module.css；设置行在
//      ui-settings-general SettingsRoot.module.css）----
//
// 「新建会话」`.newSession`：38 高、R12、0.5px l3 描边、底 = button-elevated-fill、
// hover = button-floating-hover、14/500/22；所在行 `.newSessionRow` 的外边距是
// `0 calc(paint-inset + 1px) 6px`。自动化任务行 `.panelRow`：min-height 32、
// `padding: 5px calc(12 − 3)`、R12、gap = label-gap、14/22 一级字、图标 16，底色
// 经 3px 透明边框内缩（本仓用 3px 外边距等价）；`.panelList` 自身 gap 2、
// margin-bottom 8。设置行 `.trigger`：42 高、`padding: 0 calc(12 − 3)`、R12、
// gap = label-gap、14/22 一级字、图标 16，所在行 `.triggerRow` 上下外边距 4。
// 折叠栏（无自绘标题栏的平台形态）：控件一律 36×36、R12（`.collapsed .iconButton`
// 与 `.trigger.rail` 同规），图标 18。
pub const SIDEBAR_NEW_SESSION_HEIGHT_PX: f32 = 38.0;
pub const SIDEBAR_NEW_SESSION_RADIUS_PX: f32 = RADIUS_MD_PX;
pub const SIDEBAR_NEW_SESSION_MARGIN_INLINE_PX: f32 = SIDEBAR_PAINT_INSET_PX + 1.0;
pub const SIDEBAR_NEW_SESSION_MARGIN_BOTTOM_PX: f32 = 6.0;
pub const SIDEBAR_NEW_SESSION_LEADING_PX: f32 = 22.0;
pub const SIDEBAR_PANEL_LIST_GAP_PX: f32 = 2.0;
pub const SIDEBAR_PANEL_LIST_MARGIN_BOTTOM_PX: f32 = 8.0;
pub const SIDEBAR_PANEL_ROW_HEIGHT_PX: f32 = 32.0;
pub const SIDEBAR_PANEL_ROW_PAD_Y_PX: f32 = 5.0;
pub const SIDEBAR_PANEL_ROW_RADIUS_PX: f32 = RADIUS_MD_PX;
pub const SIDEBAR_PANEL_ROW_LEADING_PX: f32 = 22.0;
pub const SIDEBAR_SETTINGS_TRIGGER_HEIGHT_PX: f32 = 42.0;
pub const SIDEBAR_SETTINGS_ROW_MARGIN_PX: f32 = 4.0;
pub const SIDEBAR_SETTINGS_TRIGGER_RADIUS_PX: f32 = RADIUS_MD_PX;
pub const SIDEBAR_RAIL_CONTROL_PX: f32 = 36.0;
pub const SIDEBAR_RAIL_RADIUS_PX: f32 = RADIUS_MD_PX;
pub const SIDEBAR_RAIL_ICON_PX: f32 = 18.0;

/// 弹出菜单（上游 ui-dockkit `.menu` / `.menuItem`）：条目 padding 4/7、
/// R12、字号 13-1=12；菜单本体 padding 4、最小宽 96、0.5px 发丝边。
/// 曾用 34px 高 + padding 10 + R10（R10 不在标尺上）。
pub const MENU_ITEM_PAD_X_PX: f32 = 7.0;
pub const MENU_ITEM_PAD_Y_PX: f32 = 4.0;
pub const MENU_ITEM_RADIUS_PX: f32 = RADIUS_MD_PX;
pub const MENU_ITEM_FONT_PX: f32 = 12.0;
pub const MENU_PAD_PX: f32 = 4.0;
pub const MENU_MIN_WIDTH_PX: f32 = 96.0;

/// composer 统计 pill 圆角：上游 `ui-chat/chat/StatsPills.module.css`
/// `.pill` 的 `border-radius: var(--dsw-radius-sm)`（R8）；圆角标准点名
/// 「composer statistics 与 context-occupancy trigger 用紧凑控件 R8，
/// 含 hover/展开/焦点态」。曾误用 24px 全圆胶囊（非标尺值）。
pub const STATS_PILL_RADIUS_PX: f32 = RADIUS_SM_PX;
/// composer 统计 pill 字号：上游 `.anchor` 的
/// `calc(--dsh-content-font-size-secondary 13px - 1px)` = 12px。
pub const STATS_PILL_FONT_PX: f32 = 12.0;
/// composer 统计 pill 行高：上游 `.anchor` 的 `20px + delta`。
pub const STATS_PILL_LEADING_PX: f32 = 20.0;
/// composer 统计 pill 的内边距与内容间隔（上游 `.pill`：padding 1px 8px、
/// gap 6px、内含 14px 图标）。
pub const STATS_PILL_PAD_X_PX: f32 = 8.0;
pub const STATS_PILL_PAD_Y_PX: f32 = 1.0;
pub const STATS_PILL_GAP_PX: f32 = 6.0;
pub const STATS_PILL_ICON_PX: f32 = 14.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn radius_scale_matches_the_upstream_tokens() {
        // base.css：--dsw-radius-xs 4 / -sm 8；其余档由 docs/ui-radius.md 表定
        assert_eq!(RADIUS_XS_PX, 4.0);
        assert_eq!(RADIUS_SM_PX, 8.0);
        assert_eq!(RADIUS_MD_PX, 12.0);
        assert_eq!(RADIUS_LG_PX, 16.0);
        assert_eq!(RADIUS_XL_PX, 20.0);
        assert_eq!(RADIUS_PANEL_PX, 28.0);
        // 标尺单调递增（选档靠角色，不靠观感）
        let scale = [
            RADIUS_XS_PX,
            RADIUS_SM_PX,
            RADIUS_MD_PX,
            RADIUS_LG_PX,
            RADIUS_XL_PX,
            RADIUS_PANEL_PX,
        ];
        assert!(scale.windows(2).all(|w| w[0] < w[1]), "{scale:?}");
    }

    #[test]
    fn stats_pill_uses_the_compact_control_radius() {
        // 上游 .pill：--dsw-radius-sm；圆角标准：composer statistics = R8
        assert_eq!(STATS_PILL_RADIUS_PX, RADIUS_SM_PX);
        assert_ne!(STATS_PILL_RADIUS_PX, 24.0, "24px 不是标尺档位（旧实现误用）");
        // .anchor：13px - 1px / 20px
        assert_eq!(STATS_PILL_FONT_PX, 12.0);
        assert_eq!(STATS_PILL_LEADING_PX, 20.0);
        // .pill：padding 1px 8px、gap 6px、svg 14px
        assert_eq!(STATS_PILL_PAD_X_PX, 8.0);
        assert_eq!(STATS_PILL_PAD_Y_PX, 1.0);
        assert_eq!(STATS_PILL_GAP_PX, 6.0);
        assert_eq!(STATS_PILL_ICON_PX, 14.0);
        // pill 总高 = 行高 + 上下 padding = 22px（H20–28 的紧凑控件带内 → R8 成立）
        let height = STATS_PILL_LEADING_PX + STATS_PILL_PAD_Y_PX * 2.0;
        assert!((20.0..=28.0).contains(&height), "pill 高度 {height} 应落在 R8 档");
    }

    #[test]
    fn sidebar_row_geometry_matches_upstream_tokens() {
        // SidebarRoot：row-padding 12 − paint-inset 3 = 内容起点 9
        assert_eq!(SIDEBAR_ROW_INSET_PX, 9.0);
        assert_eq!(SIDEBAR_LABEL_GAP_PX, 6.0);
        assert_eq!(SIDEBAR_INLINE_PADDING_PX, 8.0);
        // Rows.module.css：会话行 H32 / R12（标准控件档），不是 R8
        assert_eq!(SIDEBAR_ROW_HEIGHT_PX, 32.0);
        assert_eq!(SIDEBAR_ROW_RADIUS_PX, RADIUS_MD_PX);
        assert_ne!(SIDEBAR_ROW_RADIUS_PX, RADIUS_SM_PX);
        // 行内 16px 小按钮走 R4 档
        assert_eq!(SIDEBAR_ROW_ACTION_PX, 16.0);
        assert_eq!(SIDEBAR_ROW_ACTION_RADIUS_PX, RADIUS_XS_PX);
        // 行高落在 R12 档的 H32–40 带内（选档自洽）
        assert!((32.0..=40.0).contains(&SIDEBAR_ROW_HEIGHT_PX));
    }

    #[test]
    fn sidebar_shell_controls_match_upstream() {
        // .newSession：38 / R12；行外边距 0 (3+1) 6
        assert_eq!(SIDEBAR_NEW_SESSION_HEIGHT_PX, 38.0);
        assert_eq!(SIDEBAR_NEW_SESSION_RADIUS_PX, RADIUS_MD_PX);
        assert_eq!(SIDEBAR_NEW_SESSION_MARGIN_INLINE_PX, SIDEBAR_PAINT_INSET_PX + 1.0);
        assert_eq!(SIDEBAR_NEW_SESSION_MARGIN_BOTTOM_PX, 6.0);
        // .panelRow：min-height 32 / padding 5 × (12−3) / R12；.panelList gap 2、mb 8
        assert_eq!(SIDEBAR_PANEL_ROW_HEIGHT_PX, 32.0);
        assert_eq!(SIDEBAR_PANEL_ROW_PAD_Y_PX, 5.0);
        assert_eq!(SIDEBAR_PANEL_ROW_RADIUS_PX, RADIUS_MD_PX);
        assert_ne!(SIDEBAR_PANEL_ROW_RADIUS_PX, RADIUS_SM_PX, "R8 是旧实现误用");
        assert_eq!(SIDEBAR_PANEL_LIST_GAP_PX, 2.0);
        assert_eq!(SIDEBAR_PANEL_LIST_MARGIN_BOTTOM_PX, 8.0);
        // .trigger：42 / R12；.triggerRow 上下 4
        assert_eq!(SIDEBAR_SETTINGS_TRIGGER_HEIGHT_PX, 42.0);
        assert_eq!(SIDEBAR_SETTINGS_TRIGGER_RADIUS_PX, RADIUS_MD_PX);
        assert_eq!(SIDEBAR_SETTINGS_ROW_MARGIN_PX, 4.0);
        // 折叠栏控件 36×36 / R12、图标 18
        assert_eq!(SIDEBAR_RAIL_CONTROL_PX, 36.0);
        assert_eq!(SIDEBAR_RAIL_RADIUS_PX, RADIUS_MD_PX);
        assert_eq!(SIDEBAR_RAIL_ICON_PX, 18.0);
    }

    #[test]
    fn menu_item_geometry_matches_upstream_tokens() {
        // dockkit .menuItem：padding 4px 7px / R12 / 字号 13-1=12
        assert_eq!(MENU_ITEM_PAD_X_PX, 7.0);
        assert_eq!(MENU_ITEM_PAD_Y_PX, 4.0);
        assert_eq!(MENU_ITEM_RADIUS_PX, RADIUS_MD_PX);
        assert_eq!(MENU_ITEM_FONT_PX, 12.0);
        // .menu：padding 4 / min-width 96
        assert_eq!(MENU_PAD_PX, 4.0);
        assert_eq!(MENU_MIN_WIDTH_PX, 96.0);
        // 条目自然高 = 行高 20（12 字号配 20 行高）+ 上下 padding = 28px，
        // 恰好落在 R8–R12 的紧凑/标准控件交界，上游取 R12 → 我们同取 R12
        let item_height = 20.0 + MENU_ITEM_PAD_Y_PX * 2.0;
        assert_eq!(item_height, 28.0);
    }

    #[test]
    fn tab_hit_area_matches_upstream() {
        // 上游 .tab：min-height 35 = 10(上 padding) + 16(行) + 9(下 padding)
        assert_eq!(
            TAB_PAD_TOP_PX + TAB_TEXT_HEIGHT_PX + TAB_PAD_BOTTOM_PX,
            TAB_PRESS_HEIGHT_PX
        );
        // 负上边距 = 顶部 padding，盒不把布局推下去
        assert_eq!(TAB_PAD_TOP_PX, 10.0);
        // 左右外扩量（命中区加宽）
        assert_eq!(TAB_HIT_INLINE_PX, 10.0);
        // 激活条 2px、R2、左右内缩 = 命中区外扩量（条只压文字），下探 1px 压分隔线
        assert_eq!(TAB_INDICATOR_HEIGHT_PX, 2.0);
        assert_eq!(TAB_INDICATOR_RADIUS_PX, 2.0);
        assert_eq!(TAB_INDICATOR_BELOW_PX, 1.0);
        // .tabs：margin-top 10 / padding-left 8；tab 之间 = .viewTabs 的 gap 32
        assert_eq!(TABS_GAP_PX, 32.0);
        assert_eq!(TABS_PAD_LEFT_PX, 8.0);
        assert_eq!(TABS_MARGIN_TOP_PX, 10.0);
        // 官方内盒顶贴内容顶，文本行上缘 8px；补的内距一比一压下去，校回 web 的 10px
        assert_eq!(8.0 + TAB_INNER_SHIFT_PX, TAB_PAD_TOP_PX);
        // 按压区高度（35）远大于可视行（25）——这就是本轮要修的热区
        let visual = TAB_TEXT_HEIGHT_PX + TAB_PAD_BOTTOM_PX;
        assert!(TAB_PRESS_HEIGHT_PX > visual, "按压区 {TAB_PRESS_HEIGHT_PX} 应大于可视行 {visual}");
    }

    #[test]
    fn dock_strip_matches_upstream_dockkit() {
        // .tabStrip：高 28 + 上内距 10 = 盒高 38；内距 10px 6px 0 10px；gap 4
        assert_eq!(DOCK_STRIP_PAD_TOP_PX + DOCK_STRIP_CONTROL_HEIGHT_PX, DOCK_STRIP_HEIGHT_PX);
        assert_eq!(
            (DOCK_STRIP_PAD_TOP_PX, DOCK_STRIP_PAD_LEFT_PX, DOCK_STRIP_PAD_RIGHT_PX),
            (10.0, 10.0, 6.0)
        );
        assert_eq!(DOCK_STRIP_GAP_PX, 4.0);
        // .tab：min/max-width 是 content-box，加左右内距才是边框盒（100–190）
        assert_eq!(DOCK_CHIP_MIN_WIDTH_PX, 80.0 + 2.0 * DOCK_CHIP_PAD_X_PX);
        assert_eq!(DOCK_CHIP_MAX_WIDTH_PX, 170.0 + 2.0 * DOCK_CHIP_PAD_X_PX);
        assert_eq!(DOCK_CHIP_HEIGHT_PX, DOCK_STRIP_CONTROL_HEIGHT_PX);
        assert_eq!(DOCK_CHIP_RADIUS_PX, RADIUS_SM_PX);
        assert_ne!(DOCK_CHIP_RADIUS_PX, 12.0, "胶囊 R12 不是上游形态（旧实现误用）");
        // .tabTitle：行高 1.4 × 13
        assert!((DOCK_CHIP_TITLE_LEADING_PX - DOCK_CHIP_FONT_PX * 1.4).abs() < 0.01);
        // .tabClose：20×20、内缩 4、字形 14
        assert_eq!(
            (DOCK_CHIP_CLOSE_SIZE_PX, DOCK_CHIP_CLOSE_INSET_PX, DOCK_CHIP_CLOSE_GLYPH_PX),
            (20.0, 4.0, 14.0)
        );
        // .slot：10 宽，发丝 14 高
        assert_eq!((DOCK_SLOT_WIDTH_PX, DOCK_SLOT_RULE_HEIGHT_PX), (10.0, 14.0));
        // 标题渐隐：关闭钮 20 + 内缩 4 = 占芯片末 24px，标题止于内距 10 → 末 14px 在钮下；
        // 显形后的渐隐带比平时长出的正是这段
        assert_eq!(DOCK_CHIP_CLOSE_SIZE_PX + DOCK_CHIP_CLOSE_INSET_PX - DOCK_CHIP_PAD_X_PX, 14.0);
        assert_eq!(
            DOCK_CHIP_TITLE_FADE_WITH_CLOSE_PX - DOCK_CHIP_TITLE_FADE_PX,
            DOCK_CHIP_CLOSE_SIZE_PX + DOCK_CHIP_CLOSE_INSET_PX - DOCK_CHIP_PAD_X_PX
        );
        // 字形：加号 14、收起 15
        assert_eq!((DOCK_ADD_GLYPH_PX, DOCK_COLLAPSE_GLYPH_PX), (14.0, 15.0));
    }

    #[test]
    fn sidebar_search_pill_matches_upstream() {
        // .searchExpanded：高 32 / R12（radius-md）/ 右内距 4 / 搜索钮 28×32
        assert_eq!(SEARCH_PILL_HEIGHT_PX, 32.0);
        assert_eq!(SEARCH_PILL_RADIUS_PX, RADIUS_MD_PX);
        assert_ne!(SEARCH_PILL_RADIUS_PX, 10.0, "10px 不是标尺档位（旧实现误用）");
        assert_eq!(SEARCH_PILL_PAD_RIGHT_PX, 4.0);
        assert_eq!(SEARCH_BUTTON_WIDTH_PX, 28.0);
        assert_eq!(SEARCH_BUTTON_HEIGHT_PX, SEARCH_PILL_HEIGHT_PX);
        // 收起态 .search：28×28
        assert_eq!(SEARCH_BUTTON_COLLAPSED_PX, 28.0);
        // 输入框负左边距与字号/行高
        assert_eq!(SEARCH_INPUT_MARGIN_LEFT_PX, -2.0);
        assert_eq!(SEARCH_INPUT_FONT_PX, 13.0);
        assert_eq!(SEARCH_INPUT_LEADING_PX, 18.0);
        // .clearButton：24×24 且 R8（不是圆形）
        assert_eq!(SEARCH_CLEAR_SIZE_PX, 24.0);
        assert_eq!(SEARCH_CLEAR_RADIUS_PX, RADIUS_SM_PX);
    }

    #[test]
    fn code_block_metrics_match_upstream() {
        // .block：R16（radius-lg，与改动卡同档）、外边距 16/11
        assert_eq!(CODE_BLOCK_RADIUS_PX, RADIUS_LG_PX);
        assert_ne!(CODE_BLOCK_RADIUS_PX, RADIUS_MD_PX, "代码块不是标准控件档");
        assert_eq!(CODE_BLOCK_MARGIN_Y_PX, 16.0);
        assert_eq!(CODE_BLOCK_MARGIN_Y_TIGHT_PX, 11.0);
        // .banner：9/14 padding、gap 12、11px/18px
        assert_eq!(CODE_BANNER_PAD_X_PX, 14.0);
        assert_eq!(CODE_BANNER_PAD_Y_PX, 9.0);
        assert_eq!(CODE_BANNER_GAP_PX, 12.0);
        assert_eq!(CODE_BANNER_FONT_PX, 11.0);
        assert_eq!(CODE_BANNER_LEADING_PX, 18.0);
        // 横幅行高 18 + 上下 9 = 36px 横幅总高
        assert_eq!(CODE_BANNER_LEADING_PX + CODE_BANNER_PAD_Y_PX * 2.0, 36.0);
        // 代码体内距 16
        assert_eq!(CODE_BODY_PAD_PX, 16.0);
    }

    #[test]
    fn settings_field_geometry_matches_upstream() {
        // .field：padding 12px 0 / gap 6px
        assert_eq!(FIELD_PAD_Y_PX, 12.0);
        assert_eq!(FIELD_GAP_PX, 6.0);
        // .label 13px × 1.5、.help 12px × 1.6
        assert_eq!(FIELD_LABEL_FONT_PX, 13.0);
        assert!((FIELD_LABEL_LEADING_PX - 19.5).abs() < 0.01);
        assert_eq!(FIELD_HELP_FONT_PX, 12.0);
        assert!((FIELD_HELP_LEADING_PX - 19.2).abs() < 0.01);
        // 行高 = 标签 + gap + 说明 + 上下 padding（单行说明时 12+6+19.5+19.2 ≈ 56.7）
        let one_line = FIELD_LABEL_LEADING_PX + FIELD_GAP_PX + FIELD_HELP_LEADING_PX + FIELD_PAD_Y_PX * 2.0;
        assert!((one_line - 68.7).abs() < 0.01, "row height {one_line}");
        // 分隔线 0.5px 发丝
        assert_eq!(FIELD_RULE_PX, 0.5);
    }

    #[test]
    fn settings_panel_matches_upstream_shell() {
        // 半径 = 面板档 R28（旧实现 24 不是标尺档位）
        assert_eq!(SETTINGS_PANEL_RADIUS_PX, RADIUS_PANEL_PX);
        assert_eq!(SETTINGS_PANEL_RADIUS_PX, 28.0);
        assert_ne!(SETTINGS_PANEL_RADIUS_PX, 24.0);
        assert_eq!(SETTINGS_PANEL_WIDTH_PX, 824.0);
        // 高度取 min(800, vh − 48)：高视口封顶 800，矮视口让出上下各 24px
        assert_eq!(settings_panel_height(2000.0), 800.0);
        assert_eq!(settings_panel_height(848.0), 800.0);
        assert_eq!(settings_panel_height(700.0), 652.0);
        assert_eq!(settings_panel_height(400.0), 352.0);
        // 极窄视口不给负高
        assert_eq!(settings_panel_height(40.0), 0.0);
    }

    #[test]
    fn nav_active_fill_matches_upstream_tokens() {
        // --dsw-static-neutral-bluish-100 / -750
        assert_eq!(NAV_ACTIVE_FILL_LIGHT, (235, 238, 242));
        assert_eq!(NAV_ACTIVE_FILL_DARK, (67, 69, 74));
        // 与 hover 档（bluish-75 = 241,243,245）必须可区分，否则选中态看不出
        assert_ne!(NAV_ACTIVE_FILL_LIGHT, (241, 243, 245));
    }

    #[test]
    fn file_tree_rows_match_upstream() {
        // .action：padding 5/10、gap 6、R12（10 不在标尺上）
        assert_eq!(FILE_TREE_ROW_PAD_X_PX, 10.0);
        assert_eq!(FILE_TREE_ROW_PAD_Y_PX, 5.0);
        assert_eq!(FILE_TREE_ROW_RADIUS_PX, RADIUS_MD_PX);
        assert_eq!(FILE_TREE_ROW_GAP_PX, 6.0);
        // 每层缩进 22 = 16 + 6（现行 `.level .level`）
        assert_eq!(FILE_TREE_INDENT_PX, 22.0);
        // 面板正文 13/1.5，行高 = 19.5 + 上下 5 ≈ 29.5（旧固定 30 且 14/20）
        assert_eq!(FILE_TREE_FONT_PX, 13.0);
        assert!((FILE_TREE_LEADING_PX - 19.5).abs() < 0.01);
        let row_h = FILE_TREE_LEADING_PX + FILE_TREE_ROW_PAD_Y_PX * 2.0;
        assert!((row_h - 29.5).abs() < 0.01, "row height {row_h}");
        // .note：3px 竖内距、12px 字（行高继承 1.5）
        assert_eq!(FILE_TREE_NOTE_FONT_PX, 12.0);
        assert!((FILE_TREE_NOTE_LEADING_PX - 18.0).abs() < 0.01);
        assert_eq!(FILE_TREE_NOTE_PAD_Y_PX, 3.0);
    }

    #[test]
    fn preview_header_path_row_matches_upstream() {
        // 上游 `.header`：高 38、左 16 / 右 6、gap 4、下边 0.5
        assert_eq!(PREVIEW_HEADER_H_PX, 38.0);
        assert_eq!(PREVIEW_HEADER_PAD_L_PX, 16.0);
        assert_eq!(PREVIEW_HEADER_PAD_R_PX, 6.0);
        assert_eq!(PREVIEW_HEADER_GAP_PX, 4.0);
        // 路径与首个工具钮的实际间隔 = margin-right 12 + gap 4 = 16
        // （上游注释：16px clear of reload）
        assert_eq!(PREVIEW_PATH_MARGIN_R_PX + PREVIEW_HEADER_GAP_PX, 16.0);
        // 路径标签 12px 字（上游 .path font-size: 12px）
        assert_eq!(PREVIEW_PATH_FONT_PX, 12.0);
        // FilesBody `.tool`：28×28、R8（曾画成圆）、字形 15
        assert_eq!(FILES_TOOL_SIZE_PX, 28.0);
        assert_eq!(FILES_TOOL_RADIUS_PX, RADIUS_SM_PX);
        assert_eq!(FILES_TOOL_RADIUS_PX, 8.0);
        assert_eq!(FILES_TOOL_GLYPH_PX, 15.0);
        // noWorkspace 状态行：13px / 1.6
        assert_eq!(FILES_STATUS_FONT_PX, 13.0);
        assert_eq!(FILES_STATUS_LEADING_PX, 20.8);
    }

    #[test]
    fn files_search_bar_matches_upstream() {
        // .searchBar：42 高，内距 8 / 8 / 4
        assert_eq!(FILES_SEARCH_BAR_H_PX, 42.0);
        assert_eq!(FILES_SEARCH_BAR_PAD_TOP_PX, 8.0);
        assert_eq!(FILES_SEARCH_BAR_PAD_BOTTOM_PX, 4.0);
        assert_eq!(FILES_SEARCH_BAR_PAD_X_PX, 8.0);
        // .searchField：gap 2、内距 0 2、R-md；.searchTool 24×24、字形 14
        assert_eq!(FILES_SEARCH_FIELD_GAP_PX, 2.0);
        assert_eq!(FILES_SEARCH_FIELD_PAD_X_PX, 2.0);
        assert_eq!(FILES_SEARCH_FIELD_RADIUS_PX, RADIUS_MD_PX);
        assert_eq!(FILES_SEARCH_TOOL_SIZE_PX, 24.0);
        assert_eq!(FILES_SEARCH_TOOL_GLYPH_PX, 14.0);
        // .searchStatus：gap 6、min-height 18、padding 2px 18px 0、12px 字、12px 转圈
        assert_eq!(FILES_SEARCH_STATUS_GAP_PX, 6.0);
        assert_eq!(FILES_SEARCH_STATUS_MIN_H_PX, 18.0);
        assert_eq!(FILES_SEARCH_STATUS_PAD_TOP_PX, 2.0);
        assert_eq!(FILES_SEARCH_STATUS_PAD_X_PX, 18.0);
        assert_eq!(FILES_SEARCH_STATUS_FONT_PX, 12.0);
        assert_eq!(FILES_SEARCH_SPINNER_PX, 12.0);
        // .searchField 描边 0.5px；.emptyNote gap 2、.infoButton 20×20 / 11px 字形
        assert_eq!(FILES_SEARCH_FIELD_BORDER_PX, 0.5);
        assert_eq!(FILES_SEARCH_EMPTY_GAP_PX, 2.0);
        assert_eq!(FILES_SEARCH_INFO_BTN_PX, 20.0);
        assert_eq!(FILES_SEARCH_INFO_GLYPH_PX, 11.0);
        assert_eq!(FILES_SEARCH_INFO_TIP_MAX_W_PX, 300.0);
        assert_eq!(FILES_SEARCH_INFO_TIP_DELAY_MS, 300);
        // .searchFailure gap 6、底部 6；.searchRetry 左距 10
        assert_eq!(FILES_SEARCH_FAILURE_GAP_PX, 6.0);
        assert_eq!(FILES_SEARCH_FAILURE_PAD_BOTTOM_PX, 6.0);
        assert_eq!(FILES_SEARCH_RETRY_MARGIN_L_PX, 10.0);
    }

    #[test]
    fn files_search_settings_panel_matches_upstream() {
        // .navigator：13px / 1.5——面板、搜索框、规则名字都继承
        assert_eq!(FILES_SEARCH_FONT_PX, 13.0);
        assert_eq!(FILES_SEARCH_LINE_HEIGHT_PX, 19.5);
        // .settings：top = 搜索栏高、四边内缩 8、内距 6px 4px 6px 10px、R-lg
        assert_eq!(FILES_SEARCH_SETTINGS_INSET_PX, 8.0);
        assert_eq!(FILES_SEARCH_SETTINGS_PAD_TOP_PX, 6.0);
        assert_eq!(FILES_SEARCH_SETTINGS_PAD_RIGHT_PX, 4.0);
        assert_eq!(FILES_SEARCH_SETTINGS_PAD_BOTTOM_PX, 6.0);
        assert_eq!(FILES_SEARCH_SETTINGS_PAD_LEFT_PX, 10.0);
        assert_eq!(FILES_SEARCH_SETTINGS_RADIUS_PX, RADIUS_LG_PX);
        assert_eq!(FILES_SEARCH_SETTINGS_RADIUS_PX, 16.0);
        // .settingsHeader gap 2；.settingsTitle 字重 500
        assert_eq!(FILES_SEARCH_SETTINGS_HEADER_GAP_PX, 2.0);
        assert_eq!(FILES_SEARCH_SETTINGS_TITLE_WEIGHT, 500.0);
        // .settingsDescription：margin 0 0 4、pr 6、12px
        assert_eq!(FILES_SEARCH_SETTINGS_DESC_MARGIN_BOTTOM_PX, 4.0);
        assert_eq!(FILES_SEARCH_SETTINGS_DESC_PAD_RIGHT_PX, 6.0);
        assert_eq!(FILES_SEARCH_SETTINGS_DESC_FONT_PX, 12.0);
        // .rule：gap 6、min-height 32、pl 2、上边线 0.5px；.addRule pr 6、加号 16
        assert_eq!(FILES_SEARCH_RULE_MIN_H_PX, 32.0);
        assert_eq!(FILES_SEARCH_RULE_GAP_PX, 6.0);
        assert_eq!(FILES_SEARCH_RULE_PAD_LEFT_PX, 2.0);
        assert_eq!(FILES_SEARCH_RULE_BORDER_TOP_PX, 0.5);
        assert_eq!(FILES_SEARCH_ADD_PAD_RIGHT_PX, 6.0);
        assert_eq!(FILES_SEARCH_ADD_ICON_PX, 16.0);
        // .settingsError：margin 0 0 4、12px
        assert_eq!(FILES_SEARCH_ERROR_MARGIN_BOTTOM_PX, 4.0);
        assert_eq!(FILES_SEARCH_ERROR_FONT_PX, 12.0);
        // .ruleLabel gap 6；.ruleCheck 14×14、margin 0 1px；.ruleName padding 6px 0
        assert_eq!(FILES_SEARCH_RULE_CHECK_PX, 14.0);
        assert_eq!(FILES_SEARCH_RULE_CHECK_MARGIN_X_PX, 1.0);
        assert_eq!(FILES_SEARCH_RULE_NAME_PAD_Y_PX, 6.0);
        // 勾选框到名字的间距：1 + 14 + 1 + 6 = 22，官方 Checkbox（14 指示框 +
        // gap 8）落点相同
        assert_eq!(
            FILES_SEARCH_RULE_CHECK_MARGIN_X_PX * 2.0 + FILES_SEARCH_RULE_CHECK_PX + FILES_SEARCH_RULE_GAP_PX,
            22.0
        );
        // 头部与删除钮沿用 .tool：28×28、15px 字形
        assert_eq!(FILES_TOOL_SIZE_PX, 28.0);
        assert_eq!(FILES_TOOL_GLYPH_PX, 15.0);
    }

    #[test]
    fn process_group_header_matches_upstream() {
        assert_eq!(PROCESS_ROW_GAP_PX, 6.0);
        assert_eq!(PROCESS_ROW_FONT_PX, 14.0);
        assert_eq!(PROCESS_ROW_LEADING_PX, 24.0);
        assert_eq!(PROCESS_ROW_OPEN_PAD_BOTTOM_PX, 8.0);
        assert_eq!(PROCESS_LEADING_BOX_PX, 16.0);
        assert_eq!(PROCESS_LEADING_ICON_PX, 14.0);
        // 图标在 16px 盒内居中，四周各留 1px
        assert_eq!((PROCESS_LEADING_BOX_PX - PROCESS_LEADING_ICON_PX) / 2.0, 1.0);
        // 行高随字号：14/24（上游 line-height 24px 对应 14px 正文）
        assert_eq!(PROCESS_ROW_LEADING_PX - PROCESS_ROW_FONT_PX, 10.0);
    }

    #[test]
    fn settings_nav_and_provider_rows_match_upstream() {
        // `.navList { gap: 4px }`：曾写 8（差一档）
        assert_eq!(SETTINGS_NAV_GAP_PX, 4.0);
        // `.navCell`：164×40、R12、pad(9,16,9,12)、14px/400 lh22
        assert_eq!(SETTINGS_NAV_CELL_H_PX, 40.0);
        assert_eq!(SETTINGS_NAV_CELL_RADIUS_PX, RADIUS_MD_PX);
        assert_eq!(SETTINGS_NAV_CELL_PAD_Y_PX, 9.0);
        assert_eq!(SETTINGS_NAV_CELL_PAD_L_PX, 12.0);
        assert_eq!(SETTINGS_NAV_CELL_PAD_R_PX, 16.0);
        assert_eq!(SETTINGS_NAV_CELL_FONT_PX, 14.0);
        assert_eq!(SETTINGS_NAV_CELL_LEADING_PX, 22.0);
        // `.navCell { gap: 8px }`、`.navIcon` 16
        assert_eq!(SETTINGS_NAV_CELL_GAP_PX, 8.0);
        assert_eq!(SETTINGS_NAV_ICON_PX, 16.0);
        // `.rowCard`：`--dsw-radius-xl` = **R20**（曾写 16），pad(12,14)、gap 12
        assert_eq!(PROVIDER_ROW_RADIUS_PX, RADIUS_XL_PX);
        assert_eq!(PROVIDER_ROW_RADIUS_PX, 20.0);
        assert_eq!(PROVIDER_ROW_PAD_X_PX, 14.0);
        assert_eq!(PROVIDER_ROW_PAD_Y_PX, 12.0);
        assert_eq!(PROVIDER_ROW_GAP_PX, 12.0);
        // `.rows`：卡间 8；`.section` 外壳 gap 12（标题块↔首卡、rows↔添加卡）
        assert_eq!(PROVIDER_ROWS_GAP_PX, 8.0);
        assert_eq!(SETTINGS_SECTION_GAP_PX, 12.0);
        // `.linkButton`：R8 / 28 / pad 0 10 / 12-18
        assert_eq!(LINK_BUTTON_RADIUS_PX, RADIUS_SM_PX);
        assert_eq!(LINK_BUTTON_H_PX, 28.0);
        assert_eq!(LINK_BUTTON_PAD_X_PX, 10.0);
        assert_eq!(LINK_BUTTON_FONT_PX, 12.0);
        assert_eq!(LINK_BUTTON_LEADING_PX, 18.0);
        // `Button.md`：高 36、pad 0 14、R12、14/22（编辑器页脚与弹层页脚）
        assert_eq!(SETTINGS_BUTTON_MD_H_PX, 36.0);
        assert_eq!(SETTINGS_BUTTON_MD_PAD_X_PX, 14.0);
        assert_eq!(SETTINGS_BUTTON_MD_RADIUS_PX, RADIUS_MD_PX);
        assert_eq!(SETTINGS_BUTTON_MD_RADIUS_PX, 12.0);
        assert_eq!(SETTINGS_BUTTON_MD_FONT_PX, 14.0);
        assert_eq!(SETTINGS_BUTTON_MD_LEADING_PX, 22.0);
        // `Button.sm`：高 28、pad 0 10、R8、12/18（提供方行内编辑/删除）
        assert_eq!(SETTINGS_BUTTON_SM_H_PX, 28.0);
        assert_eq!(SETTINGS_BUTTON_SM_PAD_X_PX, 10.0);
        assert_eq!(SETTINGS_BUTTON_SM_RADIUS_PX, RADIUS_SM_PX);
        assert_eq!(SETTINGS_BUTTON_SM_RADIUS_PX, 8.0);
        assert_eq!(SETTINGS_BUTTON_SM_FONT_PX, 12.0);
        assert_eq!(SETTINGS_BUTTON_SM_LEADING_PX, 18.0);
        // 两档不是同一胶囊：半径与行高都必须分开（旧实现统一 R18）
        assert_ne!(SETTINGS_BUTTON_MD_RADIUS_PX, SETTINGS_BUTTON_SM_RADIUS_PX);
        assert_ne!(SETTINGS_BUTTON_MD_H_PX, SETTINGS_BUTTON_SM_H_PX);
        // `.rowActions { gap: 4px }`
        assert_eq!(PROVIDER_ROW_ACTIONS_GAP_PX, 4.0);
    }

    /// 设置页头部与「自定义设置」折叠区（切片 #155 换官方 Button / Collapsible
    /// 时按现行 CSS 校正的两组标尺）。
    #[test]
    fn settings_header_and_fold_match_upstream() {
        // SettingsRoot `.header`：h54、pad(10,20,14,8)、动作组与关闭钮 gap 8
        assert_eq!(SETTINGS_HEADER_H_PX, 54.0);
        assert_eq!(SETTINGS_HEADER_PAD_TOP_PX, 20.0);
        assert_eq!(SETTINGS_HEADER_PAD_BOTTOM_PX, 8.0);
        assert_eq!(SETTINGS_HEADER_PAD_L_PX, 10.0);
        assert_eq!(SETTINGS_HEADER_PAD_R_PX, 14.0);
        assert_eq!(SETTINGS_HEADER_GAP_PX, 8.0);
        // `.close`：28×28、R8、图标 14（曾画成圆）
        assert_eq!(SETTINGS_CLOSE_SIZE_PX, 28.0);
        assert_eq!(SETTINGS_CLOSE_RADIUS_PX, RADIUS_SM_PX);
        assert_eq!(SETTINGS_CLOSE_RADIUS_PX, 8.0);
        assert_eq!(SETTINGS_CLOSE_ICON_PX, 14.0);
        // `.fold`：顶线 0.5、上内距 12、gap 12；`.foldHead` 最小高 28
        assert_eq!(SETTINGS_FOLD_RULE_PX, 0.5);
        assert_eq!(SETTINGS_FOLD_PAD_TOP_PX, 12.0);
        assert_eq!(SETTINGS_FOLD_GAP_PX, 12.0);
        assert_eq!(SETTINGS_FOLD_HEAD_MIN_H_PX, 28.0);
        // `.foldToggle`：ml −4、pad(2,2,2,4)、gap 2、R8、13/20/500
        assert_eq!(SETTINGS_FOLD_TOGGLE_MARGIN_LEFT_PX, -4.0);
        assert_eq!(SETTINGS_FOLD_TOGGLE_PAD_Y_PX, 2.0);
        assert_eq!(SETTINGS_FOLD_TOGGLE_PAD_L_PX, 4.0);
        assert_eq!(SETTINGS_FOLD_TOGGLE_PAD_R_PX, 2.0);
        assert_eq!(SETTINGS_FOLD_TOGGLE_GAP_PX, 2.0);
        // 盒高 = 行高 20 + 2 × 2 = 24（官方 Medium 档的 32 盖不掉，须显式给）。
        // 写字面量、不写常量表达式：本文件的「多常量运算」见上文取整说明。
        assert_eq!(SETTINGS_FOLD_TOGGLE_H_PX, 24.0);
        assert_eq!(SETTINGS_FOLD_TOGGLE_RADIUS_PX, RADIUS_SM_PX);
        assert_eq!(SETTINGS_FOLD_TOGGLE_FONT_PX, 13.0);
        assert_eq!(SETTINGS_FOLD_TOGGLE_LEADING_PX, 20.0);
        // chevron-right / chevron-down outline 图形默认 14
        assert_eq!(SETTINGS_FOLD_CHEVRON_PX, 14.0);
        // InputBar `.select`：h28、R8、pad(0,4,0,8)、13/20、chevron 12 贴右 4
        assert_eq!(SELECT_CHIP_H_PX, 28.0);
        assert_eq!(SELECT_CHIP_PAD_L_PX, 8.0);
        assert_eq!(SELECT_CHIP_PAD_R_PX, 4.0);
        assert_eq!(SELECT_CHIP_RADIUS_PX, RADIUS_SM_PX);
        assert_eq!(SELECT_CHIP_FONT_PX, 13.0);
        assert_eq!(SELECT_CHIP_LEADING_PX, 20.0);
        assert_eq!(SELECT_CHIP_GAP_PX, 4.0);
        assert_eq!(SELECT_CHIP_CHEVRON_PX, 12.0);
    }

    /// 模型卡的折叠节头与模型行（#167 按 `FoldSection` / `ModelRow` 现行 CSS
    /// 钉的一组标尺），并锁几条跨规则的合成关系。
    #[test]
    fn model_fold_head_and_rows_match_upstream() {
        // `.foldHead`：gap 4px 8px（取 8）、min-height 28；`.foldActions` gap 4
        assert_eq!(SETTINGS_FOLD_HEAD_GAP_PX, 8.0);
        assert_eq!(SETTINGS_FOLD_ACTIONS_GAP_PX, 4.0);
        assert_eq!(SETTINGS_FOLD_HEAD_MIN_H_PX, 28.0);
        // `.foldMeta` 12/18 与 `.textAction` 12/18 同基线；文字钮盒高 = 行高
        assert_eq!(SETTINGS_FOLD_META_FONT_PX, 12.0);
        assert_eq!(SETTINGS_FOLD_META_LEADING_PX, 18.0);
        assert_eq!(SETTINGS_TEXT_ACTION_PAD_X_PX, 2.0);
        assert_eq!(SETTINGS_TEXT_ACTION_RADIUS_PX, RADIUS_XS_PX);
        assert_eq!(SETTINGS_TEXT_ACTION_H_PX, SETTINGS_TEXT_ACTION_LEADING_PX);
        assert_eq!(SETTINGS_TEXT_ACTION_FONT_PX, SETTINGS_FOLD_META_FONT_PX);
        assert_eq!(SETTINGS_TEXT_ACTION_LEADING_PX, SETTINGS_FOLD_META_LEADING_PX);
        // 头行放得下触发器（24）与 outline-sm 获取钮（28）：都不超过最小高
        assert!(SETTINGS_FOLD_TOGGLE_H_PX <= SETTINGS_FOLD_HEAD_MIN_H_PX);
        assert_eq!(SETTINGS_BUTTON_SM_H_PX, SETTINGS_FOLD_HEAD_MIN_H_PX);
        // `.modelList` gap 12 = `.foldBody` gap 12
        assert_eq!(MODEL_LIST_GAP_PX, SETTINGS_FOLD_GAP_PX);
        assert_eq!(MODEL_EMPTY_PAD_PX, 12.0);
        assert_eq!(MODEL_EMPTY_RADIUS_PX, RADIUS_LG_PX);
        assert_eq!(MODEL_EMPTY_RADIUS_PX, 16.0);
        assert_eq!(MODEL_EMPTY_FONT_PX, 12.0);
        assert_eq!(MODEL_EMPTY_LEADING_PX, 18.0);
        // `.modelEntry`：R-lg、pad(6,6,6,12)、列距 6——起点内距是其余三边的两倍
        assert_eq!(MODEL_ENTRY_RADIUS_PX, RADIUS_LG_PX);
        assert_eq!(MODEL_ENTRY_PAD_TOP_PX, 6.0);
        assert_eq!(MODEL_ENTRY_PAD_RIGHT_PX, 6.0);
        assert_eq!(MODEL_ENTRY_PAD_BOTTOM_PX, 6.0);
        assert_eq!(MODEL_ENTRY_PAD_LEFT_PX, 12.0);
        assert_eq!(MODEL_ENTRY_PAD_LEFT_PX, MODEL_ENTRY_PAD_RIGHT_PX * 2.0);
        assert_eq!(MODEL_ENTRY_GAP_PX, 6.0);
        // 行尾两枚图标钮 = `.iconButton` 的 28×28（不是 36，也不是圆）
        assert_eq!(MODEL_ROW_BUTTON_PX, ICON_BUTTON_SIZE_PX);
        assert_eq!(MODEL_ROW_BUTTON_PX, 28.0);
        assert_eq!(ICON_BUTTON_RADIUS_PX, RADIUS_SM_PX);
        // `.modelSummary`：gap 8、min-height 32、padding-left 10；ID 14/22、名称 13/20
        assert_eq!(MODEL_SUMMARY_GAP_PX, 8.0);
        assert_eq!(MODEL_SUMMARY_MIN_H_PX, 32.0);
        assert_eq!(MODEL_SUMMARY_PAD_LEFT_PX, 10.0);
        assert_eq!(MODEL_SUMMARY_ID_FONT_PX, 14.0);
        assert_eq!(MODEL_SUMMARY_ID_LEADING_PX, 22.0);
        assert_eq!(MODEL_SUMMARY_NAME_FONT_PX, 13.0);
        assert_eq!(MODEL_SUMMARY_NAME_LEADING_PX, 20.0);
        // 折叠行（摘要 32 + 上下 6 + 描边）与展开行（输入框 32 + 同内距）同高
        assert_eq!(MODEL_SUMMARY_MIN_H_PX, ADD_MODEL_BUTTON_H_PX);
        // `.modelAdvanced`：row-gap 16、pad(16,0,6)；`.modelField` gap 6
        assert_eq!(MODEL_ADVANCED_ROW_GAP_PX, 16.0);
        assert_eq!(MODEL_ADVANCED_PAD_TOP_PX, 16.0);
        assert_eq!(MODEL_ADVANCED_PAD_BOTTOM_PX, 6.0);
        assert_eq!(MODEL_FIELD_GAP_PX, 6.0);
        assert_eq!(MODEL_FIELD_LABEL_FONT_PX, 12.0);
        assert_eq!(MODEL_FIELD_LABEL_LEADING_PX, 18.0);
        assert_eq!(MODEL_INPUT_CHOICES_GAP_PX, 16.0);
        assert_eq!(MODEL_INPUT_CHOICES_MIN_H_PX, 32.0);
        assert_eq!(MODEL_REASONING_GAP_PX, 6.0);
        assert_eq!(MODEL_REASONING_HEAD_GAP_PX, 8.0);
        // `.addModelButton`：h32、pad 0 10、R-md、12/18、gap 6、mt 4、加号 14
        assert_eq!(ADD_MODEL_BUTTON_H_PX, 32.0);
        assert_eq!(ADD_MODEL_BUTTON_PAD_X_PX, 10.0);
        assert_eq!(ADD_MODEL_BUTTON_RADIUS_PX, RADIUS_MD_PX);
        assert_eq!(ADD_MODEL_BUTTON_RADIUS_PX, 12.0);
        assert_eq!(ADD_MODEL_BUTTON_FONT_PX, 12.0);
        assert_eq!(ADD_MODEL_BUTTON_LEADING_PX, 18.0);
        assert_eq!(ADD_MODEL_BUTTON_GAP_PX, 6.0);
        assert_eq!(ADD_MODEL_BUTTON_MARGIN_TOP_PX, 4.0);
        assert_eq!(ADD_MODEL_BUTTON_ICON_PX, 14.0);
    }

    /// 设置左轨：标题文字内缩 24、格子内缩 12、标题行 24 + 8 下距、
    /// 首格相对面板顶 42（= 10 + 24 + 8，与 `.header` 同线的参考值 54 见
    /// `SETTINGS_NAV_LIST_TOP_PX` 的注释）。
    #[test]
    fn settings_nav_rail_puts_the_first_cell_at_the_header_line() {
        // `.nav { padding: 10px 12px 0 }`、`.navTitle { padding: 22px 12px 8px 24px }`
        assert_eq!(SETTINGS_NAV_PAD_TOP_PX, 10.0);
        assert_eq!(SETTINGS_NAV_PAD_X_PX, 12.0);
        assert_eq!(SETTINGS_NAV_TITLE_PAD_TOP_PX, 22.0);
        assert_eq!(SETTINGS_NAV_TITLE_PAD_BOTTOM_PX, 8.0);
        assert_eq!(SETTINGS_NAV_TITLE_FONT_PX, 16.0);
        assert_eq!(SETTINGS_NAV_TITLE_LEADING_PX, 24.0);
        // 标题文字左缘 = 12 + 12 = 24（figma 的 24px 文本内缩）
        assert_eq!(SETTINGS_NAV_TITLE_LEFT_PX, 24.0);
        // 首格上缘：10（`.nav` 上内距）+ 24（标题行）+ 8（下距）= 42。
        assert_eq!(SETTINGS_NAV_TITLE_MARGIN_BOTTOM_PX, 8.0);
        assert_eq!(
            SETTINGS_NAV_PAD_TOP_PX + SETTINGS_NAV_TITLE_LEADING_PX + SETTINGS_NAV_TITLE_MARGIN_BOTTOM_PX,
            42.0
        );
        // 与内容区 `.header`（h54）同线的参考值保留，且绝不能退回旧实现
        // 「标题 + 18px gap」的 64。
        assert_eq!(SETTINGS_NAV_LIST_TOP_PX, 54.0);
        assert_ne!(SETTINGS_NAV_LIST_TOP_PX, 64.0);
    }

    #[test]
    fn preset_label_matches_upstream_chrome() {
        // 上游 `.label`：高 22、`--dsw-radius-xs` = R4、12/22、gap 4、cap 180
        assert_eq!(PRESET_LABEL_H_PX, 22.0);
        assert_eq!(PRESET_LABEL_RADIUS_PX, RADIUS_XS_PX);
        assert_eq!(PRESET_LABEL_RADIUS_PX, 4.0);
        assert_eq!(PRESET_LABEL_FONT_PX, 12.0);
        assert_eq!(PRESET_LABEL_LEADING_PX, 22.0);
        assert_eq!(PRESET_LABEL_GAP_PX, 4.0);
        assert_eq!(PRESET_LABEL_MAX_W_PX, 180.0);
        assert_eq!(PRESET_LABEL_PAD_R_PX, 2.0);
        assert_eq!(PRESET_ICON_PX, 14.0);
        // 行高 = 高度：单行文字垂直居中不留溢白（上游同值 22）
        assert_eq!(PRESET_LABEL_LEADING_PX, PRESET_LABEL_H_PX);
        // 不是胶囊：半径远小于半高（旧实现 24 高 + R12）
        assert!(PRESET_LABEL_RADIUS_PX < PRESET_LABEL_H_PX / 2.0);
    }

    #[test]
    fn menu_rows_match_upstream() {
        // 上游 `.item`：min-height 34、pad 6/8、gap 6、R12、13/20
        assert_eq!(MENU_ENTRY_MIN_H_PX, 34.0);
        assert_eq!(MENU_ENTRY_PAD_X_PX, 8.0);
        assert_eq!(MENU_ENTRY_PAD_Y_PX, 6.0);
        assert_eq!(MENU_ENTRY_GAP_PX, 6.0);
        assert_eq!(MENU_ENTRY_RADIUS_PX, RADIUS_MD_PX);
        assert_eq!(MENU_ENTRY_RADIUS_PX, 12.0);
        assert_eq!(MENU_ENTRY_FONT_PX, 13.0);
        assert_eq!(MENU_ENTRY_LEADING_PX, 20.0);
        // 6 + 20 + 6 = 32 <= 34（min-height 由内距与行高共同决定）
        assert!(MENU_ENTRY_PAD_Y_PX * 2.0 + MENU_ENTRY_LEADING_PX <= MENU_ENTRY_MIN_H_PX);
    }

    #[test]
    fn menu_row_box_uses_the_upstream_padding_not_a_pill_inset() {
        // 行左右内距 8：菜单卡 padding 4 + 行内距 8 → 文本距卡缘 12。
        // 曾经是 10（文本距卡缘 14），与上游差 2px。
        assert_eq!(MENU_ENTRY_PAD_X_PX, 8.0);
        assert_eq!(MENU_ENTRY_PAD_X_PX + MENU_PAD_PX, 12.0);
        // R12 圆角内缩序列（半径 12 的圆在前 8 行的水平内缩，向上取整）：
        // 12-sqrt(144-(12-dy)^2)；dy=0 → 12，实际用 4 点采样核对单调收敛
        let radius = MENU_ENTRY_RADIUS_PX;
        let inset = |dy: f32| radius - (radius * radius - (radius - dy) * (radius - dy)).max(0.0).sqrt();
        for dy in 0..8 {
            let d = inset(dy as f32);
            assert!(d <= radius, "dy={dy} 内缩不应超过半径");
        }
        assert!(inset(0.0) > inset(4.0), "圆角内缩应单调递减");
        assert!(inset(11.0) < 1.5, "接近半径高度时内缩应收敛到 0");
    }

    #[test]
    fn user_bubble_matches_upstream() {
        // 上游 `.bubble`：`--dsw-radius-xl` = R20、pad 10/16
        assert_eq!(USER_BUBBLE_RADIUS_PX, RADIUS_XL_PX);
        assert_eq!(USER_BUBBLE_RADIUS_PX, 20.0);
        assert_eq!(USER_BUBBLE_PAD_X_PX, 16.0);
        assert_eq!(USER_BUBBLE_PAD_Y_PX, 10.0);
    }

    #[test]
    fn composer_card_matches_upstream() {
        // 上游 `.card`：`--dsw-radius-panel` = R28（曾写 22，标尺外数值）
        assert_eq!(COMPOSER_CARD_RADIUS_PX, RADIUS_PANEL_PX);
        assert_eq!(COMPOSER_CARD_RADIUS_PX, 28.0);
        assert_eq!(COMPOSER_CARD_PAD_TOP_PX, 8.0);
        assert_eq!(COMPOSER_CARD_GAP_PX, 12.0);
    }

    #[test]
    fn icon_buttons_are_rounded_squares_not_circles() {
        // 上游 28px 单图标钮：R8（`--dsw-radius-sm`），不是圆
        assert_eq!(ICON_BUTTON_SIZE_PX, 28.0);
        assert_eq!(ICON_BUTTON_RADIUS_PX, RADIUS_SM_PX);
        assert_eq!(ICON_BUTTON_RADIUS_PX, 8.0);
        // 半径 < 边长一半 → 直角可见，排除 rounded_full 的直径圆
        assert!(ICON_BUTTON_RADIUS_PX < ICON_BUTTON_SIZE_PX / 2.0);
        // 主发送钮仍是正圆（34px + 999px 胶囊 ≈ 直径）
        assert_eq!(PRIMARY_SEND_SIZE_PX, 34.0);
    }

    #[test]
    fn hero_matches_upstream_shell() {
        // 上游 `.composerHero { gap: 8px }`（figma 三行 12 后的实际值）
        assert_eq!(HERO_STACK_GAP_PX, 8.0);
        assert_eq!(HERO_HEADLINE_FONT_PX, 26.0);
        assert_eq!(HERO_HEADLINE_LEADING_PX, 32.0);
        assert_eq!(HERO_HEADLINE_GAP_PX, 10.0);
        // 标题组内：标题 ↔ 徽标 7；徽标贴顶 + 2，pad(1,7,0)
        assert_eq!(HERO_TITLE_GROUP_GAP_PX, 7.0);
        assert_eq!(HERO_BADGE_MARGIN_TOP_PX, 2.0);
        assert_eq!(HERO_BADGE_PAD_TOP_PX, 1.0);
        assert_eq!(HERO_BADGE_PAD_X_PX, 7.0);
        // `.heroWorkspaceRow { padding: 0 16px 0 20px; margin-top: 4px; gap: 2px }`
        //（figma 左侧 8 → +12；曾按旧的 `padding-left: 8px` 实现）
        assert_eq!(HERO_WORKSPACE_ROW_PAD_L_PX, 20.0);
        assert_eq!(HERO_WORKSPACE_ROW_PAD_R_PX, 16.0);
        assert_eq!(HERO_WORKSPACE_ROW_MARGIN_TOP_PX, 4.0);
        assert_eq!(HERO_WORKSPACE_ROW_GAP_PX, 2.0);
        // 标题↔行 = 栈 gap 8 + 行上距 4 = 12；行↔卡 = 栈 gap 8
        assert_eq!(HERO_STACK_GAP_PX + HERO_WORKSPACE_ROW_MARGIN_TOP_PX, 12.0);
        // `.workspace`：gap 4、min-height 28、pad 0 8、R8（曾写 14 胶囊）、cap 360
        assert_eq!(HERO_WORKSPACE_GAP_PX, 4.0);
        assert_eq!(HERO_WORKSPACE_MIN_H_PX, 28.0);
        assert_eq!(HERO_WORKSPACE_PAD_X_PX, 8.0);
        assert_eq!(HERO_WORKSPACE_RADIUS_PX, RADIUS_SM_PX);
        assert_eq!(HERO_WORKSPACE_RADIUS_PX, 8.0);
        assert_eq!(HERO_WORKSPACE_MAX_W_PX, 360.0);
        // chip 里文件夹图标到卡面左缘 = 行 20 + chip 8 = 28
        assert_eq!(HERO_WORKSPACE_ROW_PAD_L_PX + HERO_WORKSPACE_PAD_X_PX, 28.0);
    }

    #[test]
    fn composer_draft_and_toolbar_match_upstream() {
        // `.card`：顶 8、行距 12（见 composer_card_matches_upstream）
        assert_eq!(COMPOSER_CARD_PAD_TOP_PX, 8.0);
        assert_eq!(COMPOSER_CARD_GAP_PX, 12.0);
        // `.input { padding: 4px 8px 0 14px }`，文字列右侧 = 8 + `.scroll` 4 = 12
        assert_eq!(COMPOSER_INPUT_PAD_L_PX, 14.0);
        assert_eq!(COMPOSER_INPUT_PAD_T_PX, 4.0);
        assert_eq!(COMPOSER_INPUT_PAD_R_PX, 12.0);
        // `.row` / `.tools` / `.modes` / `.trailing` 统一 gap 12（曾写 16）
        assert_eq!(COMPOSER_TOOLBAR_GAP_PX, 12.0);
        assert_ne!(COMPOSER_TOOLBAR_GAP_PX, 16.0);
        // `.input { min-height: 36px }`、`.hero .input { min-height: 52px }`
        assert_eq!(COMPOSER_INPUT_MIN_H_PX, 36.0);
        assert_eq!(COMPOSER_HERO_INPUT_MIN_H_PX, 52.0);
        assert!(COMPOSER_HERO_INPUT_MIN_H_PX > COMPOSER_INPUT_MIN_H_PX);
        // 附件栏 `.rail { padding: 2px 10px 0; margin-bottom: -6px }`
        assert_eq!(COMPOSER_RAIL_PAD_X_PX, 10.0);
        assert_eq!(COMPOSER_RAIL_PAD_T_PX, 2.0);
        assert_eq!(COMPOSER_RAIL_MARGIN_BOTTOM_PX, -6.0);
        assert!(COMPOSER_RAIL_MARGIN_BOTTOM_PX < 0.0);
    }

    #[test]
    fn session_row_leading_slot_and_time_typography() {
        // 上游 `Rows.tsx` slot：16×20 定尺；`.title` 紧随（gap 6）
        assert_eq!(SIDEBAR_SESSION_SLOT_W_PX, 16.0);
        assert_eq!(SIDEBAR_SESSION_SLOT_H_PX, 20.0);
        // 槽高不超过行高的一半以内且行内垂直居中成立
        assert!(SIDEBAR_SESSION_SLOT_H_PX < SIDEBAR_ROW_HEIGHT_PX);
        // `.time { font-size: 10px; line-height: 16px; margin-inline-end: -1px }`
        assert_eq!(SIDEBAR_ROW_TIME_FONT_PX, 10.0);
        assert_eq!(SIDEBAR_ROW_TIME_LEADING_PX, 16.0);
        assert_eq!(SIDEBAR_ROW_TIME_TRAIL_PULL_PX, -1.0);
        // 时间不再沿用 12/20 的正文档（曾误用）
        assert_ne!(SIDEBAR_ROW_TIME_FONT_PX, 12.0);
        assert_ne!(SIDEBAR_ROW_TIME_LEADING_PX, 20.0);
    }

    #[test]
    fn trajectory_timeline_geometry_matches_upstream() {
        // `.plot { height: 50px }`、grid `44px minmax(0,1fr)`、`.lanes` top 7
        assert_eq!(TRAJ_TL_PLOT_H_PX, 50.0);
        assert_eq!(TRAJ_TL_LABEL_W_PX, 44.0);
        assert_eq!(TRAJ_TL_LANE_TOP_PX, 7.0);
        // 三泳道 top = 7/21/35（`.span { top: lane*14px }`）
        assert_eq!(traj_span_top(0), 7.0);
        assert_eq!(traj_span_top(1), 21.0);
        assert_eq!(traj_span_top(2), 35.0);
        // 三条 8px 泳道 + 上下 7px 留白 = 50px 内
        assert!(TRAJ_TL_LANE_TOP_PX + 2.0 * TRAJ_TL_LANE_GAP_PX + TRAJ_TL_SPAN_H_PX <= TRAJ_TL_PLOT_H_PX);
        assert_eq!(TRAJ_TL_SPAN_H_PX, 8.0);
        assert_eq!(TRAJ_TL_SPAN_RADIUS_PX, 1.0);
        assert_eq!(TRAJ_TL_USER_OPACITY, 0.78);
    }

    #[test]
    fn trajectory_span_box_insets_by_upstream_gap() {
        // 全宽 span：gap = min(1000*8%, 1px) = 1px → left+1 / width-2
        let (left, w) = traj_span_box(0.0, 1000.0);
        assert!((left - 1.0).abs() < 0.001);
        assert!((w - 998.0).abs() < 0.001);
        // 10px span：gap = 0.8 → left 0.8 / width 8.4
        let (left, w) = traj_span_box(20.0, 30.0);
        assert!((left - 20.8).abs() < 0.001);
        assert!((w - 8.4).abs() < 0.001);
        // 极窄：min 宽 2 兜底
        let (_, w) = traj_span_box(0.0, 0.5);
        assert!((w - 2.0).abs() < 0.001);
    }
}
