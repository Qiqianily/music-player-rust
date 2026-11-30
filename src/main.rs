use gpui::{AppContext, WindowBounds, WindowOptions, px, size};
use gpui_kit::assets::Assets;
use player::{app::MyApp, theme, tokioio};

fn main() -> anyhow::Result<()> {
    // let rt = Arc::new(
    //     tokio::runtime::Builder::new_multi_thread()
    //         .enable_all()
    //         .build()?,
    // );
    // // 主线程（GPUI 前台任务）获得 tokio 上下文
    // let _guard = rt.enter();
    // // GPUI 独占主线程且不会让出，所以 tokio 必须有自己的、持续在转的驱动线程。
    // // ★ 专职驱动线程：block_on 一个永不结束的 future，持续驱动驱动器
    // let driver_rt = rt.clone();
    // std::thread::Builder::new()
    //     .name("tokio-driver".into())
    //     .spawn(move || {
    //         driver_rt.block_on(std::future::pending::<()>());
    //     })?;

    let app = gpui_kit::application().with_assets(Assets);
    app.run(move |cx| {
        gpui_kit::init(cx);
        theme::init_theme(cx);
        tokioio::init_tokio(cx); // 初始化 tokio
        let window_options = WindowOptions {
            window_bounds: Some(WindowBounds::centered(None, size(px(1580.), px(960.)), cx)),
            ..Default::default()
        };
        gpui_kit::open_window(window_options, cx, |_, cx| {
            cx.new(|cx| MyApp::new(5, cx).expect("MyApp initialization failed"))
        })
        .expect("Failed to open window");
        // 激活窗口
        cx.activate(true);
    });
    Ok(())
}
