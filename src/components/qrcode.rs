use std::sync::Arc;

use gpui_kit::{
    Bounds, IntoElement, ParentElement as _, Pixels, RenderOnce, Styled as _, Window, black,
    canvas, div, fill, point, px, size, white,
};
use qrcode::QrCode;

// 二维码矩阵
#[derive(Clone)]
pub struct QrMatrix {
    pub width: usize,
    pub dark: Vec<bool>, // 行优先：dark[y * width + x]
}
impl QrMatrix {
    pub fn from_url(url: &str) -> anyhow::Result<Self> {
        let code = QrCode::new(url.as_bytes())?;
        Ok(Self {
            width: code.width(),
            dark: code
                .to_colors()
                .iter()
                .map(|c| *c == qrcode::Color::Dark)
                .collect(),
        })
    }
}
// ---------- 绘制组件 ----------
#[derive(IntoElement)]
pub struct QrView {
    matrix: Arc<QrMatrix>,
    side: Pixels,
}
impl QrView {
    pub fn new(matrix: Arc<QrMatrix>, side: impl Into<Pixels>) -> Self {
        Self {
            matrix,
            side: side.into(),
        }
    }
}

impl RenderOnce for QrView {
    fn render(self, _window: &mut Window, _cx: &mut gpui_kit::App) -> impl IntoElement {
        const QUIET: usize = 4; // 规范：静区 ≥ 4 模块
        div().size(self.side).bg(white()).child(
            canvas(
                |_, _, _| (), // prepaint：不需要准备数据
                move |bounds, (), window, _cx| {
                    let w = self.matrix.width;
                    let n = w + QUIET * 2;
                    let cell = bounds.size.width / n as f32;
                    let (ox, oy) = (bounds.origin.x.as_f32(), bounds.origin.y.as_f32());

                    // 把每条边对齐到物理像素：cell 可以是小数，
                    // 但相邻模块共享同一条 snap 后的边 → 无缝、不糊
                    let scale = window.scale_factor();
                    let snap = |v: f32| (v * scale).round() / scale;

                    for y in 0..w {
                        let row = &self.matrix.dark[y * w..(y + 1) * w];
                        let mut x = 0;
                        while x < w {
                            if !row[x] {
                                x += 1;
                                continue;
                            }
                            // 行内连续深色模块合并成一个 quad（run-length）：
                            // 绘制调用少 3~4 倍，且长条内部绝无竖缝
                            let start = x;
                            while x < w && row[x] {
                                x += 1;
                            }
                            let x0 = snap(ox + (start + QUIET) as f32 * cell.as_f32());
                            let x1 = snap(ox + (x + QUIET) as f32 * cell.as_f32());
                            let y0 = snap(oy + (y + QUIET) as f32 * cell.as_f32());
                            let y1 = snap(oy + (y + QUIET + 1) as f32 * cell.as_f32());

                            window.paint_quad(fill(
                                Bounds::new(point(px(x0), px(y0)), size(px(x1 - x0), px(y1 - y0))),
                                black(),
                            ));
                        }
                    }
                },
            )
            .size_full(),
        )
    }
}
