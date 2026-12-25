//! 资源源组合：图标基座来自官方 `gpui-kit-assets` crate（与
//! gpui-component 0.5.1 同源同版本，随依赖更新走），本地只维护自有
//! 资产（brands 与 3 个官方目录没有的 svg）。此前 88 个图标逐个
//! include_bytes! 手抄进仓库，升级依赖时无感漂移。

use gpui::{AssetSource, Result, SharedString};
use std::borrow::Cow;

/// 本地自有资产（官方 icons 目录之外的全部）。
const LOCAL: &[(&str, &[u8])] = &[
    // 鲸像品牌标（双鲸镜像，499×499 RGBA 可视区占 90%宽×60%高）：
    // whale-light = 白鲸（暗色主题用）、whale-black = 深鲸（浅色主题用），
    // 按 *图形颜色* 命名而非目标主题，选图用 theme::brand_logo()
    ("brands/whale-light.png", include_bytes!("../assets/brands/whale-light.png")),
    ("brands/whale-black.png", include_bytes!("../assets/brands/whale-black.png")),
    ("brands/hero-glow.png", include_bytes!("../assets/brands/hero-glow.png")),
    ("icons/context-injection.svg", include_bytes!("../assets/icons/context-injection.svg")),
    ("icons/paperclip.svg", include_bytes!("../assets/icons/paperclip.svg")),
    ("icons/document-file.svg", include_bytes!("../assets/icons/document-file.svg")),
    ("icons/clock.svg", include_bytes!("../assets/icons/clock.svg")),
    // 工作区文件树 / 预览 / 搜索设置「还原默认列表」的重载钮（上游
    // IconRefreshOutlineRegular artwork，Regular 描边 1）
    ("icons/refresh.svg", include_bytes!("../assets/icons/refresh.svg")),
    // 文件页搜索栏的「显示隐藏项」眼睛、清除钮与「为什么没有匹配项」信息钮
    //（上游 IconEyeOutlineRegular / IconEyeOffOutlineRegular / IconSearchOutlineRegular /
    // IconCloseOutlineRegular / IconInfoOutlineRegular artwork）
    ("icons/eye.svg", include_bytes!("../assets/icons/eye.svg")),
    ("icons/eye-off.svg", include_bytes!("../assets/icons/eye-off.svg")),
    ("icons/search.svg", include_bytes!("../assets/icons/search.svg")),
    ("icons/close.svg", include_bytes!("../assets/icons/close.svg")),
    ("icons/info.svg", include_bytes!("../assets/icons/info.svg")),
    // 搜索设置面板的「添加排除规则」加号与规则行删除钮（上游
    // IconPlusOutlineRegular / IconTrashOutlineRegular artwork）
    ("icons/plus.svg", include_bytes!("../assets/icons/plus.svg")),
    ("icons/trash.svg", include_bytes!("../assets/icons/trash.svg")),
    ("icons/wrap.svg", include_bytes!("../assets/icons/wrap.svg")),
    ("icons/nowrap.svg", include_bytes!("../assets/icons/nowrap.svg")),
    ("icons/database.svg", include_bytes!("../assets/icons/database.svg")),
    // 权限预设盾标（上游 PermissionSelect permissionGlyphs 三态 + 纯轮廓）
    ("icons/shield.svg", include_bytes!("../assets/icons/shield.svg")),
    (
        "icons/permission-readonly.svg",
        include_bytes!("../assets/icons/permission-readonly.svg"),
    ),
    (
        "icons/permission-workspace.svg",
        include_bytes!("../assets/icons/permission-workspace.svg"),
    ),
    (
        "icons/permission-full.svg",
        include_bytes!("../assets/icons/permission-full.svg"),
    ),
    ("filetype/folder-body.svg", include_bytes!("../assets/filetype/folder-body.svg")),
    ("filetype/folder-mark.svg", include_bytes!("../assets/filetype/folder-mark.svg")),
    ("filetype/code-body.svg", include_bytes!("../assets/filetype/code-body.svg")),
    ("filetype/excel-body.svg", include_bytes!("../assets/filetype/excel-body.svg")),
    ("filetype/html-body.svg", include_bytes!("../assets/filetype/html-body.svg")),
    ("filetype/image-body.svg", include_bytes!("../assets/filetype/image-body.svg")),
    ("filetype/markdown-body.svg", include_bytes!("../assets/filetype/markdown-body.svg")),
    ("filetype/other-body.svg", include_bytes!("../assets/filetype/other-body.svg")),
    ("filetype/pdf-body.svg", include_bytes!("../assets/filetype/pdf-body.svg")),
    ("filetype/ppt-body.svg", include_bytes!("../assets/filetype/ppt-body.svg")),
    ("filetype/video-body.svg", include_bytes!("../assets/filetype/video-body.svg")),
    ("filetype/word-body.svg", include_bytes!("../assets/filetype/word-body.svg")),
    ("filetype/code-mark.svg", include_bytes!("../assets/filetype/code-mark.svg")),
    ("filetype/excel-mark.svg", include_bytes!("../assets/filetype/excel-mark.svg")),
    ("filetype/html-mark.svg", include_bytes!("../assets/filetype/html-mark.svg")),
    ("filetype/image-mark.svg", include_bytes!("../assets/filetype/image-mark.svg")),
    ("filetype/markdown-mark.svg", include_bytes!("../assets/filetype/markdown-mark.svg")),
    ("filetype/pdf-mark.svg", include_bytes!("../assets/filetype/pdf-mark.svg")),
    ("filetype/ppt-mark.svg", include_bytes!("../assets/filetype/ppt-mark.svg")),
    ("filetype/video-mark.svg", include_bytes!("../assets/filetype/video-mark.svg")),
    ("filetype/word-mark.svg", include_bytes!("../assets/filetype/word-mark.svg")),
    // 任务清单面板头行图标（上游 IconChecklistOutlineRegular 的本地近似）
    ("icons/todo-list.svg", include_bytes!("../assets/icons/todo-list.svg")),
];

pub struct AppAssets {
    icons: gpui_kit_assets::Assets,
}

impl AppAssets {
    pub fn new() -> Self {
        Self { icons: gpui_kit_assets::Assets }
    }
}

impl Default for AppAssets {
    fn default() -> Self {
        Self::new()
    }
}

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if path.is_empty() {
            return Ok(None);
        }
        if let Some((_, bytes)) = LOCAL.iter().find(|(p, _)| *p == path) {
            return Ok(Some(Cow::Borrowed(*bytes)));
        }
        // 官方源 miss 时返回 Err（anyhow "could not find asset"）——
        // 组合语义里等价于 None
        match self.icons.load(path) {
            Ok(found) => Ok(found),
            Err(_) => Ok(None),
        }
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut out: Vec<SharedString> = self.icons.list(path).unwrap_or_default();
        for (p, _) in LOCAL {
            if p.starts_with(path) {
                out.push((*p).into());
            }
        }
        Ok(out)
    }
}
