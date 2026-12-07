use std::time::Duration;

pub const EQ_BARS: usize = 6; // 播放时跳动的柱子数量
pub const EQ_HEIGHTS: [f32; EQ_BARS] = [6., 11., 7., 10., 8., 5.];

pub const BASE_FETCH_VIDEO_API_URL: &str = "https://api.bilibili.com/x/web-interface/view";
pub const BASE_FETCH_AUDIO_API_URL: &str = "https://api.bilibili.com/x/player/playurl?fnval=16";

/// B 站 API 请求接口
pub const BILI_API: &str = "https://api.bilibili.com";
/// B 站网址
pub const BILI_HOME: &str = "https://www.bilibili.com";
/// 登陆接口
pub const PASSPORT_HOST: &str = "https://passport.bilibili.com";
/// ★ 浏览器 Referer 是带尾斜杠的 origin 形态，与 cookie 基准 URL 分开定义。
pub const BILI_REFERER: &str = "https://www.bilibili.com/";
/// 浏览器身份 windows
pub const UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36";
/// 浏览器身份 macos
pub const UA_MAC: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/157.0.0.0 Safari/537.36";
/// 接口请求最小间隔，避免触发风控
pub const MIN_REQUEST_INTERVAL: Duration = Duration::from_millis(400);
/// mixin_key 缓存有效期为 12 个小时
pub const MIXIN_KEY_TTL: Duration = Duration::from_secs(12 * 3600);
/// 保存 Cookies 要用的 SERVICE 名字
pub const SERVICE: &str = "blayer";
/// 保存 Cookies 要用的 ACCOUNT
pub const ACCOUNT: &str = "bilibili-session";
/// 侧栏宽度（逻辑像素），窗口布局里可直接复用
pub const SIDEBAR_WIDTH: f32 = 220.0;
/// 折叠态侧栏宽度（逻辑像素）
pub const SIDEBAR_COLLAPSED_WIDTH: f32 = 64.0;
