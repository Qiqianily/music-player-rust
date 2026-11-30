//! B 站 API 客户端：reqwest 客户端、cookie 管理、WBI 签名请求、限速。
use anyhow::Context as _;
use reqwest::{
    cookie::{CookieStore, Jar},
    header::{HeaderValue, REFERER},
};
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::{
    sync::{Arc, LazyLock},
    time::{Duration, Instant},
};

use crate::{
    bili::{
        model::{ApiResp, NavData},
        wbi,
    },
    constants::{BILI_API, BILI_HOME, BILI_REFERER, MIN_REQUEST_INTERVAL, MIXIN_KEY_TTL, UA},
};
/// ★ 常量 URL 不可能解析失败：LazyLock 全局解析一次（首次访问即 fail-fast），
/// set_cookies / has_buvid3 从此不必返回 Result。
static HOME_URL: LazyLock<reqwest::Url> =
    LazyLock::new(|| reqwest::Url::parse(BILI_HOME).expect("BILI_HOME 常量非法"));

#[derive(Clone)]
pub struct BiliClient {
    /// 1. 底层 HTTP 客户端（连接池 + 默认头 + 超时策略）
    /// - reqwest::Client 内部本身就是 Arc 包裹的连接池，Clone 代价极低（只是引用计数 +1）
    /// - 整个程序应尽量复用同一个实例，避免每发一次请求就重建连接池/TLS 会话
    pub http: reqwest::Client,

    /// 2. Cookie 罐子，负责自动携带、保存、更新 Cookie（SESSDATA / bili_jct / buvid3 等）
    /// - 用 Arc 包裹是为了让多个 clone 出来的 BiliClient 共享同一份登录态
    /// - 扫码登录写入 Cookie 后，其他持有者立刻就能拿到，无需重新登录
    /// - 配合 reqwest 的 .cookie_provider(jar.clone()) 使用
    /// - 注意：Jar 通常是 reqwest::cookie::Jar，其本身线程安全，外层再套 Arc 是为了 clone 廉价
    pub jar: Arc<Jar>,

    /// 3. WBI 签名的 mixinKey 缓存（B站接口防爬用）
    /// - 外层 Mutex：多任务并发时要安全读写
    /// - Option：程序刚启动时还没拉过 nav 接口，key 是 None；
    /// - 首次需要签名时才向 /x/web-interface/nav 拉取并填充
    /// - String：mixinKey 本体（由 img_key + sub_key 经固定置换表拼接得到）
    /// - Instant：记录获取时间。B站 WBI key 每天会轮换，
    /// - 因此需要判断 (now - fetched_at) 是否超过某个 TTL（通常几小时到一天），过期则重新拉取
    /// - 用 Arc 包裹：多个 clone 共享同一份缓存，避免每个 clone 各自重复拉 key
    /// - 换 tokio Mutex：允许持锁跨刷新的 .await → 天然 single-flight。
    /// - std Mutex 的 guard 不能跨 await，所以做不了这件事
    mixin_key: Arc<tokio::sync::Mutex<Option<(String, Instant)>>>,

    /// 4. 上次请求的时间戳，用于请求限速（rate limiting）
    /// - 每次发请求前比对 now - last_req，若间隔小于阈值就 tokio::time::sleep 补足
    /// - 用 Arc<Mutex<..>> 是为了让所有 clone 出来的 BiliClient 共享同一个"节流闸门"
    /// - 否则每个 clone 各自限速，总 QPS 会翻倍，容易触发风控
    /// - 字段是 pub 之外唯一一个 (私有)，说明限速逻辑只允许 client.rs 内部使用
    /// - ★ Option：None = 从未发过请求。首个请求直接放行，
    /// - 且避免 Instant::now() - Duration 在极端环境下的 panic。
    last_req: Arc<tokio::sync::Mutex<Option<Instant>>>,
}

/// ★ 手写 Debug：Jar 的 derive(Debug) 会打印所有 cookie（含 SESSDATA），
/// 一条 {:?} 日志就会泄漏登录凭证。这里只输出摘要。
impl std::fmt::Debug for BiliClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BiliClient")
            .field("has_buvid3", &self.has_buvid3())
            .field(
                "mixin_key_cached",
                &self
                    .mixin_key
                    .try_lock()
                    .map(|g| g.is_some())
                    .unwrap_or(false),
            )
            .finish_non_exhaustive() // 将结构标记为非详尽，向读者表明在调试表示中未显示的还有其他字段。
    }
}

