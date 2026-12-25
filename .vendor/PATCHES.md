# vendor 补丁基线与重放约定

`vendor/` 下的 `gpui-base` / `gpui-component` 是带 `[dsh]` 本地改动的补丁树，
通过根 `Cargo.toml` 的 `[patch.crates-io]` 覆盖上游版本。本目录保存它们的
**可重放基线**，使升级 gpui-kit 生态时不必人工重读代码去复原改动。

## 目录

```
.vendor/
  gpui-base-1.1.0/         # 只含被补丁覆盖的文件，内容 == registry 原始源
    src/input/base/state.rs
    src/text/{mod,node,style}.rs
    src/tree.rs
  gpui-component-1.1.0/
    src/text/mod.rs
    src/menu/{dropdown_menu,menu_item,popup_menu}.rs
    src/dialog/dialog.rs
    src/tab/tab.rs
    src/button/button.rs
  gpui-base-1.1.0.patch    # 基线 → vendor 的完整补丁（a/ b/ 相对 crate 根）
  gpui-component-1.1.0.patch
  attic/                    # 旧版本的基线与补丁（0.9.0 / 0.9.1），只作考古
```

基线只存**被改动的文件**（不是整包），故体积远小于 vendor 树；`scripts/vendor-verify.sh`
会从本地 cargo registry 取同版本原始源，逐字节确认基线没有被改动过。
registry 根**自动定位**（`~/.cargo/registry/src/*/` 下含 `<crate>-<版本>` 的那个）——
cargo 走镜像时解包目录不是 `index.crates.io-…`，硬编码会把「找不到文件」误报成
BASELINE DRIFT（#146 即此假警报）；必要时仍可用 `REGISTRY=<路径>` 覆盖。

## 三个脚本

| 脚本 | 作用 |
|---|---|
| `scripts/vendor-diff.sh` | 由「registry 原始源 ⇒ vendor 补丁树」生成/刷新 `.vendor/<crate>-<ver>.patch` |
| `scripts/vendor-verify.sh` | 校验：基线 == registry 原始源，且「基线 + 补丁 == vendor 补丁文件」。非零退出即漂移 |
| `scripts/vendor-refresh.sh <crate> <新版本>` | 升级时把上一版补丁重放到新版本源码，成功写新基线；冲突则打印 FAILED hunk 并保留工作树 |

## 升级流程

```bash
# 1. 让新版本 crate 落到本地 registry
cargo update -p gpui-base --precise 1.1.0   # 或手改 Cargo.toml 后 cargo fetch
# 2. 重放补丁（冲突会列出 hunk，人工改完后重跑）
scripts/vendor-refresh.sh gpui-base 1.1.0
# 3. 用重放结果替换补丁树
rm -rf vendor/gpui-base && cp -r <重放出的树> vendor/gpui-base
# 4. 固化新版本号，刷新补丁并校验
#    （Cargo.toml 的 [patch] 指向 path，版本号写在 workspace.dependencies）
scripts/vendor-diff.sh && scripts/vendor-verify.sh
# 5. 回归
cargo test --workspace
```

`vendor-refresh.sh` 走的是 `patch --fuzz=2` 正向重放，适合小版本轮；**跨多个版本
（上游重写过被补丁的函数）时改走「试放 + 三项核对」**，见下方版本轮记录。

`scripts/vendor-verify.sh` 也可作为升级前的健康检查：只要它 OK，就说明
vendor 树与基线补丁没有漂移——**这也是目前唯一能发现「有人直接改了 vendor 却
没更新补丁」的手段**。

## 版本轮记录

**0.9.1 → 1.1.0（2026-12-24，跨 0.10/0.11/0.12/0.13/1.0/1.1 六个版本）**：旧补丁
25+1 hunk，`patch --fuzz=3 --forward` 直接叠到 1.1.0 原始源上 24 个自动落位，1 个
失败（`node.rs::render_table_rows` 被上游重写：去掉 `is_last_col`、单元格新增
`justify_center`）——手工融合：装饰仍走 `decorate_table_cell` / `decorate_table_row`，
保留上游新的「单元格内容垂直居中（浏览器 `td` 语义）」，slack 不再画竖线。

fuzz 落位必做三项核对（fuzz 3 会把上下文行贴到别的分支上——本轮就把一行
`[dsh]` 注释错插进了新函数体、留下引用已删除标识符的半成品）：

