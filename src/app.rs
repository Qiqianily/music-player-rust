use gpui::{
    Context, IntoElement, ParentElement, Pixels, Render, SharedString, Styled as _, div, px,
};
use gpui_kit::{
    assets::IconName,
    base::{StyledExt, h_flex, v_flex},
    component::{ActiveTheme, Icon, Theme, ThemeRegistry},
    prelude::FluentBuilder,
};

use crate::{
    components::nav_item::custom_nav_item,
    page::Page,
    views::{self, header},
};
/// 应用程序的状态
/// page：当前页面
/// sidebar_w：左侧边栏宽度
///
pub struct MyApp {
    pub collapsed: bool,   // 侧边栏是否展开
    pub page: Page,        // 当前要展示的页面
    pub sidebar_w: Pixels, // 侧边栏宽度
}

impl MyApp {
    /// 构造函数
    /// page：页面索引
    /// cx：上下文
    ///
    /// 返回一个新的应用程序实例
    pub fn with(page: usize, cx: &mut Context<Self>) -> Self {
        let app = Self {
            collapsed: true,
            page: match page {
                1 => Page::Search,
                2 => Page::History,
                3 => Page::Library,
                4 => Page::Local,
                5 => Page::Settings,
                _ => Page::Home,
            },
            sidebar_w: px(200.),
        };
        let theme_name = SharedString::from("Ayu Dark");
        Self::apply_theme(&theme_name, cx);
        app
    }

    // 按名字应用 ./themes 里注册的主题（init 回调和按钮点击共用）
    pub fn apply_theme(name: &SharedString, cx: &mut gpui::App) {
        if let Some(theme) = ThemeRegistry::global(cx).themes().get(name).cloned() {
            Theme::update(cx, |current| current.apply_config(&theme));
        }
    }
}

impl Render for MyApp {
    fn render(
        &mut self,
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) -> impl gpui::prelude::IntoElement {
        let entity = cx.entity();
        let page = self.page;
        let right_content = match self.page {
            Page::Home => views::home::render(self, window, cx).into_any_element(),
            Page::Search => views::search::render(self, window, cx).into_any_element(),
            Page::History => views::history::render(self, window, cx).into_any_element(),
            Page::Library => views::library::render(self, window, cx).into_any_element(),
            Page::Local => views::local::render(self, window, cx).into_any_element(),
            Page::Settings => views::settings::render(self, window, cx).into_any_element(),
        };
        // 侧边栏内容（分组标题 + 自定义导航行）
        let sidebar_content = v_flex()
            .w_full()
            .h_full()
            .pt(px(24.)) // 为 macOS 交通灯留出顶部空间
            .px_3()
            .child(
                // 分组标题
                div()
                    .px_2()
                    .pb_4()
                    .child(
                        div()
                            .text_center()
                            .text_size(gpui::rems(1.8))
                            .font_bold()
                            .text_color(cx.theme().primary)
                            .child("我的音乐盒"),
                    )
                    .child(
                        div()
                            .text_center()
                            .text_size(gpui::rems(1.0))
                            .text_color(cx.theme().muted_foreground)
                            .child("收录了我常听的音乐"),
                    ),
            )
            .child(
                // 导航行（自定义，带指示条）
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(custom_nav_item(
                        "home",
                        IconName::LayoutDashboard,
                        "常 听",
                        Page::Home,
                        page,
                        &entity,
                        cx,
                    ))
                    .child(custom_nav_item(
                        "search",
                        IconName::Search,
                        "搜 索",
                        Page::Search,
                        page,
                        &entity,
                        cx,
                    ))
                    .child(custom_nav_item(
                        "history",
                        IconName::Inbox,
                        "历 史",
                        Page::History,
                        page,
                        &entity,
                        cx,
                    ))
                    .child(custom_nav_item(
                        "library",
                        IconName::Folder,
                        "乐 库",
                        Page::Library,
                        page,
                        &entity,
                        cx,
                    ))
                    .child(custom_nav_item(
                        "local",
                        IconName::Loader,
                        "本 地",
                        Page::Local,
                        page,
                        &entity,
                        cx,
                    )),
            )
            .child(div().flex_grow(1.)) // 把底部区域推到底
            .child(
                // 底部固定区域：搜索框 + 设置
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .pb_3()
                    .child(
                        // 搜索框（简化版，用 InputGroup 或直接 h_flex 模拟）
                        h_flex()
                            .w_full()
                            .h(px(32.))
                            .px_3()
                            .gap_2()
                            .items_center()
                            .rounded_md()
                            .bg(cx.theme().muted)
                            .child(
                                Icon::new(IconName::Search)
                                    .size(px(14.))
                                    .text_color(cx.theme().muted_foreground),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(cx.theme().muted_foreground)
                                    .child("Search"),
                            ),
                    )
                    .child(custom_nav_item(
                        "settings",
                        IconName::Settings,
                        "设 置",
                        Page::Settings,
                        page,
                        &entity,
                        cx,
                    )),
            );

        // 最外层布局：左侧边栏 + 右侧主内容
        h_flex()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child(
                div()
                    .w(self.sidebar_w)
                    .flex_shrink_0()
                    .h_full()
                    .border_r_1()
                    .border_color(cx.theme().border)
                    .bg(cx.theme().sidebar)
                    .child(sidebar_content),
            )
            .child(
                // 右侧主内容区
                v_flex()
                    .flex_grow(1.)
                    .min_w_0()
                    .overflow_hidden()
                    .h_full()
                    .p_8()
                    .when(page != Page::Settings, |this| {
                        this.child(header::render(self, window, cx))
                    })
                    .child(right_content),
            )
    }
}