/// ★ 一次签名尝试的三种结局。首次和重试共用同一套判定规则。
enum Attempt<T> {
    Data(T),       // 成功
    Stale(String), // 疑似签名失效 → 允许刷新密钥重试（携带原因，便于诊断）
    Risk(String),  // 风控/HTTP 错误 → 绝不重试
}

impl BiliClient {
    pub fn new() -> anyhow::Result<Self> {
        // ── ① 创建 Cookie 罐 ─────────────────────────────────────────────
        // 先建 jar，因为下一步构建 http 时就要把它注册进 reqwest。
        // 扫码登录成功后，SESSDATA 等 Cookie 会由 reqwest 自动写入这个 jar；
        // 之后所有通过同一个 http 发出的请求都会自动带上 Cookie。
        let jar = Arc::new(Jar::default());

        // ── ② 构建 reqwest::Client ───────────────────────────────────────
        let http = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(5)) // 连接超时为 5s
            .timeout(Duration::from_secs(10)) // 超时为 10s
            // 2a. 注册 Cookie 提供者。
            //     这里 clone() 的是 Arc，只是引用计数 +1，两个指针指向同一个 Jar。
            //     为什么要 clone：reqwest::Client 内部需要长期持有一份 jar 来读写 Cookie，
            //     而我们的结构体字段也要持有一份（用于持久化登录态、清除 Cookie 等）。
            //     如果只给 reqwest 而自己不存，后续想主动操作 Cookie 就没法做了。
            .cookie_provider(jar.clone())
            // 2b. 全局默认 User-Agent。
            //     B站对无 UA 或明显非浏览器 UA 的请求会拒绝/降权，
            //     统一在客户端级别设置，避免每个请求手动加。
            .user_agent(UA)
            // 2c. 全局默认请求头。
            //     目前只设了 Referer = https://www.bilibili.com。
            //     B站大量接口会校验 Referer（防盗链/反爬），缺失会直接 403 或返回空数据，
            //     放在默认头里比每个请求单独塞更不容易漏。
            //     HeaderValue::from_static 是编译期常量，零运行时分配，适合固定头。
            .default_headers(
                [(REFERER, HeaderValue::from_static(BILI_REFERER))] // ★ 带尾斜杠
                    .into_iter()
                    .collect(),
            )
            // 2d. 完成构建。
            //     注意：reqwest 的 build() 失败通常是 TLS 后端初始化失败这类环境问题，
            //     new() 返回 Self 不带 Result，所以这里直接 expect panic。
            //     对一个 CLI/TUI 程序来说，启动即失败比到处传播错误更简单，
            //     但代价是 new() 不可恢复——如果你之后想做优雅降级，需要改成 Result<Self>。
            .build()
            .with_context(|| format!("构建 HTTP 客户端失败！（UA={UA}）"))?;

