use std::sync::Arc;

use gpui::{
    AppContext, Context, Entity, IntoElement, ParentElement, Pixels, Render, SharedString,
    Styled as _, div,
};
use gpui_kit::{
    base::{h_flex, v_flex},
    component::ActiveTheme,
    prelude::FluentBuilder,
};

use crate::{
    bili::client::BiliClient,
    components::sidebar::{sidebar, sidebar_width},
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
        let collapsed = false;
        let sidebar_with = sidebar_width(collapsed);
        let app = Self {
            collapsed,
            page: match page {
                1 => Page::Search,
                2 => Page::History,
                3 => Page::Library,
                4 => Page::Local,
                5 => Page::Login,
                6 => Page::Settings,
                _ => Page::Home,
            },
            sidebar_w: sidebar_with,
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
        Ok(app)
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
            Page::History => self.history.clone().into_any_element(),
            Page::Library => self.library.clone().into_any_element(),
            Page::Local => self.local.clone().into_any_element(),
            // 直接 clone 这个 Entity，GPUI 会自动调用它的 Render trait！
            Page::Login => self.login.clone().into_any_element(),
            Page::Settings => self.settings.clone().into_any_element(),
        };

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
                    .child(sidebar(page, self.collapsed, self.sidebar_w, &entity, cx)),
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
