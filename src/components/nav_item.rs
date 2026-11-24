use gpui::{
    App, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div,
    px,
};
use gpui_kit::{
    assets::IconName,
    base::{StyledExt, h_flex},
    component::{ActiveTheme, Icon},
    prelude::FluentBuilder,
};

use crate::{app::MyApp, page::Page};

/// 导航项的函数
/// id：导航项的唯一标识
/// icon：图标名称
/// label：导航项的标签
/// target：目标页面
/// current：当前页面
/// entity：应用实体
/// cx: 上下文
/// 返回一个 IntoElement
pub fn custom_nav_item(
    id: &'static str,
    icon: IconName,
    label: &'static str,
    target: Page,
    current: Page,
    entity: &gpui::Entity<MyApp>,
    cx: &mut App,
) -> impl IntoElement {
    let active = current == target;
    let entity = entity.clone();
    h_flex()
        .id(id)
        .relative()
        .w_full()
        .h(px(46.))
        .px_6()
        .gap_6()
        .items_center()
        .rounded_md()
        .cursor_pointer()
        .when(active, |this| {
            this.bg(cx.theme().primary.opacity(0.6))
                .text_color(cx.theme().accent)
        })
        .hover(|this| {
            this.bg(cx.theme().primary.opacity(0.4))
                .text_color(cx.theme().accent)
        })
        .child(
            div()
                .absolute()
                .left(px(0.))
                .top(px(8.))
                .w(px(6.))
                .rounded_full()
                .bg(cx.theme().primary)
                .when(!active, |this| this.opacity(0.0)),
        )
        .child(Icon::new(icon).size(px(26.)))
        .child(div().text_lg().font_bold().child(label))
        .on_click(move |_, _, cx| {
            entity.update(cx, |app, cx| {
                app.page = target;
                cx.notify();
            })
        })
}