        // ── ③ 组装结构体 ─────────────────────────────────────────────────
        Ok(Self {
            http, // 已经吃掉了 jar.clone()，内部持有同一份 jar

            jar, // 结构体自己的那份 jar 句柄（与 http 内部是同一个 Jar）

            // 3a. WBI mixinKey 缓存初始为空。
            //     None 表示"还没拉过 key"，首次需要签名时会触发懒加载：
            //     请求 /x/web-interface/nav 拿 img_key + sub_key → 拼出 mixinKey 填进来。
            //     这样程序启动时不发多余请求，登录/搜索时按需拉取。
            mixin_key: Arc::new(tokio::sync::Mutex::new(None)),
            // 3b. 限速时间戳的"初始值"很关键：now - MIN_REQUEST_INTERVAL。
            //     如果把初始值设成 Instant::now()，那么启动后第一次请求就要等待
            //     整整一个 MIN_REQUEST_INTERVAL 才发得出去，白白卡顿。
            //     减一个间隔，意味着 (now - last_req) == MIN_REQUEST_INTERVAL，
            //     刚好满足"已过间隔"的判断，第一次请求立刻放行。
            //     这是一个典型的小技巧：让初始状态就是"刚刚发过请求并已等够时间"。
            last_req: Arc::new(tokio::sync::Mutex::new(None)),
        })
    }
    /// 简单限速：保证两次请求间隔不小于 MIN_REQUEST_INTERVAL
    async fn throttle(&self) {
        let target = {
            let mut last = self.last_req.lock().await;
            let now = Instant::now();
            let earliest = match *last {
                Some(prev) => prev + MIN_REQUEST_INTERVAL,
                None => now,
            };
            let target = earliest.max(now);
            *last = Some(target); // 预订这一个时间槽
            target
        }; // ← guard 在这里释放，锁不再跨 await
        // 计算要等多久，如果已经超过了就返回 zero.
        let wait = target.saturating_duration_since(Instant::now());
        if !wait.is_zero() {
            tokio::time::sleep(wait).await; // 卡死/取消只影响自己
        }
    }

    /// 向 cookie jar 写入一组 cookie（域 .bilibili.com）
    /// SESSDATA
    /// buvid3
    /// buvid4
    /// bili_jct
    /// DedeUserID
    pub fn set_cookies(&self, pairs: &[(String, String)]) {
        for (name, value) in pairs {
            self.jar.add_cookie_str(
                // &format!("{name}={value}; Domain=.bilibili.com; Path=/"),
                &format!("{name}={value}; Domain=.bilibili.com; Path=/"),
                &HOME_URL,
            );
        }
    }
    /// 只清登录态 cookie，保留 buvid3/buvid4 设备指纹。
    pub fn clear_login_cookies(&self) {
        // 你的 jar 里实际存在的登录 cookie 就这三个：
        //   SESSDATA   — 核心登录凭证
        //   bili_jct   — CSRF token
        //   DedeUserID — 用户 ID
        // buvid3 / buvid4 是设备指纹，必须保留
        const LOGIN_COOKIES: &[&str] = &["SESSDATA", "bili_jct", "DedeUserID"];

        for name in LOGIN_COOKIES {
            // reqwest::cookie::Jar 没有 remove，用 Max-Age=0 过期化旧值
            // Domain/Path 必须与 set_cookies 完全一致
            self.jar.add_cookie_str(
                &format!("{name}=; Domain=.bilibili.com; Path=/; Max-Age=0"),
                &HOME_URL,
            );
        }

        // 顺手清 WBI 签名密钥缓存（登录态变了，密钥应重新获取）
        if let Ok(mut key) = self.mixin_key.try_lock() {
            *key = None;
        }
    }

    /// 所有 GET 的唯一出口
    /// 传输层：限速 → 组装 → 发送。不读 body、不解析，职责最小化。
    /// pub(crate)：让兄弟模块（如扫码登录的 poll 轮询）复用同一条限速通道和同一个 jar，
    /// 保证 poll 响应的 Set-Cookie 也能自动入罐。
    /// false 是走限流，true 是跳过限流
    pub(crate) async fn get_raw(
        &self,
        url: &str,
        // 使用切片 &[(&str, String)] 而不是 Vec。
        // 好处是调用方既可以传数组，也可以传 Vec，不用发生所有权的转移。
        // 注意这里 Value 是 String 而不是 &str，因为有些参数（比如 WBI 签名、时间戳）是在运行时动态生成的，必须拥有所有权。
        params: &[(&str, String)],
        skip_throttle: bool, // 是否跳过限流
    ) -> anyhow::Result<reqwest::Response> {
        // 1. 限速拦截（防封号核心）
        if !skip_throttle {
            self.throttle().await; // ① 全局串行限速
        }
        // 2. 初始化 GET 请求
        let mut req = self.http.get(url); // ② UA/Referer/Cookie 由 Client 自动附加

        // 3. 动态追加 Query 参数
        // 如果参数不为空，调用 reqwest 的 .query() 方法。
        // 好处：reqwest 会自动帮你进行 URL 编码（处理空格、&=等特殊字符），防止 URL 拼接错误。
        if !params.is_empty() {
            req = req.query(params); // ③ 非签名参数交给 reqwest 做百分号编码
        } //    （签名请求 params 为空，query 已在 URL 里）

        // 4. 发送请求并处理错误
        // .send().await 发起真实的网络 I/O 请求。
        // context()，如果请求失败（比如断网、DNS 解析失败、超时），
        // 会在错误链最外层包裹上“网络请求失败”，方便最终给用户提示或排查。
        req.send().await.context("网络请求失败")
    }

    /// 解析统一响应外壳，code != 0 转为错误
    /// ① HTTP 状态非 2xx → 错误（附 body 片段：风控时可能返回 HTML，便于诊断）
    /// ② 业务 code != 0 → 翻译成可读错误
    /// ③ code=0 但 data 缺失/null → "空数据"错误
    async fn parse_envelope<T: DeserializeOwned>(
        &self,
        resp: reqwest::Response,
    ) -> anyhow::Result<T> {
        // 查看状态码
        let status = resp.status();
        let body = resp.bytes().await?; // 先收全量字节：即使 HTTP 失败也能展示 body
        // from_utf8_lossy：错误 body 可能是 HTML/非 UTF-8，lossy 保证诊断信息不丢也不 panic
        if !status.is_success() {
            return Err(anyhow::anyhow!(
                "HTTP {status}: {}",
                String::from_utf8_lossy(&body)
            ));
        }
        let parsed: ApiResp<T> =
            serde_json::from_slice(trim_json_prefix(&body)).context("响应 JSON 解析失败")?;
        if parsed.code != 0 {
            return Err(anyhow::anyhow!(api_error_message(
                parsed.code,
                &parsed.message
            )));
        }
        parsed.data.ok_or_else(|| anyhow::anyhow!("接口返回空数据"))
    }
    /// 通用 GET + JSON 解析（非签名接口，默认 api.bilibili.com）
    ///
    /// 泛型约束 DeserializeOwned 的原因：反序列化发生在函数内部，body 是本地字节，
    /// T 不能借用调用方的数据（等价于 for<'de> Deserialize<'de>）。
    /// 参数类型 &[(&str, String)]：key 用字面量 &'static str，value 用运行时 String，
    /// 调用方不必为每个 key 构造临时 String。
    pub async fn get_json<T: DeserializeOwned>(
        &self,
        path: &str,
        params: &[(&str, String)],
    ) -> anyhow::Result<T> {
        self.get_json_at(BILI_API, path, params).await
    }

    /// 通用 GET + JSON 解析（可指定 host，如 passport.bilibili.com）
    ///
    /// 可指定 host 的版本：扫码登录的 generate/poll 在 passport.bilibili.com，
    /// 与 api 不同域，但共享同一个 jar（Domain=.bilibili.com 让登录态跨域可见）。
    /// 流程：get_raw（限速+发送）→ parse_envelope（三道闸）。
    pub async fn get_json_at<T: DeserializeOwned>(
        &self,
        host: &str,
        path: &str,
        params: &[(&str, String)],
    ) -> anyhow::Result<T> {
        let resp = self
            .get_raw(&format!("{host}{path}"), params, false)
            .await?;
        self.parse_envelope(resp).await
    }

    /// 是否已有 buvid3 cookie
    /// ★ 精确按名字匹配，避免子串误命中；不再返回 Result。
    pub fn has_buvid3(&self) -> bool {
        self.jar
            .cookies(&HOME_URL)
            .and_then(|h| {
                h.to_str().ok().map(|s| {
                    s.split(";")
                        .any(|kv| kv.trim_start().starts_with("buvid3="))
                })
            })
            .unwrap_or(false)
    }

    /// 初始化 buvid3/buvid4（风控前置条件）
    /// 添加设备指纹
    pub async fn ensure_buvid(&self) -> anyhow::Result<()> {
        if self.has_buvid3() {
            return Ok(());
        }
        let data: FingerSpi = self
            .get_json("/x/frontend/finger/spi", &[])
            .await
            .context("获取 buvid 失败")?;
        if data.b_3.is_empty() {
            return Err(anyhow::anyhow!("buvid 接口返回为空"));
        }
        // 写入 cookies 中
        self.set_cookies(&[
            ("buvid3".to_string(), data.b_3),
            ("buvid4".to_string(), data.b_4),
        ]);
        Ok(())
    }

    /// ★ DRY：check_login 与 fetch_mixin_key 共用同一段 nav 请求+解析。
    async fn nav(&self) -> anyhow::Result<ApiResp<NavData>> {
        let resp = self
            .get_raw(&format!("{BILI_API}/x/web-interface/nav"), &[], false)
            .await
            .context("请求 nav 失败")?;
        let body = resp.bytes().await?;
        serde_json::from_slice(trim_json_prefix(&body)).context("解析 nav 失败")
    }
    /// ★ 纯取钥：nav → img/sub → mixin_key。不读写缓存锁（锁由调用方持有）。
    async fn fetch_mixin_key(&self) -> anyhow::Result<String> {
        let parsed = self.nav().await?;
        if !matches!(parsed.code, 0 | -101) {
            return Err(anyhow::anyhow!(api_error_message(
                parsed.code,
                &parsed.message
            )));
        }
        let data = parsed
            .data
            .ok_or_else(|| anyhow::anyhow!("nav 未返回数据"))?;
        let img = key_from_url(&data.wbi_img.img_url);
        let sub = key_from_url(&data.wbi_img.sub_url);
        if img.is_empty() || sub.is_empty() {
            return Err(anyhow::anyhow!("nav 未返回 wbi_img（接口变更？）"));
        }
        let mk = wbi::get_mixin_key(&img, &sub);
        if mk.is_empty() {
            return Err(anyhow::anyhow!("wbi 密钥格式异常（img+sub 长度不足 64）"));
        }
        Ok(mk)
    }

    /// 获取（或刷新）缓存的 mixin_key
    ///
    /// ★ 持 tokio 锁跨越"查缓存 → 刷新 → 写回"全过程：
    /// 并发首调在此排队，第一个刷新完成后，其余直接命中新缓存——nav 只打一次。
    /// 不死锁的前提：fetch_mixin_key 只做网络+推导，绝不碰这把锁。
    async fn mixin_key(&self) -> anyhow::Result<String> {
        let mut guard = self.mixin_key.lock().await;
        if let Some((mk, at)) = guard.as_ref()
            && at.elapsed() < MIXIN_KEY_TTL
        {
            return Ok(mk.clone());
        }
        let mk = self.refresh_mixin_key().await?;
        *guard = Some((mk.clone(), Instant::now()));
        Ok(mk)
    }

    /// 强制刷新（重试路径用）。同样持锁，与 mixin_key 互斥。
    pub async fn refresh_mixin_key(&self) -> anyhow::Result<String> {
        let mut guard = self.mixin_key.lock().await;
        let mk = self.fetch_mixin_key().await?;
        *guard = Some((mk.clone(), Instant::now()));
        Ok(mk)
    }

    /// ★ 单次签名尝试 + 统一解释。
    /// ① 先查 HTTP 状态（412/403 风控页不再触发"解析失败→重试"）；
    /// ② v_voucher 改为字段级精确检测，且首次/重试规则天然一致。
    async fn signed_attempt<T: DeserializeOwned>(
        &self,
        path: &str,
        params: &[(String, String)],
    ) -> anyhow::Result<Attempt<T>> {
        let mk = self.mixin_key().await?;
        let (_, _, query) = wbi::sign(params, &mk, now_ts());
        // 签名 query 必须原样上线，绝不能再走 .query() 二次编码
        let resp = self
            .get_raw(&format!("{BILI_API}{path}?{query}"), &[], false)
            .await?;

        let status = resp.status();
        let body = resp.bytes().await?;
        if !status.is_success() {
            return Ok(Attempt::Risk(format!(
                "HTTP {status}: {}",
                String::from_utf8_lossy(&body)
            )));
        }

        // ★ Value 中间层：省掉 to_vec + from_utf8_lossy，直接从字节解析；
        // v_voucher 用 data.get() 精确判断，不再全文子串匹配。
        let parsed: ApiResp<Value> = match serde_json::from_slice(trim_json_prefix(&body)) {
            Ok(p) => p,
            Err(e) => return Ok(Attempt::Stale(format!("JSON 解析失败: {e}"))),
        };
        if parsed.code == 0 {
            if parsed
                .data
                .as_ref()
                .and_then(|d| d.get("v_voucher"))
                .is_some()
            {
                return Ok(Attempt::Stale("code=0 但携带 v_voucher".into()));
            }
            let data = parsed
                .data
                .ok_or_else(|| anyhow::anyhow!("接口返回空数据（{}）", parsed.message))?;
            // ★ 注意：外壳正常但 T 对不上 = 模型/接口变更，重试无意义，直接报错
            let typed: T = serde_json::from_value(data).context("data 反序列化到目标类型失败")?;
            return Ok(Attempt::Data(typed));
        }
        if matches!(parsed.code, -412 | -352) {
            return Ok(Attempt::Risk(api_error_message(
                parsed.code,
                &parsed.message,
            )));
        }
        Ok(Attempt::Stale(api_error_message(
            parsed.code,
            &parsed.message,
        )))
    }

    /// ★ 重试策略集中在这里，一眼可见"最多一次、风控绝不重试"。
    pub async fn get_signed_json<T: DeserializeOwned>(
        &self,
        path: &str,
        params: &[(String, String)],
    ) -> anyhow::Result<T> {
        match self.signed_attempt(path, params).await? {
            Attempt::Data(v) => Ok(v),
            Attempt::Risk(msg) => Err(anyhow::anyhow!(msg)),
            Attempt::Stale(reason) => {
                let _ = self.refresh_mixin_key().await; // 尽力刷新，失败由 mixin_key 兜底
                match self.signed_attempt(path, params).await? {
                    Attempt::Data(v) => Ok(v),
                    Attempt::Risk(msg) => Err(anyhow::anyhow!(msg)),
                    // ★ 修复：第二次仍失效 → 明确报错，不再放行"成功的空结果"
                    Attempt::Stale(r2) => Err(anyhow::anyhow!(
                        "WBI 签名重试后仍失效（首次: {reason}；重试: {r2}）"
                    )),
                }
            }
        }
    }

    /// https://api.bilibili.com/x/web-interface/nav
    /// 三态返回：Some(nav)=已登录；None=未登录；Err=其他异常（网络/风控）。
    pub async fn check_login(&self) -> anyhow::Result<Option<NavData>> {
        let parsed = self.nav().await?; // ★ 复用 nav()
        match parsed.code {
            // Option::filter 的妙用：data 存在但 is_login=false → 过滤成 None
            // 如果 is_login = true 时返回 Some（NavData）
            0 => Ok(parsed.data.filter(|d| d.is_login)),
            -101 => Ok(None),
            other => Err(anyhow::anyhow!(api_error_message(other, &parsed.message))),
        }
    }
    // 获取图片
    // pub async fn fetch_image(&self, url: &str) -> anyhow::Result<(ImageFormat, Vec<u8>)> {}
}

