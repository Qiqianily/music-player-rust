use std::time::Duration;

use futures::FutureExt;
use gpui_kit::AsyncApp;

/// 超时函数
/// None = 超时；超时的 future 会被 drop（即取消）
pub async fn with_timeout<F: Future>(cx: &AsyncApp, secs: u64, fut: F) -> Option<F::Output> {
    let timer = cx
        .background_executor()
        .timer(Duration::from_secs(secs))
        .fuse();
    let fut = fut.fuse();
    futures::pin_mut!(timer, fut);
    futures::select! {
        out = fut => Some(out),
            _ = timer => None,
    }
}
