use gpui_kit::{
    App, Hsla, InteractiveElement, IntoElement, ParentElement as _, Pixels,
    StatefulInteractiveElement, Styled as _,
    assets::IconName,
    base::{StyledExt, h_flex, v_flex},
    component::{ActiveTheme, Icon},
    div,
    prelude::FluentBuilder,
    px, rems,
};

use crate::{
    app::MyApp,
    components::nav_item::custom_nav_item,
    constants::{SIDEBAR_COLLAPSED_WIDTH, SIDEBAR_WIDTH},
    page::Page,
};
/// 按折叠状态给出目标宽度。供 `MyApp` 初始化与折叠切换时统一取值，
/// 避免 240 / 64 两个数字散落在多处。
pub fn sidebar_width(collapsed: bool) -> Pixels {
    px(if collapsed {
        SIDEBAR_COLLAPSED_WIDTH
    } else {
        SIDEBAR_WIDTH
    })
}
// 品牌徽标，同时承担折叠/展开开关
///
/// 展开态点击收起、折叠态点击展开；两种状态共用同一个蓝色方块与 Disc3 图标，
/// 因此右上角不再需要独立的折叠按钮。`on_click` 只在这里翻转状态，
/// 回调执行时实体已脱离 render 的 update，故 `entity.update` 是安全的。
fn brand_toggle(entity: gpui_kit::Entity<MyApp>, primary: Hsla) -> impl IntoElement {
    div()
        .id("sidebar-brand-toggle")
        .w(px(38.))
        .h(px(38.))
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded_lg()
        .bg(primary)
        .cursor_pointer()
        // 轻微变淡作为可点击反馈，不额外增加背景块或描边
        .hover(move |style| style.bg(primary.opacity(0.82)))
        .child(
            Icon::new(IconName::Disc3)
                .size(px(22.))
                .text_color(gpui_kit::white()),
        )
        .on_click(move |_, _, cx| {
            entity.update(cx, |app, cx| {
                app.collapsed = !app.collapsed;
                app.sidebar_w = sidebar_width(app.collapsed);
                cx.notify();
            })
        })
}

/// 完整侧边栏：品牌区 / 分组导航 / 弹性空白 / 分隔线 / 底部组（设置 → 登录）
///
/// `collapsed` 与 `sidebar_w` 必须由调用方（`Render::render`）从
/// `self.collapsed` / `self.sidebar_w` 传入：宽度是唯一数据源，本函数不再自行推断。
/// 不要在函数内部用 `entity.read(cx)` 读取：render 期间实体正处于 being-updated，
/// 会触发 `cannot read MyApp while it is already being updated` 的 panic。
pub fn sidebar(
    page: Page,
    collapsed: bool,
    sidebar_w: Pixels,
    entity: &gpui_kit::Entity<MyApp>,
    cx: &mut App,
) -> impl IntoElement {
    let primary = cx.theme().primary.opacity(1.0);
    let fg = cx.theme().foreground.opacity(1.0);
    let muted_fg = cx.theme().muted_foreground.opacity(1.0);
    let border = cx.theme().border.opacity(0.7);
    let surface = cx.theme().muted.opacity(0.28);

    // ---- 品牌区 ----
    // 字号整体放大：标题 1.05rem → 1.3rem，副标题 text_xs → text_sm
    let title_block = v_flex()
        .gap(px(3.))
        .child(
            div()
                .text_size(rems(1.3))
                .font_bold()
                .text_color(fg)
                .child("我的音乐盒"),
        )
        .child(
            div()
                .text_sm()
                .text_color(muted_fg)
                .child("收录了我常听的音乐"),
        );

    // 品牌徽标本身即开关：展开态点击收起、折叠态点击展开，右上角不再有独立按钮。
    let brand = h_flex()
        .w_full()
        .pb(px(22.))
        .gap(px(10.))
        .items_center()
        .child(brand_toggle(entity.clone(), primary))
        .when(!collapsed, move |this| {
            this.px(px(4.)).child(title_block).child(div().flex_1())
        })
        .when(collapsed, |this| this.justify_center());

    // ---- 导航组 ----
    let nav_group = v_flex()
        .w_full()
        .gap(px(2.))
        .child(custom_nav_item(
            "home",
            IconName::House,
            "常听",
            Page::Home,
            page,
            entity,
            collapsed,
            cx,
        ))
        .child(custom_nav_item(
            "search",
            IconName::Search,
            "搜索",
            Page::Search,
            page,
            entity,
            collapsed,
            cx,
        ))
        .child(custom_nav_item(
            "history",
            IconName::Inbox,
            "历史",
            Page::History,
            page,
            entity,
            collapsed,
            cx,
        ))
        .child(custom_nav_item(
            "library",
            IconName::Library,
            "乐库",
            Page::Library,
            page,
            entity,
            collapsed,
            cx,
        ))
        .child(custom_nav_item(
            "local",
            IconName::HardDrive,
            "本地",
            Page::Local,
            page,
            entity,
            collapsed,
            cx,
        ));

    // ---- 底部组：设置在上，登录在下 ----
    let bottom_group = v_flex()
        .w_full()
        .gap(px(6.))
        .child(custom_nav_item(
            "settings",
            IconName::Settings,
            "设置",
            Page::Settings,
            page,
            entity,
            collapsed,
            cx,
        ))
        .child(custom_nav_item(
            "login",
            IconName::UserRound,
            "登录",
            Page::Login,
            page,
            entity,
            collapsed,
            cx,
        ));

    v_flex()
        .w(sidebar_w)
        .h_full()
        .flex_shrink_0()
        .bg(surface)
        .border_r_1()
        .border_color(border)
        .pt(px(28.)) // 为 macOS 交通灯留顶部空间
        .px(px(if collapsed { 8. } else { 12. }))
        .pb(px(14.))
        .child(brand)
        .child(nav_group)
        .child(div().w_full().flex_1().min_h_0()) // 把底部区域推到底
        .child(div().w_full().h(px(1.)).bg(border).my(px(10.)))
        .child(bottom_group)
}