/// 从 wbi_img 的 URL 中提取文件名（去扩展名）
fn key_from_url(url: &str) -> String {
    url.rsplit('/')
        .next()
        .unwrap_or("")
        .split('.')
        .next()
        .unwrap_or("")
        .to_string()
}

/// 容错：跳过 UTF-8 BOM(EF BB BF) + 前导空白，返回子切片（零拷贝）。
/// 为什么需要：serde_json 严格遵循 JSON 规范，BOM 会报
/// "expected value at line 1 column 1"；部分代理/网关会在响应前注入 BOM。
/// pub(crate)：model/其他模块解析时也能复用。
pub(crate) fn trim_json_prefix(body: &[u8]) -> &[u8] {
    // start 记录真正有效内容的起始下标。
    // 这种用一个游标指针遍历，最后切片的做法，是 Rust 里处理字符串/字节流最高效的方式。
    let mut start = 0;

    // 1. 处理 UTF-8 BOM (Byte Order Mark)
    // BOM 是三个隐藏字节：EF BB BF（在文件头用来标识编码格式）。
    // 某些老旧服务器或者 Windows 环境拼接出的 JSON 会带这 3 个字节。
    // 如果直接交给 serde_json，会报 "expected value at line 1 column 1"。
    if body.starts_with(&[0xEF, 0xBB, 0xBF]) {
        start = 3;
    }

    // 2. 跳过前置空白字符
    // 循环条件1：start < body.len() 防止越界（处理全空白的情况）。
    // 循环条件2：matches! 宏，判断当前字节是否是 JSON 规范允许的空白字符。
    // 注意：JSON 标准（RFC 8259）规定，JSON 结构外部的空白只允许这四种：
    // 空格 (b' ' = 0x20)、水平制表符 (b'\t' = 0x09)、回车 (b'\r' = 0x0D)、换行 (b'\n' = 0x0A)。
    while start < body.len() && matches!(body[start], b' ' | b'\t' | b'\r' | b'\n') {
        start += 1;
    }

    // 3. 返回切掉前缀后的切片
    // 如果是 body = [EF BB BF, 0A, 7B, 7D] (BOM + 换行 + {})
    // start 最终会是 4，返回的就是 [7B, 7D] (即 {})
    // 底层是一个胖指针（指针+长度）的偏移，没有任何数据复制。
    &body[start..]
}

