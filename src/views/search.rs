use gpui_kit::{ParentElement, Styled as _, base::h_flex, component::ActiveTheme};

use crate::app::MyApp;

pub fn render(
    _app: &mut MyApp,
    _window: &mut gpui_kit::Window,
    cx: &mut gpui_kit::Context<MyApp>,
) -> impl gpui_kit::IntoElement {
    let theme = cx.theme();
    h_flex()
        .gap_6()
        .child("Search page")
        .text_3xl()
        .text_color(theme.colors.accent)
}
