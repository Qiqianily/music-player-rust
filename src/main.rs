use std::borrow::Cow;

use gpui_kit::{
    AppContext, AssetSource, SharedString, WindowBounds, WindowOptions,
    assets::{Assets as ComponentAssets, icon_assets},
    px, size,
};
use player::{app::MyApp, theme, tokioio};

// 播放条用到的图标不在组件默认 bundle 中，需在此一并注册；
// AppAssets::load 会先查 ExtraIcons，再回退到 ComponentAssets。
icon_assets!(
    ExtraIcons,
    [
        Library,
        House,
        HardDrive,
        Disc3,
        UserRound,
        Music2,
        Shuffle,
        SkipBack,
        SkipForward,
        Repeat,
        Volume2,
        VolumeX,
        ListMusic,
        Maximize2,
    ]
);

struct AppAssets;
impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        if let Some(bytes) = ExtraIcons.load(path)? {
            return Ok(Some(bytes));
        }
        ComponentAssets.load(path) // 必须先查 ExtraIcons，再回退
    }
    fn list(&self, path: &str) -> anyhow::Result<Vec<SharedString>> {
        let mut p = ComponentAssets.list(path)?;
        p.extend(ExtraIcons.list(path)?);
        p.sort();
        p.dedup();
        Ok(p)
    }
}
// fn main() -> anyhow::Result<()> {
//     let app = gpui_kit::application().with_assets(AppAssets);
//     app.run(move |cx| {
//         gpui_kit::init(cx);
//         theme::init_theme(cx);
//         tokioio::init_tokio(cx); // 初始化 tokio
//         let window_options = WindowOptions {
//             window_bounds: Some(WindowBounds::centered(None, size(px(1580.), px(960.)), cx)),
//             ..Default::default()
//         };
//         // 关键修改：用 spawn 来异步等待 open_window 的 Task
//         cx.spawn(async move |cx| {
//             // 这里 await Task，得到 Result<(AnyWindowHandle, Entity<MyApp>)>
//             let window_handle = cx
//                 .open_window(window_options, |_, cx| {
//                     let view = cx.new(|cx| MyApp::new(5, cx).expect("MyApp initialization failed"));
//                     view
//                 })
//                 .await
//                 .expect("Failed to open window");
//
//             // 激活窗口: 通过返回的 window_handle 来操作
//             window_handle
//                 .update(cx, |_, window, _| window.activate_window())
//                 .expect("Failed to activate window");
//         })
//         .detach(); // 不要等待这个异步任务阻塞主线程
//
//         // cx.activate(true) 是应用级激活，通常在此时可能无效或并非必需
//         // cx.activate(true);
//     });
//
//     Ok(())
// }
fn main() -> anyhow::Result<()> {
    let app = gpui_kit::application().with_assets(AppAssets);
    app.run(move |cx| {
        gpui_kit::init(cx);
        theme::init_theme(cx);
        tokioio::init_tokio(cx); // 初始化 tokio
        let window_options = WindowOptions {
            window_bounds: Some(WindowBounds::centered(None, size(px(1580.), px(960.)), cx)),
            ..Default::default()
        };
        let opening = gpui_kit::open_window(window_options, cx, |_, cx| {
            cx.new(|cx| MyApp::new(5, cx).expect("MyApp initialization failed"))
        });
        // 关键修改：用 spawn 来异步等待 open_window 的 Task
        cx.spawn(async move |cx| {
            // 这里 await Task，得到 Result<(AnyWindowHandle, Entity<MyApp>)>
            let (window_handle, _app_entity) = opening.await.expect("Failed to open window");

            // 激活窗口: 通过返回的 window_handle 来操作
            window_handle
                .update(cx, |_, window, _| window.activate_window())
                .expect("Failed to activate window");
        })
        .detach(); // 不要等待这个异步任务阻塞主线程

        // cx.activate(true) 是应用级激活，通常在此时可能无效或并非必需
        // cx.activate(true);
    });

    Ok(())
}
