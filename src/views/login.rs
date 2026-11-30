use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

use futures::{StreamExt, channel::mpsc};
use gpui::{
    Context, FontWeight, Image, InteractiveElement, IntoElement, ParentElement as _, Render,
    SharedString, StatefulInteractiveElement, Styled as _, Task, Window, div, img,
    linear_color_stop, linear_gradient, px, rgb, white,
};
use gpui_kit::{
    base::v_flex,
    component::{ActiveTheme, WindowExt, notification::NotificationType},
    prelude::FluentBuilder,
};

use crate::{
    bili::{auth, client::BiliClient, model::NavData},
    components::qrcode::{QrMatrix, QrView},
    tokioio::TokioIo,
    utils,
};

/// 二维码扫描状态
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum QrStatus {
    #[default]
    Idle, // 还没生成
    Loading, // 正在生成
    Waiting, // 等待扫码
    Scanned, // 已扫码，待手机确认
    Expired, // 已过期
    Success, // 登录成功，即将跳转
}

type LoginMsg = (u64, LoginEvent);

enum LoginEvent {
    /// 二维码生成成功：内容 url + key
    QrReady { url: String, key: String },
    /// 已扫码（待确认）
    Scanned,
    /// 过期
    Expired,
    /// ★ 登录成功，用户信息（NavData）通过 channel 从 tokio 线程送到 UI 线程
    LoggedIn(NavData),
    /// ★ 头像字节下载成功后，同样通过 channel 送回 UI 线程构造 Image
    ///   （传 Vec<u8> 而非 Image：Image 本身是 Send，但构造放在 UI 侧最省心，
    ///    也便于用 guess_image_format 容错；）
    Avatar { bytes: Vec<u8> },
    /// 失败
    Failed(String),
}
// ============================================================================
// 1. UI 状态 + 桥接核心
// ============================================================================
/// 登陆页的数据层
pub struct LoginView {
    generation: u64,                                          // 生成 id
    client: Arc<BiliClient>,                                  // B 站请求 client
    status: QrStatus,                                         // 二维码扫描状态
    qr_url: Option<SharedString>,                             // 二维码链接
    qr_key: Option<String>,                                   // 二维码轮循的 key
    matrix: Option<Arc<QrMatrix>>,                            // 二维码信息
    is_login: bool,                  // 是否已经登陆，如果已经登陆就不用扫码
    user_info: Option<NavData>,      // 用户相关信息
    error: Option<SharedString>,     // 错误信息
    cancel: Option<Arc<AtomicBool>>, // 是否取消
    refreshing: bool,                // 防止连点
    avatar: Option<Arc<Image>>,      // 用户头像
    pending_notice: Option<(NotificationType, SharedString)>, // 待展示的通知
    _task: Option<Task<()>>,         // 持有 UI 侧监听任务；drop 即取消
}
/// drop 后不再轮循
impl Drop for LoginView {
    fn drop(&mut self) {
        // view 销毁时通知后台轮询任务退出，避免它空转到 120s deadline
        if let Some(flag) = self.cancel.take() {
            flag.store(true, Ordering::Relaxed);
        }
    }
}
impl LoginView {
    pub fn new(client: Arc<BiliClient>, cx: &mut Context<Self>) -> Self {
        let mut this = Self {
            generation: 0,
            client,
            status: QrStatus::Idle,
            qr_url: None,
            qr_key: None,
            matrix: None,
            is_login: false,
            user_info: None,
            error: None,
            cancel: None,
            refreshing: false,
            avatar: None,
            pending_notice: None,
            _task: None,
        };
        this.auto_login(cx);
        this
    }