/// 常见 B 站错误码转可读信息
/// 错误码 → 人话。双层信息设计：hint 给用户看（能懂的原因），
/// 原始 code/message 给开发者看（可诊断），未知码保留原文不吞信息。
/// -101 未登录 / -111 CSRF（bili_jct 缺失或不匹配）/ -352 风控 / -400 参数错 /
/// -403 权限不足 / -404 不存在或无权 / -412 被拦截 / -10403 大会员专享
fn api_error_message(code: i64, message: &str) -> String {
    let hint = match code {
        -101 => "未登录或登录已过期",
        -111 => "CSRF 校验失败",
        -352 => "风控校验失败，请稍后再试",
        -400 => "请求错误",
        -403 => "访问权限不足",
        -404 => "资源不存在或无权访问",
        -412 => "请求被风控拦截，请稍后再试",
        -10403 => "大会员专享内容，当前账号无权限",
        _ => "",
    };
    if hint.is_empty() {
        format!("接口错误 {code}: {message}")
    } else {
        format!("{hint}（{code}: {message}）")
    }
}

/// 获取时间戳
/// WBI 的 wts 参数：Unix 秒级时间戳。
/// duration_since 返回 Result 是防系统时钟早于 1970（虚拟机/嵌入式偶见）；
/// 兜底 0 —— 签名会失败但进程不 panic。
fn now_ts() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}
// ---------- 指纹接口模型 ----------

