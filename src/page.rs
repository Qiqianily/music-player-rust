/// 页面的枚举
/// Home：主页
/// Search：搜索
/// History：历史
/// Library：库
/// Local：本地音乐
/// Settings：设置
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Home,
    Search,
    History,
    Library,
    Local,
    Login,
    Settings,
}