    fn reset(&mut self) {
        self.generation += 1; // 让旧请求的结果失效（版本号）
        // 如果cancel 的值 None 就返回 None 跳过赋值。
        if let Some(flag) = self.cancel.take() {
            flag.store(true, Ordering::Relaxed); // 通知旧的异步任务：取消！
        }
        self.qr_url = None;
        self.qr_key = None;
        self.matrix = None;
        self.is_login = false;
        self.user_info = None;
        self.error = None;
        self.refreshing = false;
        self.avatar = None;
        // self.pending_notice = None;
        self._task = None; // drop 旧的 UI 监听 task
    }
    /// 切换登陆状态
    pub fn toggle_is_login(&mut self) {
        self.is_login = !self.is_login;
    }
    pub fn logout(&mut self, cx: &mut Context<Self>) {
        // ① 清持久化会话；失败时弹提示，但不阻断退出
        match auth::clear_session_verbose() {
            Ok(errs) if !errs.is_empty() => {
                self.pending_notice = Some((
                    NotificationType::Warning,
                    SharedString::from(format!("清除登录信息不完整：{}", errs.join("; "))),
                ));
            }
            _ => {}
        }

        // ② 清 client 内存 cookies（保留 buvid）
        self.client.clear_login_cookies();

        // ③ 重置 UI
        self.reset();
        self.status = QrStatus::Idle;

        self.pending_notice = Some((NotificationType::Success, SharedString::from("已退出登录")));
        cx.notify();
    }
    /// 启动时用已保存的会话自动登录；没有会话则保持扫码界面。
    pub fn auto_login(&mut self, cx: &mut Context<Self>) {
        if self.is_login {
            return;
        }
        // 1. 读会话（keyring / 降级文件，取 saved_at 较新者）
        let (session, _storage) = match auth::load_session() {
            Ok(Some(v)) => v,
            Ok(None) => return, // 没有会话：正常，静默保持扫码
            Err(e) => {
                self.pending_notice = Some((
                    NotificationType::Warning,
                    SharedString::from(format!("读取本地登录状态失败，已切换到扫码登录：{e}")),
                ));
                return; // 静默降级到扫码界面，但用户能看到一条提示
            }
        };
        // 2. 让旧任务失效，建立新的 UI <- tokio 通道
        self.reset();
        self.status = QrStatus::Loading; // "正在恢复登录…"
        cx.notify();
        let request_id = self.generation;
        let cancel = Arc::new(AtomicBool::new(false));
        self.cancel = Some(cancel.clone());
        let handle = cx.global::<TokioIo>().handle.clone();
        let client = self.client.clone();
        let (tx, rx) = mpsc::unbounded::<LoginMsg>();
        handle.spawn(async move {
            if cancel.load(Ordering::Relaxed) {
                return;
            }
            // 3. 先请求服务器添加设备指纹（session 已在 UI 线程 load 好，move 进来）
            let _ = client.ensure_buvid().await; // 失败不致命，静默继续
            // 4. 把保存的 cookies 灌回 client
            client.set_cookies(&session.cookies);
            let nav = match client.check_login().await {
                Ok(Some(nav)) => nav,
                Ok(None) => {
                    let _ = tx.unbounded_send((
                        request_id,
                        LoginEvent::Failed("登录已过期，请重新扫码".into()),
                    ));
                    return;
                }
                Err(e) => {
                    let _ = tx.unbounded_send((
                        request_id,
                        LoginEvent::Failed(format!("恢复登录失败: {e}")),
                    ));
                    return;
                }
            };
            let face_url = nav.face.clone();
            let _ = tx.unbounded_send((request_id, LoginEvent::LoggedIn(nav)));
            if !face_url.is_empty() {
                let avatar_task = async {
                    let resp = client.get_raw(&face_url, &[], true).await.ok()?;
                    resp.bytes().await.ok()
                };
                if let Ok(Some(bytes)) =
                    tokio::time::timeout(Duration::from_secs(10), avatar_task).await
                {
                    let _ = tx.unbounded_send((
                        request_id,
                        LoginEvent::Avatar {
                            bytes: bytes.to_vec(),
                        },
                    ));
                }
            }
        });
        self.bind_login_channel(cx, rx);
    }
    /// UI 侧：接收 tokio 回传的登录消息（扫码登录 / 自动登录共用）
    fn bind_login_channel(
        &mut self,
        cx: &mut Context<Self>,
        mut rx: mpsc::UnboundedReceiver<LoginMsg>,
    ) {
        let task = cx.spawn(async move |this, cx| {
            // 如果从通道中接收到消息，就做对应的处理。
            while let Some((msg_id, event)) = rx.next().await {
                let _ = this.update(cx, |view, cx| {
                    // 过期消息（来自上一张二维码）直接丢弃
                    if msg_id != view.generation {
                        return;
                    }
                    match event {
                        // 二维码请求成功，绘制就绪
                        LoginEvent::QrReady { url, key } => {
                            // 生成二维码
                            let matrix = match QrMatrix::from_url(&url).map(Arc::new) {
                                Ok(m) => m,
                                // 如果绘制时出错
                                Err(e) => {
                                    view.refreshing = false; // 如果二维码生成失败，就变为 false
                                    view.status = QrStatus::Idle;
                                    view.error = Some(SharedString::from(format!("{e}")));
                                    cx.notify();
                                    return;
                                }
                            };
                            view.qr_url = Some(url.into());
                            view.qr_key = Some(key);
                            view.matrix = Some(matrix); // 绘制二维码
                            view.refreshing = false;
                            view.status = QrStatus::Waiting;
                        }
                        LoginEvent::Scanned => {
                            view.status = QrStatus::Scanned;
                        }
                        LoginEvent::Expired => {
                            view.status = QrStatus::Expired;
                            view.refreshing = false;
                        }
                        LoginEvent::LoggedIn(nav_data) => {
                            view.is_login = true;
                            view.user_info = Some(nav_data);
                            view.status = QrStatus::Success;
                            view.refreshing = false;
                        }
                        LoginEvent::Failed(e) => {
                            let msg: SharedString = e.into();
                            view.pending_notice = Some((NotificationType::Error, msg.clone()));
                            view.error = Some(msg);
                            view.status = QrStatus::Idle;
                            view.refreshing = false;
                        }
                        LoginEvent::Avatar { bytes } => {
                            // 匹配头像图片数据格式
                            if let Some(format_image) =
                                utils::image_ext::try_guess_image_format(&bytes)
                            {
                                let image =
                                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                                        Image::from_bytes(format_image, bytes.to_vec())
                                    }));
                                if let Ok(image) = image {
                                    view.avatar = Some(Arc::new(image));
                                }
                            }
                            // 识别失败 / 解码失败：保留首字母占位，静默降级
                        }
                    }
                    cx.notify();
                });
            }
        });
        self._task = Some(task);
    }
    /// ★ 桥接核心：生成二维码 + 轮询 + 登录，全部在 tokio 线程；结果回传 UI
    fn refresh_qrcode(&mut self, cx: &mut Context<Self>) {
        if self.refreshing {
            return;
        }
        self.reset(); // 重置相关数据
        self.refreshing = true; // 刷新状态为 true
        self.status = QrStatus::Loading; // 二维码状态为正在生成
        cx.notify(); // 通知前端更新页面
        let request_id = self.generation; // 拿到此次请求的版本
        // 设置取消状态为 false
        let cancel = Arc::new(AtomicBool::new(false));
        self.cancel = Some(cancel.clone());
        // tokio handle
        let handle = cx.global::<TokioIo>().handle.clone();
        let client = self.client.clone(); // Arc<BiliClient>，可跨线程
        // UI <- tokio 的通道
        let (tx, rx) = mpsc::unbounded::<LoginMsg>();
        // ---------- A. tokio 侧：所有 reqwest 请求 ----------
        handle.spawn(async move {
            // 阶段 1：生成二维码（超时用 tokio::time，不依赖 gpui 的 timer）
            let (url, key) =
                match tokio::time::timeout(Duration::from_secs(10), auth::qr_generate(&client))
                    .await
                {
                    Ok(Ok(v)) => v,
                    Ok(Err(e)) => {
                        let _ = tx.unbounded_send((
                            request_id,
                            LoginEvent::Failed(format!("生成二维码失败：{e}")),
                        ));
                        return;
                    }
                    Err(_) => {
                        let _ = tx.unbounded_send((
                            request_id,
                            LoginEvent::Failed("生成二维码超时！".into()),
                        ));
                        return;
                    }
                };
            // 如果二维码生成成功就返回 url 和 key
            let _ = tx.unbounded_send((
                request_id,
                LoginEvent::QrReady {
                    url: url.clone(),
                    key: key.clone(),
                },
            ));
            // 阶段 2：轮询
            let deadline = Instant::now() + Duration::from_secs(120);
            let mut net_err = 0u8; // 网络重试次数
            loop {
                // tokio 运行时休眠 2s
                tokio::time::sleep(Duration::from_secs(2)).await;
                // 如果通知取消
                if cancel.load(Ordering::Relaxed) {
                    return; // 用户刷新/退出，安静结束
                }
                // 如果二维码过期了，就发消息给 UI
                if Instant::now() >= deadline {
                    let _ = tx.unbounded_send((request_id, LoginEvent::Expired));
                    return;
                }
                // 开始轮循，请求服务器拿结果
                let polled =
                    tokio::time::timeout(Duration::from_secs(10), auth::qr_poll(&client, &key))
                        .await;
                // 匹配返回的结果
                let poll_result = match polled {
                    // 如果成功拿到结果就返回，并把网络请求次数值为 0
                    Ok(Ok(p)) => {
                        net_err = 0;
                        p
                    }
                    // 其他情况
                    other => {
                        net_err += 1;
                        if net_err >= 5 {
                            let msg = match other {
                                Ok(Err(e)) => e.to_string(),
                                _ => "请求超时".into(),
                            };
                            let _ = tx.unbounded_send((
                                request_id,
                                LoginEvent::Failed(format!("网络异常，请刷新重试: {msg}")),
                            ));
                            return;
                        }
                        continue;
                    }
                };
                // 匹配二维码扫描状态
                match poll_result {
                    auth::QrPoll::Scanned => {
                        // 通知开始扫描了
                        let _ = tx.unbounded_send((request_id, LoginEvent::Scanned));
                    }
                    auth::QrPoll::Expired => {
                        // 过期了
                        let _ = tx.unbounded_send((request_id, LoginEvent::Expired));
                        return;
                    }
                    auth::QrPoll::NotScanned => {}
                    auth::QrPoll::Success(login_url) => {
                        match auth::finish_login(&client, &login_url).await {
                            Ok((_session, _storage)) => match client.check_login().await {
                                Ok(Some(nav_data)) => {
                                    let face_url = nav_data.face.clone();
                                    // ① 无条件落地登录态，绝不让头像拖累，发送用户信息数据
                                    let _ = tx.unbounded_send((
                                        request_id,
                                        LoginEvent::LoggedIn(nav_data),
                                    ));
                                    // 如果头像的 url 不为空时
                                    // ② 头像"尽力而为"：空 URL / 下载失败都静默降级，不发 Failed
                                    if !face_url.is_empty() {
                                        let avatar_task = async {
                                            let resp =
                                                client.get_raw(&face_url, &[], true).await.ok()?;
                                            resp.bytes().await.ok()
                                        };
                                        if let Ok(Some(bytes)) = tokio::time::timeout(
                                            Duration::from_secs(10),
                                            avatar_task,
                                        )
                                        .await
                                        {
                                            let _ = tx.unbounded_send((
                                                request_id,
                                                LoginEvent::Avatar {
                                                    bytes: bytes.to_vec(),
                                                },
                                            ));
                                        }
                                    }
                                    // ③ 头像没拿到时 UI 保留首字母占位，无需额外消息
                                }
                                Ok(None) => {
                                    let _ = tx.unbounded_send((
                                        request_id,
                                        LoginEvent::Failed("登录成功但获取用户信息失败".into()),
                                    ));
                                }
                                Err(e) => {
                                    let _ = tx.unbounded_send((
                                        request_id,
                                        LoginEvent::Failed(format!("获取用户信息失败: {e}")),
                                    ));
                                }
                            },
                            Err(e) => {
                                let _ = tx.unbounded_send((
                                    request_id,
                                    LoginEvent::Failed(e.to_string()),
                                ));
                            }
                        };
                        return;
                    }
                }
            }
        });
        // ---------- B. UI 侧：cx.spawn 的 local future 接收 channel ----------
        self.bind_login_channel(cx, rx);
    }
}

