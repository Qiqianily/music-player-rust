use gpui_kit::{
    AppContext, Context, IntoElement, ParentElement as _, Render, Styled as _, Window,
    WindowBounds, WindowOptions,
    assets::Assets,
    component::{
        WindowExt,
        button::Button,
        notification::{Notification, NotificationType},
    },
    div, px, size,
};
use player::theme;

struct NotificationDemo;

impl Render for NotificationDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_4()
            .p_4()
            .child(
                div()
                    .text_xl()
                    .child("Bilibili Music Client - Notification Demo"),
            )
            .child(
                div()
                    .flex()
                    .gap_2()
                    // Info 通知
                    .child(Button::new("btn-info").label("Info").on_click(cx.listener(
                        |_, _, window, cx| {
                            window.push_notification(
                                Notification::new()
                                    .with_type(NotificationType::Info)
                                    .title("提示")
                                    .message("开始获取播放列表..."),
                                cx,
                            );
                        },
                    )))
                    // Success 通知
                    .child(
                        Button::new("btn-success")
                            .label("Success")
                            .on_click(cx.listener(|_, _, window, cx| {
                                window.push_notification(
                                    Notification::new()
                                        .with_type(NotificationType::Success)
                                        .title("登录成功")
                                        .message("二维码扫码完成，已获取会话信息。"),
                                    cx,
                                );
                            })),
                    )
                    // Warning 通知
                    .child(
                        Button::new("btn-warning")
                            .label("Warning")
                            .on_click(cx.listener(|_, _, window, cx| {
                                window.push_notification(
                                    Notification::new()
                                        .with_type(NotificationType::Warning)
                                        .title("警告")
                                        .message("当前网络不稳定，音频码率可能受限。"),
                                    cx,
                                );
                            })),
                    )
                    // Error 通知
                    .child(
                        Button::new("btn-error")
                            .label("Error")
                            .on_click(cx.listener(|_, _, window, cx| {
                                window.push_notification(
                                    Notification::new()
                                        .with_type(NotificationType::Error)
                                        .title("错误")
                                        .message("请求播放列表失败，请检查网络后重试。"),
                                    cx,
                                );
                            })),
                    ),
            )
    }
}

fn main() {
    let app = gpui_kit::application().with_assets(Assets);
    app.run(move |cx| {
        gpui_kit::init(cx);
        theme::init_theme(cx);
        cx.activate(true);

        let window_options = WindowOptions {
            window_bounds: Some(WindowBounds::centered(None, size(px(1580.), px(960.)), cx)),
            ..Default::default()
        };
        cx.spawn(async move |cx| {
            let window_handle = cx
                .open_window(window_options, |_, cx| cx.new(|_cx| NotificationDemo))
                .await
                .expect("Failed to open window");
            window_handle
                .update(cx, |_, window, _| window.activate_window())
                .expect("Failed to active window");
        })
        .detach();
    });
}
