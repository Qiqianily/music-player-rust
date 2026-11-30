// pub fn new() -> anyhow::Result<Self> {
//     let jar = Arc::new(Jar::default());
//     let http = reqwest::Client::builder()
//         .connect_timeout(Duration::from_secs(5)) // 连接超时为 5s
//         .timeout(Duration::from_secs(10)) // 超时为 10s
//         .http1_only() // ← 实验性修复：排除 h2 死连接复用
//         .cookie_provider(jar.clone())
//         .user_agent(UA)
//         .default_headers(
//             [(REFERER, HeaderValue::from_static(BILI_REFERER))] // ★ 带尾斜杠
//                 .into_iter()
//                 .collect(),
//         )
//         .build()
//         .with_context(|| format!("构建 HTTP 客户端失败！（UA={UA}）"))?;
//     Ok(Self {
//         http,
//         jar,
//         mixin_key: Arc::new(tokio::sync::Mutex::new(None)),
//         last_req: Arc::new(tokio::sync::Mutex::new(None)),
//     })
// }
// /// 生成二维码：返回 (二维码内容 url, qrcode_key)
// pub async fn qr_generate(client: &BiliClient) -> anyhow::Result<(String, String)> {
//     let data: QrGenerateData = client
//         .get_json_at(PASSPORT_HOST, "/x/passport-login/web/qrcode/generate", &[])
//         .await
//         .with_context(|| "生成登录二维码失败")?;
//     if data.url.is_empty() || data.qrcode_key.is_empty() {
//         return Err(anyhow::anyhow!("二维码接口返回为空"));
//     }
//     Ok((data.url, data.qrcode_key))
// }
// pub async fn get_json_at<T: DeserializeOwned>(
//     &self,
//     host: &str,
//     path: &str,
//     params: &[(&str, String)],
// ) -> anyhow::Result<T> {
//     let resp = self.get_raw(&format!("{host}{path}"), params).await?;
//     self.parse_envelope(resp).await
// }
// pub(crate) async fn get_raw(
//     &self,
//     url: &str,
//     params: &[(&str, String)],
// ) -> anyhow::Result<reqwest::Response> {
//     // 1. 限速拦截（防封号核心）
//     self.throttle().await; // ① 全局串行限速
//     // 2. 初始化 GET 请求
//     let mut req = self.http.get(url); // ② UA/Referer/Cookie 由 Client 自动附加
//     if !params.is_empty() {
//         req = req.query(params); // ③ 非签名参数交给 reqwest 做百分号编码
//     }
//     req.send().await.context("网络请求失败")
// }
//
// async fn parse_envelope<T: DeserializeOwned>(&self, resp: reqwest::Response) -> anyhow::Result<T> {
//     // 查看状态码
//     let status = resp.status();
//     let body = resp.bytes().await?; // 先收全量字节：即使 HTTP 失败也能展示 body
//     if !status.is_success() {
//         return Err(anyhow::anyhow!(
//             "HTTP {status}: {}",
//             String::from_utf8_lossy(&body)
//         ));
//     }
//     let parsed: ApiResp<T> =
//         serde_json::from_slice(trim_json_prefix(&body)).context("响应 JSON 解析失败")?;
//     if parsed.code != 0 {
//         return Err(anyhow::anyhow!(api_error_message(
//             parsed.code,
//             &parsed.message
//         )));
//     }
//     parsed.data.ok_or_else(|| anyhow::anyhow!("接口返回空数据"))
// }
// pub async fn get_json<T: DeserializeOwned>(
//     &self,
//     path: &str,
//     params: &[(&str, String)],
// ) -> anyhow::Result<T> {
//     self.get_json_at(BILI_API, path, params).await
// }
//
// pub async fn qr_poll(client: &BiliClient, qrcode_key: &str) -> anyhow::Result<QrPoll> {
//     let resp = client
//         .get_raw(
//             &format!("{PASSPORT_HOST}/x/passport-login/web/qrcode/poll"),
//             &[("qrcode_key", qrcode_key.to_string())],
//         )
//         .await
//         .with_context(|| "轮询扫码状态失败")?;
//     let status = resp.status();
//     let body = resp.bytes().await?;
//     if !status.is_success() {
//         return Err(anyhow::anyhow!(
//             "HTTP {status}: {}",
//             String::from_utf8_lossy(&body)
//         ));
//     }
//     let parsed: QrPollResp = serde_json::from_slice(crate::bili::client::trim_json_prefix(&body))
//         .with_context(|| "解析轮询响应失败")?;
//     // data 缺失（风控 -412 等顶层错误、或响应结构异常）时绝不能默认成"成功"——
//     // 否则会把未扫码误判为 Success("")，错误被吞。明确报错，让用户重试。
//     let Some(data) = parsed.data else {
//         return Err(anyhow::anyhow!(
//             "轮询响应缺少 data（可能被风控拦截）：{}",
//             parsed.message
//         ));
//     };
//     match data.code {
//         0 => Ok(QrPoll::Success(data.url)),
//         86038 => Ok(QrPoll::Expired),
//         86090 => Ok(QrPoll::Scanned),
//         86101 => Ok(QrPoll::NotScanned),
//         other => Err(anyhow::anyhow!(
//             "轮询异常（code={other}）：{}",
//             parsed.message
//         )),
//     }
// }
// /// 超时函数
// /// None = 超时；超时的 future 会被 drop（即取消）
// pub async fn with_timeout<F: Future>(cx: &AsyncApp, secs: u64, fut: F) -> Option<F::Output> {
//     let timer = cx
//         .background_executor()
//         .timer(Duration::from_secs(secs))
//         .fuse();
//     let fut = fut.fuse();
//     futures::pin_mut!(timer, fut);
//     futures::select! {
//         out = fut => Some(out),
//             _ = timer => None,
//     }
// }
// /// 刷新二维码
// pub fn refresh_qrcode(&mut self, cx: &mut Context<Self>) {
//     if self.login.qr_refreshing {
//         return;
//     }
//     // ① 作废上一张码：drop 旧任务 = 取消旧轮询
//     self.login.reset_for_refresh();
//     cx.notify();
//     // let client = self.client.clone();
//     let fresh = BiliClient::new().expect("msg");
//     // ② 生成 + 轮询在同一个任务里，句柄存回 state
//     self.login.qr_task = Some(cx.spawn(async move |this, cx| {
//         eprintln!("[qr] 新任务启动");
//         let generate = utils::timeout::with_timeout(cx, 15, auth::qr_generate(&fresh)).await;
//
//         eprintln!(
//             "[qr] generate 返回: {}",
//             match &generate {
//                 Some(Ok(_)) => "ok",
//                 Some(Err(_)) => "err",
//                 None => "超时",
//             }
//         );
//         let (url, key) = match &generate {
//             Some(Ok(v)) => v,
//             Some(Err(e)) => {
//                 let _ = this.update(cx, |app, cx| {
//                     app.login.qr_refreshing = false;
//                     app.login.qr_status = QrStatus::Idle;
//                     app.login.qr_error = Some(format!("生成二维码失败: {e}"));
//                     cx.notify();
//                 });
//                 return;
//             }
//             None => {
//                 let _ = this.update(cx, |app, cx| {
//                     app.login.qr_refreshing = false;
//                     app.login.qr_status = QrStatus::Idle;
//                     app.login.qr_error = Some(format!("生成二维码连接超时"));
//                     cx.notify();
//                 });
//                 return;
//             }
//         };
//
//         let matrix = match QrMatrix::from_url(url).map(Arc::new) {
//             Ok(m) => m,
//             Err(e) => {
//                 let _ = this.update(cx, |app, cx| {
//                     app.login.qr_refreshing = false;
//                     app.login.qr_status = QrStatus::Idle;
//                     app.login.qr_error = Some(e.to_string());
//                     cx.notify();
//                 });
//                 return;
//             }
//         };
//         if this
//             .update(cx, |app, cx| {
//                 app.login.matrix = Some(matrix);
//                 app.login.qr_key = Some(key.to_string()); // key 上 state，供守卫比对
//                 app.login.qr_refreshing = false;
//                 app.login.qr_status = QrStatus::Waiting;
//                 cx.notify();
//             })
//             .is_err()
//         {
//             return; // update 返回 Err = 实体已销毁（关窗/切页），退出
//         }
//         // ---- 阶段二：轮询 ----
//         let start = Instant::now();
//         let deadline = start + Duration::from_secs(120); // 客户端兜底
//         let mut net_err = 0u8;
//         loop {
//             // 用 gpui 自己的 timer，不依赖 tokio reactor
//             cx.background_executor().timer(Duration::from_secs(2)).await;
//
//             // 守卫：key 已被换掉/清掉（刷新、退出登录页）就安静退出
//             let active = this.update(cx, |app, _| {
//                 // 如果 key 不一致，或没有就返回 false
//                 app.login.qr_key.as_deref() == Some(key)
//             });
//             if !matches!(active, Ok(true)) {
//                 eprintln!("[qr] 守卫退出: {active:?}"); // ← 不再静默
//                 return;
//             }
//             // 如果二维码过期了就提示刷新
//             if Instant::now() >= deadline {
//                 eprintln!("[qr] 客户端兜底到期");
//                 let _ = this.update(cx, |app, cx| {
//                     app.login.qr_status = QrStatus::Expired;
//                     cx.notify();
//                 });
//                 return;
//             }
//             eprintln!("[qr] poll 开始 {}s", start.elapsed().as_secs());
//             let polled = utils::timeout::with_timeout(cx, 15, auth::qr_poll(&fresh, &key)).await;
//             eprintln!("[qr] 本次 poll 结束");
//             let poll_result = match polled {
//                 Some(Ok(p)) => {
//                     net_err = 0;
//                     p
//                 }
//                 other => {
//                     net_err += 1;
//                     let msg = match other {
//                         Some(Err(e)) => {
//                             eprintln!("[qr] 网络失败 {net_err}/5 e: {e:#}"); // ← {:#} 不是 {}
//                             e.to_string()
//                         }
//                         _ => format!("请求超时"),
//                     };
//                     eprintln!("[qr] 网络失败 {net_err}/5: {msg}");
//                     if net_err >= 5 {
//                         let _ = this.update(cx, |app, cx| {
//                             app.login.qr_status = QrStatus::Expired;
//                             app.login.qr_error = Some(format!("网络异常，请刷新重试: {msg}"));
//                             cx.notify();
//                         });
//                         return;
//                     }
//                     continue;
//                 }
//             };
//
//             match poll_result {
//                 auth::QrPoll::Scanned => {
//                     let _ = this.update(cx, |app, cx| {
//                         app.login.qr_status = QrStatus::Scanned;
//                         cx.notify();
//                     });
//                 }
//                 auth::QrPoll::Expired => {
//                     let _ = this.update(cx, |app, cx| {
//                         app.login.qr_status = QrStatus::Expired;
//                         cx.notify();
//                     });
//                     return;
//                 }
//                 auth::QrPoll::NotScanned => {}
//                 auth::QrPoll::Success(login_url) => {
//                     match auth::finish_login(&fresh, &login_url).await {
//                         Ok((_session, _storage)) => {
//                             let _ = this.update(cx, |app, cx| {
//                                 app.login.qr_status = QrStatus::Success;
//                                 cx.notify();
//                             });
//                         }
//                         Err(e) => {
//                             let _ = this.update(cx, |app, cx| {
//                                 app.login.qr_error = Some(e.to_string());
//                                 cx.notify();
//                             });
//                         }
//                     }
//                     return; // 无论成败，本轮任务结束
//                 }
//             }
//         }
//     }))
// }
//
// #[tokio::main]
// async fn main() -> anyhow::Result<()> {
//     let app = gpui_kit::application().with_assets(Assets);
//
//     app.run(move |cx| {
//         gpui_kit::init(cx);
//         theme::init_theme(cx);
//         cx.activate(true);
//
//         // ★ 心跳实验：临时加在这里，定位完删掉
//         cx.spawn(async move |cx| {
//             let start = Instant::now();
//             loop {
//                 cx.background_executor().timer(Duration::from_secs(1)).await;
//                 eprintln!("[hb] gpui  {:>6.1}s", start.elapsed().as_secs_f32());
//                 tokio::time::sleep(Duration::from_secs(1)).await;
//                 eprintln!("[hb] tokio {:>6.1}s", start.elapsed().as_secs_f32());
//             }
//         })
//         .detach(); // ★ 关键：不 detach，Task 被 drop 会立刻取消，心跳根本不会跑
//
//         let window_options = WindowOptions {
//             window_bounds: Some(WindowBounds::centered(None, size(px(1580.), px(960.)), cx)),
//             ..Default::default()
//         };
//         gpui_kit::open_window(window_options, cx, |_, cx| {
//             cx.new(|cx| MyApp::with(0, cx).expect("MyApp initialization failed"))
//         })
//         .expect("Failed to open window");
//     });
//     Ok(())
// }

// // 这次加了 .http1_only() // ← 实验性修复：排除 h2 死连接复用 还是出现了生成二维码超时的问题，以上的源码都贴出来了，现在要怎么解决这个问题，
// // .pool_idle_timeout(Duration::from_secs(15))
// // .tcp_keepalive(Duration::from_secs(30)) 这两个我没有加，这两是干什么用的
