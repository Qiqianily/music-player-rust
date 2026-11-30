use gpui::{IntoElement, ParentElement, Render, Styled as _, Window, div};
use gpui_kit::component::ActiveTheme;

pub struct LibraryState;

impl Render for LibraryState {
    fn render(
        &mut self,
        _window: &mut Window,
        cx: &mut gpui::prelude::Context<Self>,
    ) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .flex()
            .flex_col()
            .gap_6()
            .child("Library page")
            .text_3xl()
            .text_color(theme.colors.accent)
    }
}
