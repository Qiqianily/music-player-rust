use gpui::{IntoElement, ParentElement, Render, Styled as _, Window};
use gpui_kit::{base::v_flex, component::ActiveTheme};

pub struct HeaderState;
impl Render for HeaderState {
    fn render(
        &mut self,
        _window: &mut Window,
        cx: &mut gpui::prelude::Context<Self>,
    ) -> impl IntoElement {
        let theme = cx.theme();
        v_flex()
            .gap_6()
            .child("Header page")
            .text_3xl()
            .text_color(theme.colors.accent)
    }
}