impl Render for LoginView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // 一次性取出，避免每帧重复弹出
        if let Some((kind, msg)) = self.pending_notice.take() {
            window.push_notification((kind, msg), cx);
        }
        let theme = cx.theme();
        let radius_lg = theme.radius_lg;
        let refreshing = self.refreshing;
        let has_matrix = self.matrix.is_some();
        let is_login = self.is_login;

        // 如果已经登陆了就显示已经登陆
        if is_login {
            if let Some(user_info) = &self.user_info {
                div()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        v_flex()
                            .w(px(420.))
                            .gap_6()
                            .items_center()
                            .px_8()
                            .py_8()
                            .rounded(px(16.))
                            .bg(theme.secondary)
                            .border_1()
                            .border_color(theme.border)
                            .shadow_lg()
                            .child(match &self.avatar {
                                Some(arc) => img(arc.clone())
                                    .id("avatar")
                                    .size(px(96.))
                                    .rounded_full() // 圆形头像,
                                    .border_2()
                                    .border_color(theme.border)
                                    .shadow_md()
                                    .into_any_element(),
                                None => div()
                                    .id("avatar")
                                    .size(px(96.))
                                    .rounded_full()
                                    .bg(theme.muted)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_2xl()
                                    .text_color(theme.muted_foreground)
                                    .child(
                                        self.user_info
                                            .as_ref()
                                            .and_then(|u| u.uname.chars().next())
                                            .map(|c| c.to_string())
                                            .unwrap_or_else(|| "?".into()),
                                    )
                                    .into_any_element(),
                            })
                            .child(
                                // 2. 用户名 (uname 字段) 和 UID (mid 字段)
                                v_flex()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .text_xl()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(theme.foreground)
                                            .child(user_info.uname.clone()),
                                    )
                                    .child(
                                        div()
                                            .text_sm()
                                            .text_color(theme.muted_foreground)
                                            .child(format!("UID: {}", user_info.mid)),
                                    ),
                            )
                            .child(
                                // 3. 退出登录按钮 (可选，用于清除状态)
                                div()
                                    .id("logout-btn")
                                    .px_6()
                                    .py_2()
                                    .rounded(px(10.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_sm()
                                    .border_1()
                                    .border_color(theme.border)
                                    .text_color(theme.muted_foreground)
                                    .cursor_pointer()
                                    .hover(|s| s.bg(theme.muted).text_color(theme.foreground))
                                    .active(|s| s.bg(theme.secondary).text_color(theme.foreground))
                                    .child("退出登录") // 如果有退出登录逻辑，可以解注释下面这行
                                    .on_click(
                                        cx.listener(|this, _event, _window, cx| this.logout(cx)),
                                    ),
                            ),
                    )
            } else {
                // 登录成功但 NavData 还没拉取到时的过渡占位
                div()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(theme.muted_foreground)
                    .child("正在获取用户信息…")
            }
        } else {
            div()
                .size_full()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .child(
                    v_flex()
                        .w(px(420.))
                        .gap_6()
                        .items_center()
                        .px_8()
                        .py_6()
                        .rounded(px(16.))
                        .bg(theme.secondary)
                        .border_1()
                        .border_color(theme.border)
                        .shadow_lg()
                        .child(
                            div()
                                .text_xl()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme.foreground)
                                .child("哔哩哔哩扫码登录"),
                        )
                        .child(match &self.matrix {
                            Some(m) => div()
                                .p_3()
                                .bg(white()) // 码面固定白底，不参与主题
                                .rounded(radius_lg)
                                .child(QrView::new(m.clone(), px(220.)))
                                .into_any_element(),
                            None => div()
                                .size(px(244.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_sm()
                                .text_color(theme.muted_foreground)
                                .child("点击按钮生成二维码…")
                                .into_any_element(),
                        })
                        .child(
                            div()
                                .text_sm()
                                .text_color(cx.theme().muted_foreground)
                                .child(match self.status {
                                    QrStatus::Idle => "点击按钮生成二维码",
                                    QrStatus::Loading => "正在生成二维码…",
                                    QrStatus::Waiting => {
                                        "请用哔哩哔哩 App 扫一扫登录（2 分钟内有效）"
                                    }
                                    QrStatus::Scanned => "已扫码，请在手机上确认…",
                                    QrStatus::Expired => "二维码已过期，请点击下方按钮重新生成",
                                    QrStatus::Success => "登录成功!",
                                }),
                        )
                        .child(
                            div()
                                .id("refresh-qr")
                                .px_5()
                                .py_2()
                                .rounded(px(10.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(white())
                                .when(refreshing, |b| {
                                    b.bg(theme.muted)
                                        .text_color(theme.muted_foreground)
                                        .cursor_not_allowed()
                                })
                                .when(!refreshing, |b| {
                                    b.bg(linear_gradient(
                                        120.,
                                        linear_color_stop(rgb(0xFB7299), 0.),
                                        linear_color_stop(rgb(0xE93CAC), 1.),
                                    ))
                                    .cursor_pointer()
                                    .hover(|s| s.bg(rgb(0xFF85A8))) // 悬停提亮
                                    .active(|s| s.bg(rgb(0xD95C82))) // 按下变深
                                })
                                .child(if refreshing {
                                    "刷新中…"
                                } else if has_matrix {
                                    "刷新二维码"
                                } else {
                                    "生成二维码"
                                })
                                .on_click(
                                    cx.listener(|this, _event, _window, cx| {
                                        this.refresh_qrcode(cx)
                                    }),
                                ),
                        )
                        .when_some(self.error.clone(), |el, err| {
                            el.child(div().text_sm().text_color(theme.danger).child(err))
                        }),
                )
        }
    }
}
