use gpui::{AppContext, WindowBounds, WindowOptions, px, size};
use gpui_kit::assets::Assets;
use player::{app::MyApp, theme};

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

        gpui_kit::open_window(window_options, cx, |_, cx| cx.new(|cx| MyApp::with(0, cx)))
            .expect("Failed to open window");
    });
}
