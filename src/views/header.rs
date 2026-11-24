use gpui::{IntoElement, ParentElement, Styled as _, Window};
use gpui_kit::{base::v_flex, component::ActiveTheme};

use crate::app::MyApp;

pub fn render(
    _app: &mut MyApp,
    _window: &mut Window,
    cx: &mut gpui::Context<MyApp>,
) -> impl IntoElement {
    let theme = cx.theme();
    v_flex()
        .gap_6()
        .child("Header page")
        .text_3xl()
        .text_color(theme.colors.accent)
}