1. **标记所在函数序列**：对旧 vendor 文件与新文件各提取每个 `[dsh]` 标记所在
   的最近 `fn` 名，两个序列必须完全一致；
2. **新增行全在**：旧补丁的每条 `+` 行（长度 > 8）都必须能在新文件里找到；
3. **上游已删标识符清零**：对新函数体 grep 上游这轮删掉的名字（本轮 `is_last_col`）。

## 补丁清单（1.1.0 基线）

文件与动机见各处的 `[dsh]` 注释；按性质分两类：

**A. 可上游化**（web 对齐的排版/几何数值——值得给 gpui-kit 提 issue/PR）

- `gpui-base/src/text/style.rs`：`heading_line_height` 按标题级供行高
  （web `--dsw-font-markdown-h*` 标尺 30/28/26/24）。
- `gpui-base/src/text/node.rs`：markdown 排版对齐 web——li 6px 间距、圆点用
  次级色 marker、strong 600、标题边距/字重/行高、`hr`、`blockquote`、表格几何
  （无竖线、首末列贴边、单元格 10×16）、代码块 R16 与复制钮。
- `gpui-component/src/text/mod.rs`：把上述 style 定制接到组件的 markdown 渲染。
- `gpui-component/src/menu/{popup_menu,menu_item,dropdown_menu}.rs`：菜单外观
  覆盖位（2026-12-24，#147 菜单迁移）。官方 `PopupMenu` 把行几何（26px 行高 /
  8px 内距 / 14px 字）、卡 chrome（`popover_style`）、高亮配色（主题 `accent`——
  本仓 accent 是行内代码底色，亮色下近白）写死，应用层对不齐 web 标尺。补丁开
  五个只读样式位，均在官方内置样式**之后**落下（后者胜出）：
  `item_style` / `label_style` / `separator_style` / `container_style`（`StyleRefinement`）
  与 `highlight(bg, fg)`（危险项仍走官方 danger 配色）；设了 `item_style` 就不再套
  内置的固定行高（应用自带 `min_h`，与 web `min-height` 同义）。
  `DropdownMenuPopover` 另加 `open(bool)`（受控开合，透传 `Popover::open`）与
  `offset`（触发器到菜单的间距，默认 0.25rem）——hero 工作区菜单由 chip 与输入卡
  两处共同打开、模型菜单间距 8px，官方非受控下拉盖不住。全部经
  `crates/dsh-gpui/src/kit.rs` 的 `MenuRow` 使用，业务代码不直接拼样式位。
- `gpui-component/src/dialog/dialog.rs`：`Dialog::accessible_title(title)`（2026-12-24，
  #148 模态迁移）。官方只经 `.title(..)` 给对话框无障碍名称，且 `.title` 会连带
  渲染写死的标题行（16px / 600 / 行高 1.25、无上下内距）；本仓按 web Modal
  自己画头行（22/24/12 内距、16/24/500、警示图标、28px 关闭钮），补丁把「无障碍
  名称」与「官方标题行」解耦。卡的其余外观（底色 / 圆角 / 投影 / 宽度 / 内距）
  实例样式本就能盖，不需要补丁。经 `kit::modal` 使用。
- `gpui-component/src/tab/tab.rs`（2026-12-25，#149 会话头 tabs 迁移）：
  `Tab::underline_indicator(UnderlineIndicator)` 与 `Tab::ix` / `Tab::set_position`
  公开。官方 `Underline` 变体的激活条是 tab 的整宽底边框（2px、直角、不可内缩），
  hover 字色写死成激活色；web 的会话头 tab 是「左右各内缩 10px、R2、下探 1px压住
  分隔线」的圆角条，且无 hover 态。补丁让调用处给一个只读外观位（`inset` / `below` /
  `height` / `radius` / `hover_foreground`），设了就画一条绝对定位的条代替底边框
  （颜色仍取该状态自己的边框色，即主题 `primary`），并放开该 tab 的 `overflow_hidden`
  让条能探出底边。`ix` / `set_position` 原是 crate / 模块内可见（只由 `TabBar` 设），
  而前者同时是元素 id 与焦点句柄的键——本仓把 tab 直接放进 `gpui_base::Tabs`（要
  tablist 语义与方向键导航，不要 `TabBar` 的滑动指示器动画与横向滚动条），不公开
  会让同列表的 tab 共用一个焦点句柄。另加一条通用规则：调用处用 `.h(..)` 设过
  高度就不再套变体自己的高度（`.h` 与变体的 `.h` 写的是同一个样式精修，后写的
  官方值会盖掉调用处的；`.rounded(..)` 本来就是这个语义）。tab 的其余几何
  （35px 命中区 / 10px 内距 / 13·16·500）实例样式本就能盖。经
  `main.rs::render_tabs` 使用。
