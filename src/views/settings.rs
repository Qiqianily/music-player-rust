use gpui_kit::{
    ParentElement as _, Render, SharedString, Styled as _,
    base::{StyledExt as _, h_flex, v_flex},
    component::{
        ActiveTheme, Theme, ThemeRegistry,
        button::{Button, ButtonVariants},
    },
    div,
    prelude::FluentBuilder,
};

/// 设置页面
pub struct MySettings;
impl MySettings {
    // 按名字应用 ./themes 里注册的主题（init 回调和按钮点击共用）
    pub fn apply_theme(name: &SharedString, cx: &mut gpui_kit::App) {
        if let Some(theme) = ThemeRegistry::global(cx).themes().get(name).cloned() {
            Theme::update(cx, |current| current.apply_config(&theme));
        }
    }
}
impl Render for MySettings {
    fn render(
        &mut self,
        _window: &mut gpui_kit::Window,
        cx: &mut gpui_kit::prelude::Context<Self>,
    ) -> impl gpui_kit::IntoElement {
        let current = cx.theme().theme_name();
        let names: Vec<SharedString> = ThemeRegistry::global(cx).themes().keys().cloned().collect();
        v_flex()
            .size_full()
            .p_4()
            .gap_4()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child(div().child(format!("当前主题：{current}")).font_semibold())
            // ./themes 目录加载到的主题，点一个换一个
            .child(
                h_flex()
                    .gap_2()
                    .flex_wrap()
                    .children(names.into_iter().map(|name| {
                        let active = name == *current;
                        Button::new(format!("theme-{name}"))
                            .label(name.clone())
                            .cursor_pointer()
                            .when(active, |btn| btn.primary())
                            .on_click(cx.listener(move |_, _, _window, cx| {
                                // ✅ 按名字切主题：查表 + apply_config
                                MySettings::apply_theme(&name, cx);
                                // window.refresh();
                                cx.notify();
                            }))
                    })),
            )
            // 简单预览：色块 + 文字 + 按钮
            .child(
                h_flex().gap_2().children(
                    [
                        cx.theme().primary,
                        cx.theme().secondary,
                        cx.theme().accent,
                        cx.theme().danger,
                        cx.theme().success,
                        cx.theme().warning,
                    ]
                    .into_iter()
                    .map(|color| div().size_8().rounded_md().bg(color)),
                ),
            )
            .child(
                div()
                    .child("正文文字预览 The quick brown fox.")
                    .text_color(cx.theme().muted_foreground),
            )
            .child(Button::new("preview").primary().label("Primary 按钮"))
    }
}
