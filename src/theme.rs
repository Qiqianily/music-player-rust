use std::path::PathBuf;

use gpui_kit::SharedString;
use gpui_kit::component::{Theme, ThemeRegistry};

/// 按名字应用 ./themes 里注册的主题（init 回调和按钮点击共用）
pub fn apply_theme(name: &SharedString, cx: &mut gpui_kit::App) {
    if let Some(theme) = ThemeRegistry::global(cx).themes().get(name).cloned() {
        Theme::update(cx, |current| current.apply_config(&theme));
    }
}

/// 初始化主题目录下的主题信息
pub fn init_theme(cx: &mut gpui_kit::App) {
    let theme_name = SharedString::from("Ayu Dark");
    // Load and watch themes from ./themes directory
    if let Err(err) = ThemeRegistry::watch_dir(PathBuf::from("./themes"), cx, move |cx| {
        if let Some(theme) = ThemeRegistry::global(cx).themes().get(&theme_name).cloned() {
            Theme::update(cx, |current| current.apply_config(&theme));
        }
    }) {
        // todo!
        println!("Failed to watch themes directory: {}", err);
    }
}
