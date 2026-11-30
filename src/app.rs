use std::sync::Arc;

use gpui::{
    AppContext, Context, Entity, IntoElement, ParentElement, Pixels, Render, SharedString,
    Styled as _, div, px,
};
use gpui_kit::{
    assets::IconName,
    base::{StyledExt, h_flex, v_flex},
    component::{ActiveTheme, Icon},
    prelude::FluentBuilder,
};

use crate::{
    bili::client::BiliClient,
    components::nav_item::custom_nav_item,
    models::home::HomeState,
    page::Page,
    views::{
        self, header::HeaderState, history::HistoryState, library::LibraryState, local::LocalState,
        login::LoginView, settings::MySettings,
    },
};
/// 应用程序的状态
/// page：当前页面
/// sidebar_w：左侧边栏宽度
///
pub struct MyApp {
    pub collapsed: bool,               // 侧边栏是否展开
    pub page: Page,                    // 当前要展示的页面
    pub sidebar_w: Pixels,             // 侧边栏宽度
    pub header: Entity<HeaderState>,   // header 页面
    pub history: Entity<HistoryState>, // history 页面
    pub home: HomeState,               // Home 页面
    pub library: Entity<LibraryState>, // library 页面
    pub local: Entity<LocalState>,     // local 页面
    pub login: Entity<LoginView>,      // login 页面
    pub settings: Entity<MySettings>,  // 设置页面
    pub client: Arc<BiliClient>,       // B 站 Client
}

impl MyApp {
    /// 构造函数
    /// page：页面索引
    /// cx：上下文
    ///
    /// 返回一个新的应用程序实例
    pub fn new(page: usize, cx: &mut Context<Self>) -> anyhow::Result<Self> {
        let client = Arc::new(BiliClient::new()?);
        // 使用 cx.new 初始化一个实体
        let login_page = cx.new(|cx| LoginView::new(client.clone(), cx));
        // header page
        let header_page = cx.new(|_cx| HeaderState);
        // history page
        let history_page = cx.new(|_cx| HistoryState);
        // library page
        let library_page = cx.new(|_cx| LibraryState);
        // local page
        let local_page = cx.new(|_cx| LocalState);
        // settings page
        let my_settings = cx.new(|_cx| MySettings);
        let app = Self {
            collapsed: true,
            page: match page {
                1 => Page::Search,
                2 => Page::History,
                3 => Page::Library,
                4 => Page::Local,
                5 => Page::Login,
                6 => Page::Settings,
                _ => Page::Home,
            },
            sidebar_w: px(200.),
            login: login_page,
            header: header_page,
            history: history_page,
            home: HomeState::default(),
            library: library_page,
            local: local_page,
            client: client.clone(),
            settings: my_settings,
        };
        let theme_name = SharedString::from("Ayu Dark");
        MySettings::apply_theme(&theme_name, cx);
        // 2. 调用抽离的异步检查关联函数
        // Self::spawn_login_status_check(client, cx);
        Ok(app)
    }
    //     fn spawn_login_status_check(client: Arc<BiliClient>, cx: &mut Context<Self>) {
    //         cx.spawn(|this: WeakEntity<MyApp>, mut cx: AsyncApp| async move {
    //             let is_logged_in = tokio::spawn(async move { false }).await.unwrap_or(false);
    //
    //             let _ = this.update(&mut cx, |app_state: &mut MyApp, cx| {
    //                 if is_logged_in {
    //                     app_state.page = Page::Home;
    //                 } else {
    //                     app_state.page = Page::Login;
    //                 }
    //
    //                 cx.notify();
    //             });
    //         })
    //         .detach();
    //     }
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
            Page::History => self.history.clone().into_any_element(),
            Page::Library => self.library.clone().into_any_element(),
            Page::Local => self.local.clone().into_any_element(),
            // 直接 clone 这个 Entity，GPUI 会自动调用它的 Render trait！
            Page::Login => self.login.clone().into_any_element(),
            Page::Settings => self.settings.clone().into_any_element(),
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
                    ))
                    .child(custom_nav_item(
                        "login",
                        IconName::User,
                        "登 陆",
                        Page::Login,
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
                    .when(page != Page::Settings && page != Page::Login, |this| {
                        this.child(self.header.clone().into_any_element())
                    })
                    .child(right_content),
            )
    }
}