/// /x/frontend/finger/spi 的 data 模型。
/// #[serde(default)]：字段缺失给空串而非报错——配合 ensure_buvid 的显式空值检查，
/// 把"接口返回异常"从晦涩的反序列化错误转成可读的业务错误（"buvid 接口返回为空"）。
#[derive(Debug, serde::Deserialize)]
struct FingerSpi {
    #[serde(default)]
    b_3: String,
    #[serde(default)]
    b_4: String,
}
#[cfg(test)]
mod test {
    use std::time::SystemTime;

    use super::*;
    // 复现：完整模拟登录后的 jar 状态（假值），对比 jar 注入 vs 手动拼接的 Cookie 头
    #[test]
    fn jar_injection_vs_manual_header() -> anyhow::Result<()> {
        let client = BiliClient::new()?;
        let home = reqwest::Url::parse(BILI_HOME)?;
        let api = reqwest::Url::parse(&format!("{BILI_API}/x/web-interface/nav"))?;
        let expires = httpdate::fmt_http_date(SystemTime::now() + MIXIN_KEY_TTL);
        // 1) poll 响应 Set-Cookie 自动存储（带 Domain/Secure/HttpOnly/SameSite/Expires）
        for sc in [
            format!(
                "SESSDATA=FAKE%2CVALUE%2CPART3%2A81; Path=/; Domain=bilibili.com; Expires={expires}; HttpOnly; Secure; SameSite=None"
            ),
            format!(
                "bili_jct=0c2eed7f13f0a4e00d02814095949a93; Path=/; Domain=bilibili.com; Expires={expires}; Secure; SameSite=None"
            ),
            format!(
                "DedeUserID=16889411; Path=/; Domain=bilibili.com; Expires={expires}; Secure; SameSite=None"
            ),
            format!(
                "sid=4q2hy7bf; Path=/; Domain=bilibili.com; Expires={expires}; Secure; SameSite=None"
            ),
        ] {
            client.jar.add_cookie_str(&sc, &home);
        }

        let first_header = client
            .jar
            .cookies(&api)
            .map(|h| h.to_str().unwrap_or("").to_string())
            .unwrap_or_default();
        eprintln!("first_header = {:?}", first_header);
        // 2) ensure_buvid 设置的 buvid3/buvid4
        client.jar.add_cookie_str(
            "buvid3=FAKE-BUVID3-1234-5678-9abc; Domain=.bilibili.com; Path=/",
            &home,
        );
        client.jar.add_cookie_str(
            "buvid4=FAKEBUVID4xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx; Domain=.bilibili.com; Path=/",
            &home,
        );
        // 3) 模拟 set_cookies 重写（无属性，Domain=.bilibili.com）
        for (k, v) in [
            ("SESSDATA", "FAKE%2CVALUE%2CPART3%2A81"),
            ("bili_jct", "0c2eed7f13f0a4e00d02814095949a93"),
            ("DedeUserID", "16889411"),
            ("sid", "4q2hy7bf"),
            ("buvid3", "FAKE-BUVID3-1234-5678-9abc"),
            ("buvid4", "FAKEBUVID4xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"),
        ] {
            client.set_cookies(&[(k.to_string(), v.to_string())]);
        }

        // 4) 对比：jar 注入 vs 手动拼接
        let jar_header = client
            .jar
            .cookies(&api)
            .map(|h| h.to_str().unwrap_or("").to_string())
            .unwrap_or_default();
        let session_cookies: Vec<(String, String)> = vec![
            ("buvid3".into(), "FAKE-BUVID3-1234-5678-9abc".into()),
            ("SESSDATA".into(), "FAKE%2CVALUE%2CPART3%2A81".into()),
            ("sid".into(), "4q2hy7bf".into()),
            ("bili_jct".into(), "0c2eed7f13f0a4e00d02814095949a93".into()),
            ("DedeUserID".into(), "16889411".into()),
            (
                "buvid4".into(),
                "FAKEBUVID4xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx".into(),
            ),
        ];
        let manual = session_cookies
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join("; ");
        eprintln!("[实验] jar 头: {jar_header}");
        eprintln!("[实验] 手动头: {manual}");
        assert!(
            jar_header.contains("SESSDATA=FAKE%2CVALUE%2CPART3%2A81"),
            "jar 注入缺 SESSDATA: {jar_header}"
        );
        assert!(
            jar_header.contains("bili_jct"),
            "jar 注入缺 bili_jct: {jar_header}"
        );
        assert!(
            jar_header.contains("DedeUserID"),
            "jar 注入缺 DedeUserID: {jar_header}"
        );
        Ok(())
    }