- `gpui-base/src/tree.rs`（2026-12-25，#152 文件树迁移）。官方 `Tree` 注册了
  `Confirm` 处理器（Enter 展开/收起选中的目录），但有两处缺口：① 与 `List`
  不同，`tree::init` 没在 `Tree` 键上下文里绑定 Enter——处理器只在祖先上下文
  自己绑了 Enter 时才跑得到（实机按 Enter 无反应）；② 选中的是叶子行时
  处理器把 `Confirm` 吞掉且不报告——web 的行是 `<button>`，Enter 会激活，
  文件树靠它用键盘打开文件。补丁：`init` 里补 `enter → Confirm`（与 `List`
  同款）；`on_action_confirm` 对非目录行发 `TreeEvent::Activated(id)`（加在
  既有枚举上，**不另开事件类型**——一个实体两个 `EventEmitter` 实现会让上游
  既有的 `cx.subscribe` 闭包推断不出事件类型）。虚拟列表、方向键、tree /
  treeitem 语义、滚动条与滚动回弹都是官方的，行内容自画（`main.rs::
  dock_tree_row`），行高 / 内距 / 缩进 / hover 底（主题 `list_hover`）实例
  样式与主题位盖得住，不需要更多补丁。
- `gpui-component/src/button/button.rs`（2026-12-25，#168 文件页搜索）：
  `Button::tooltip_max_width(Pixels)`。官方按钮的 tooltip 只收一段文字、不限宽
  ——文字多长气泡就多长；文件页搜索「为什么没有匹配项」的提示是一整句（开着
  全部过滤器时四十多个汉字），不限宽会横跨整个窗口。`Tooltip` 自身实现了
  `Styled`，设 `max_w` 即可让 GPUI 按字符折行，所以补丁只是给按钮加一个透传位
  （字段 + 构造方法 + 渲染处 `.when_some(.., max_w)`），不动 tooltip 的定位、
  延迟与动画。经 `main.rs::dock_tree_row` 的信息钮使用。
- `gpui-base/src/input/base/state.rs`（2026-12-25，#168 搜索设置面板）：结束输入法
  合成的那一下 Escape 只取消合成。官方 `escape()` 在合成中（`ime_marked_range`
  为 Some）先 `unmark_text`、然后照常往下走——开了 `clean_on_escape` 的输入框
  会顺势清空，否则上抛到后面的对话框 / 菜单把它们关掉；浏览器里合成中的按键
  带 `isComposing`，web 应用（含上游 `SearchSettings`）据此不理会这一下，所以
  上游不会因为取消一个候选词就关掉面板。补丁在 `unmark_text` 之后直接
  `return`（这一下被输入框消费），下一次 Escape 照常清空 / 上抛。Windows 平台层
  对合成中的 Escape 没有 `VK_PROCESSKEY` 之类的拦截，按键会进派发，所以这条在
  本机是实打实会碰到的。带单测
  `escape_that_ends_a_composition_keeps_the_text_and_the_dialog`（撤掉补丁即
  失败：字段被清空）。影响面是全部官方输入框——本仓各对话框 / 菜单里的输入框
  （含搜索设置的添加框）一并受益。

**B. 本地专用扩展点**（上游无对应接口，长期保留）

- `gpui-base/src/input/base/state.rs`：粘贴分流（图片落附件而非文本）、相对
  路径 opener 钩子（`try_relative_file_opener` / `dsh_openable`）。

升级时优先确认 A 类是否已进上游：已进则从补丁里删掉对应 hunk（改完跑
`vendor-diff.sh` 重新生成），B 类才需要长期重放。

## 与测试的关系

- `crates/dsh-gpui/tests/vendor_baseline.rs` 守着「基线存在 + 补丁非空」这两件
  结构性事实（不依赖 registry，CI 可跑）；逐字节校验交给
  `scripts/vendor-verify.sh`（需要本地 registry 里的同版本 crate）。
- 排版行为的回归仍由既有测试覆盖：`--test table_geometry`、`--lib ui_metrics`、
  以及 `regression-core.sh` 的实机取证。
