use gpui_kit::Global;

/// tokio 运行时
pub struct TokioIo {
    _runtime: tokio::runtime::Runtime,
    pub handle: tokio::runtime::Handle,
}
impl Global for TokioIo {}

pub fn init_tokio(cx: &mut gpui_kit::App) {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .thread_name("my-bplayer-tokio")
        .enable_all()
        .build()
        .unwrap();
    let handle = runtime.handle().clone();
    cx.set_global(TokioIo {
        _runtime: runtime,
        handle,
    });
}
