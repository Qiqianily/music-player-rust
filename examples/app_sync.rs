use gpui::{AppContext, WindowBounds, WindowOptions, px, size};
use gpui_kit::assets::Assets;
use player::{app::MyApp, theme};

fn main() -> anyhow::Result<()> {
    // 1. 在 GPUI 启动前创建 Tokio 运行时，并持有它直到程序结束
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("Failed to build Tokio runtime");
    // 2. 进入 runtime 上下文，确保后续在 GPUI 闭包内直接调用 tokio::spawn 等 API 时不会 panic
    let _guard = runtime.enter();

    let app = gpui_kit::application().with_assets(Assets);
    app.run(move |cx| {
        gpui_kit::init(cx);
        theme::init_theme(cx);
        cx.activate(true);

        let window_options = WindowOptions {
            window_bounds: Some(WindowBounds::centered(None, size(px(1580.), px(960.)), cx)),
            ..Default::default()
        };

        gpui_kit::open_window(window_options, cx, |_, cx| {
            // 注意：这里的 cx 是 &mut App
            cx.new(|cx| {
                // 这里的 cx 是 &mut Context<'_, MyApp>，类型匹配！
                match MyApp::new(0, cx) {
                    Ok(app) => app,
                    Err(e) => {
                        // 在这里 panic 或做降级处理
                        panic!("Failed to initialize MyApp: {e:?}");
                    }
                }
                // 或者简写为：
                // MyApp::with(0, cx).expect("Failed to initialize MyApp")
            })
        })
        .expect("Failed to open window");
    });
    Ok(())
}
