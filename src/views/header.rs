use gpui_kit::{ParentElement as _, Render, Styled as _, base::v_flex, component::ActiveTheme};

pub struct HeaderState;

impl Render for HeaderState {
    fn render(
        &mut self,
        _window: &mut gpui_kit::Window,
        cx: &mut gpui_kit::prelude::Context<Self>,
    ) -> impl gpui_kit::prelude::IntoElement {
        let theme = cx.theme();
        v_flex()
            .gap_6()
            .child("Header page")
            .text_3xl()
            .text_color(theme.colors.accent)
    }
}