    /// 实验：完整复现登录流程的 jar 写入（Set-Cookie 自动存储 + set_cookies 重写），
    /// 然后检查 api.bilibili.com 的请求能否拿到 SESSDATA
    #[test]
    fn jar_serves_sessdata_after_login_flow() -> anyhow::Result<()> {
        let jar = Jar::default();
        let home = reqwest::Url::parse(BILI_HOME)?;
        let api = reqwest::Url::parse(&format!("{BILI_API}/x/web-interface/nav"))?;
        let expires = httpdate::fmt_http_date(SystemTime::now() + MIXIN_KEY_TTL);
        // 1) poll 响应的 Set-Cookie 被 reqwest 自动存储（带 Domain/Secure/HttpOnly/SameSite）
        jar.add_cookie_str(
            &format!("SESSDATA=ecb91214%2C1802185722%2C37644%2A81; Path=/; Domain=bilibili.com; Expires={expires}; HttpOnly; Secure; SameSite=None"),
            &home,
        );
        jar.add_cookie_str(
            &format!("bili_jct=0c2eed7f13f0a4e00d02814095949a93; Path=/; Domain=bilibili.com; Expires={expires}; Secure; SameSite=None"),
            &home,
        );

        // 2) 模拟 BiliClient::set_cookies（无属性重写）
        for (k, v) in [
            ("SESSDATA", "ecb91214%2C1802185722%2C37644%2A81"),
            ("bili_jct", "0c2eed7f13f0a4e00d02814095949a93"),
        ] {
            jar.add_cookie_str(&format!("{k}={v}; Domain=.bilibili.com; Path=/"), &home);
        }

        // 3) api 请求应能拿到 SESSDATA
        let got = jar.cookies(&api).expect("api 请求无任何 cookie");
        let s = got.to_str().unwrap().to_string();
        assert!(
            s.contains("SESSDATA"),
            "api 请求的 Cookie 头缺少 SESSDATA: {s}"
        );
        Ok(())
    }

    /// 实验：cookie jar 往返是否保持 SESSDATA 的 %2C 编码形态
    #[test]
    fn jar_roundtrip_keeps_encoding() -> anyhow::Result<()> {
        let jar = Jar::default();
        let url = reqwest::Url::parse(BILI_HOME)?;
        jar.add_cookie_str(
            "SESSDATA=3ab9b0f9%2C1234567890abcdef; Domain=.bilibili.com; Path=/",
            &url,
        );
        let got = jar.cookies(&url).expect("jar 无 cookie");
        let s = got.to_str().unwrap().to_string();
        assert!(
            s.contains("SESSDATA=3ab9b0f9%2C1234567890abcdef"),
            "SESSDATA 编码形态在 jar 往返中丢失: {s}"
        );
        Ok(())
    }
}
