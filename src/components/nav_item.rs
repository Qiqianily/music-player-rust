use gpui_kit::{
    InteractiveElement, IntoElement, ParentElement as _, StatefulInteractiveElement, Styled as _,
    assets::IconName,
    base::{StyledExt, h_flex},
    component::{ActiveTheme, Icon},
    div,
    prelude::FluentBuilder,
    px,
};

use crate::{app::MyApp, page::Page};

/// 单个导航项
///
/// - `id`：稳定且唯一的元素 ID（`.id()` 需要，用于跟踪 hover/click 状态）
/// - `icon` / `label`：图标与文字；`collapsed = true` 时只渲染图标
/// - `target` / `current`：目标页与当前页，用于计算选中态
/// - `entity`：应用实体，点击后写入 `app.page`
/// - `collapsed`：折叠态，隐藏文字与右侧箭头并居中图标
/// - `cx`：`&mut App`，用于读取主题
#[expect(
    clippy::too_many_arguments,
    reason = "8 个参数对应导航项独立配置，拆成结构体仅重新贴标签，无实际解耦收益"
)]
pub fn custom_nav_item(
    id: &'static str,
    icon: IconName,
    label: &'static str,
    target: Page,
    current: Page,
    entity: &gpui_kit::Entity<MyApp>,
    collapsed: bool,
    cx: &mut gpui_kit::App,
) -> impl IntoElement {
    let active = current == target;
    let entity = entity.clone();

    // 先把主题色取成 Copy 的 Hsla，后续闭包不再借用 cx。
    let active_bg = cx.theme().primary.opacity(0.12);
    let active_fg = cx.theme().primary.opacity(1.0);
    let idle_fg = cx.theme().muted_foreground.opacity(1.0);
    let hover_bg = cx.theme().muted.opacity(0.45);
    let hover_fg = cx.theme().foreground.opacity(1.0);
    let bar_fg = cx.theme().primary.opacity(1.0);
    let icon_fg = if active { active_fg } else { idle_fg };

    h_flex()
        .id(id)
        .relative()
        .w_full()
        .h(px(44.))
        .gap(px(12.))
        .items_center()
        .rounded_md()
        .cursor_pointer()
        .text_color(icon_fg)
        // 折叠时去掉左右内边距并居中；展开时保留 12px 内边距
        .when(collapsed, |this| this.px(px(0.)).justify_center())
        .when(!collapsed, |this| this.px(px(12.)))
        // 选中态：胶囊底色 + 左侧指示条（必须给高度）
        .when(active, |this| {
            this.bg(active_bg).child(
                div()
                    .absolute()
                    .left(px(0.))
                    .top(px(11.))
                    .w(px(3.))
                    .h(px(22.))
                    .rounded_full()
                    .bg(bar_fg),
            )
        })
        // 仅未选中项响应 hover，避免覆盖选中态
        .when(!active, |this| {
            this.hover(|style| style.bg(hover_bg).text_color(hover_fg))
        })
        .child(Icon::new(icon).size(px(22.)).text_color(icon_fg))
        // 展开态才渲染文字、弹性占位与右侧箭头
        .when(!collapsed, move |this| {
            this.child(
                div()
                    .text_base()
                    .when(active, |t| t.font_bold())
                    .child(label),
            )
            .child(div().flex_1())
            .when(active, |t| {
                t.child(
                    Icon::new(IconName::ChevronRight)
                        .size(px(16.))
                        .text_color(active_fg.opacity(0.55)),
                )
            })
        })
        .on_click(move |_, _, cx| {
            entity.update(cx, |app, cx| {
                app.page = target;
                cx.notify();
            })
        })
}
