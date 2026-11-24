use gpui::{IntoElement, ParentElement, Styled as _, Window, div};
use gpui_kit::component::ActiveTheme;

use crate::app::MyApp;

pub fn render(
    _app: &mut MyApp,
    _window: &mut Window,
    cx: &mut gpui::Context<MyApp>,
) -> impl IntoElement {
    let theme = cx.theme();
    div()
        .flex()
        .flex_col()
        .gap_6()
        .child("History page")
        .text_3xl()
        .text_color(theme.colors.accent)
}
