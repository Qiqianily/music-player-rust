use gpui_kit::{ParentElement as _, Render, Styled as _, component::ActiveTheme, div};

pub struct HistoryState;

impl Render for HistoryState {
    fn render(
        &mut self,
        _window: &mut gpui_kit::Window,
        cx: &mut gpui_kit::prelude::Context<Self>,
    ) -> impl gpui_kit::prelude::IntoElement {
        let theme = cx.theme();
        div()
            .flex()
            .flex_col()
            .gap_6()
            .child("History page")
            .text_3xl()
            .text_color(theme.colors.accent)
    }
}
