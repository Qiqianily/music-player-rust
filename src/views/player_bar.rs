use std::sync::Arc;

use gpui_kit::{
    Context, Hsla, InteractiveElement, IntoElement, ParentElement as _, SharedString,
    StatefulInteractiveElement, Styled as _, Window,
    assets::IconName,
    base::{StyledExt, h_flex, v_flex},
    component::{ActiveTheme, Icon, ThemeColor},
    div,
    prelude::FluentBuilder,
    px, relative,
};

use crate::{app::MyApp, utils::convert::format_duration};

/// 底部播放条高度（逻辑像素），供 `MyApp::render` 布局参考
pub const PLAYER_BAR_HEIGHT: f32 = 96.;
/// 滑块点击热区的分段数：把点击位置换算成 0..=1 的比例
const SEEK_STEPS: usize = 20;
/// 滑块回调，供各分段热区共享
type SeekCallback = Arc<dyn Fn(&mut MyApp, f32)>;

/// 滑块配色（底轨 / 已填充 / 圆形滑块）
#[derive(Clone, Copy)]
struct SliderColors {
    track: Hsla,
    fill: Hsla,
    thumb: Hsla,
}

/// 播放条上的小图标按钮
///
/// `active` 决定图标是否使用主色（随机 / 循环 / 歌词 / 队列等开关态）。
/// 颜色通过父元素的 `text_color` 继承给 Icon，因此 hover 变亮无需单独处理图标。
fn icon_button<F>(
    id: &'static str,
    icon: IconName,
    active: bool,
    colors: ThemeColor,
    cx: &mut Context<MyApp>,
    action: F,
) -> impl IntoElement + use<F>
where
    F: Fn(&mut MyApp) + 'static,
{
    let fg = colors.foreground;
    let primary = colors.primary;
    // 参考图中未激活图标是浅灰而非主题的极暗 muted，这里按前景色降透明度取中间调
    let idle = fg.opacity(0.65);

    div()
        .id(id)
        .size(px(28.))
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(px(5.))
        .cursor_pointer()
        .text_color(if active { primary } else { idle })
        .when(active, move |this| this.bg(primary.opacity(0.14)))
        .hover(move |style| style.text_color(fg).bg(fg.opacity(0.1)))
        .on_click(cx.listener(move |app, _, _, cx| {
            action(app);
            cx.notify();
        }))
        .child(Icon::new(icon).size(px(18.)))
}

/// 细滑块（播放进度与音量共用）
///
/// GPUI 的 `on_click` 回调只能拿到窗口坐标，无法直接读取元素宽度，
/// 因此用一层绝对定位的等分热区把点击换算成比例，视觉轨道本身保持连续。
/// `width` 为 `None` 时占满父容器剩余宽度（进度条），`Some(w)` 为固定宽度（音量）。
fn slider<F>(
    id: &'static str,
    ratio: f32,
    width: Option<f32>,
    palette: SliderColors,
    cx: &mut Context<MyApp>,
    on_seek: F,
) -> impl IntoElement + use<F>
where
    F: Fn(&mut MyApp, f32) + 'static,
{
    let ratio = ratio.clamp(0., 1.);
    let seek: SeekCallback = Arc::new(on_seek);

    div()
        .id(id)
        .relative()
        .h(px(14.))
        .flex()
        .items_center()
        .cursor_pointer()
        .when_some(width, |this, w| this.w(px(w)).flex_shrink_0())
        .when(width.is_none(), |this| this.flex_1().min_w(px(0.)))
        // 视觉轨道：底轨 + 已填充部分 + 末端圆形滑块
        .child(
            div()
                .w_full()
                .h(px(6.))
                .rounded_full()
                .bg(palette.track)
                .child(
                    div()
                        .h_full()
                        .w(relative(ratio))
                        .rounded_full()
                        .bg(palette.fill)
                        .flex()
                        .items_center()
                        .justify_end()
                        .child(
                            div()
                                .size(px(10.))
                                .flex_shrink_0()
                                .rounded_full()
                                .bg(palette.thumb),
                        ),
                ),
        )
        // 点击热区：绝对覆盖，按段换算比例
        .child(
            h_flex()
                .absolute()
                .inset_0()
                .children((0..SEEK_STEPS).map(|step| {
                    let step_ratio = (step as f32 + 0.5) / SEEK_STEPS as f32;
                    let cb = seek.clone();
                    div().id((id, step)).flex_1().h_full().on_click(cx.listener(
                        move |app, _, _, cx| {
                            cb(app, step_ratio);
                            cx.notify();
                        },
                    ))
                })),
        )
}

/// 底部播放条（对应 Music.png 的 play bar）
///
/// 三段式布局：左侧封面 + 曲目信息 + 收藏；中部控制按钮 + 进度条；
/// 右侧歌词 / 队列 / 音量 / 全屏。所有状态取自 `app.home`，与 Home 页共享。
pub fn render(
    app: &mut MyApp,         // 应用状态（可变，为了排序/播放等操作）
    _window: &mut Window,    // 窗口句柄，本函数未用到
    cx: &mut Context<MyApp>, // GPUI 上下文，用于主题、事件、重绘
) -> impl IntoElement {
    let colors = cx.theme().colors;
    let fg = colors.foreground;
    let muted = colors.muted_foreground;
    let primary = colors.primary;
    let border = colors.border;
    let bar_bg = colors.muted.opacity(0.55);
    let slider_colors = SliderColors {
        track: border.opacity(0.9),
        fill: primary,
        thumb: gpui_kit::white(),
    };

    // 先快照曲目数据，避免后续注册 listener 时与 app 的可变借用冲突
    let (title, artist, liked, duration, elapsed, progress) = match app.home.current_track() {
        Some(track) => (
            track.title.clone(),
            track.artist.clone(),
            track.liked,
            track.duration,
            app.home.elapsed.min(track.duration),
            app.home.progress(),
        ),
        None => (
            SharedString::from("未在播放"),
            SharedString::from("选择一首歌曲开始播放"),
            false,
            0,
            0,
            0.,
        ),
    };

    let playing = app.home.playing;
    let shuffle = app.home.shuffle;
    let repeat = app.home.repeat;
    let is_muted = app.home.muted;
    let volume = if is_muted { 0. } else { app.home.volume };
    let lyrics_open = app.home.lyrics_open;
    let queue_open = app.home.queue_open;
    let fullscreen = app.home.fullscreen;

    // ────────────────────────────────────────
    // 左侧：封面 + 曲目信息 + 收藏
    // ────────────────────────────────────────
    let cover = div()
        .size(px(60.))
        .flex_shrink_0()
        .rounded(px(6.))
        .bg(primary.opacity(0.32))
        .border_1()
        .border_color(primary.opacity(0.45))
        .flex()
        .items_center()
        .justify_center()
        .child(
            Icon::new(IconName::Music2)
                .size(px(20.))
                .text_color(primary.opacity(0.95)),
        );

    let left = h_flex()
        .w(px(280.))
        .flex_shrink_0()
        .gap(px(10.))
        .items_center()
        .child(cover)
        .child(
            h_flex()
                .flex_1()
                .min_w(px(0.))
                .gap(px(6.))
                .items_center()
                .child(
                    v_flex()
                        .flex_1()
                        .min_w(px(0.))
                        .gap(px(2.))
                        .child(
                            div()
                                .text_sm()
                                .font_medium()
                                .text_color(fg)
                                .truncate()
                                .child(title),
                        )
                        .child(div().text_xs().text_color(muted).truncate().child(artist)),
                )
                .child(icon_button(
                    "player-like",
                    IconName::Heart,
                    liked,
                    colors,
                    cx,
                    |app| {
                        if let Some(no) = app.home.current {
                            app.home.toggle_like(no);
                        }
                    },
                )),
        );

    // ────────────────────────────────────────
    // 中部：播放控制 + 进度条
    // ────────────────────────────────────────
    let controls = h_flex()
        .gap(px(16.))
        .items_center()
        .justify_center()
        .child(icon_button(
            "player-shuffle",
            IconName::Shuffle,
            shuffle,
            colors,
            cx,
            |app| app.home.shuffle = !app.home.shuffle,
        ))
        .child(icon_button(
            "player-prev",
            IconName::SkipBack,
            false,
            colors,
            cx,
            |app| app.home.prev(),
        ))
        .child(
            div()
                .id("player-toggle")
                .size(px(26.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(5.))
                .border_1()
                .border_color(muted.opacity(0.65))
                .cursor_pointer()
                .text_color(fg)
                .hover(move |style| style.border_color(fg).bg(fg.opacity(0.08)))
                .on_click(cx.listener(|app, _, _, cx| {
                    app.home.toggle_play();
                    cx.notify();
                }))
                .child(
                    Icon::new(if playing {
                        IconName::Pause
                    } else {
                        IconName::Play
                    })
                    .size(px(13.)),
                ),
        )
        .child(icon_button(
            "player-next",
            IconName::SkipForward,
            false,
            colors,
            cx,
            |app| app.home.next(),
        ))
        .child(icon_button(
            "player-repeat",
            IconName::Repeat,
            repeat,
            colors,
            cx,
            |app| app.home.repeat = !app.home.repeat,
        ));

    let seek_row = h_flex()
        .w_full()
        .gap(px(10.))
        .items_center()
        .child(
            div()
                .w(px(36.))
                .flex_shrink_0()
                .text_xs()
                .text_color(muted)
                .child(format_duration(elapsed)),
        )
        .child(slider(
            "player-progress",
            progress,
            None,
            slider_colors,
            cx,
            |app, ratio| app.home.seek(ratio),
        ))
        .child(
            div()
                .w(px(36.))
                .flex_shrink_0()
                .text_xs()
                .text_color(muted)
                .child(format_duration(duration)),
        );

    let center = v_flex()
        .flex_1()
        .min_w(px(0.))
        .gap(px(4.))
        .items_center()
        .child(controls)
        .child(seek_row);

    // ────────────────────────────────────────
    // 右侧：歌词 / 队列 / 静音 + 音量 / 全屏
    // ────────────────────────────────────────
    let right = h_flex()
        .w(px(280.))
        .flex_shrink_0()
        .gap(px(8.))
        .items_center()
        .justify_end()
        .child(icon_button(
            "player-lyrics",
            IconName::Mic,
            lyrics_open,
            colors,
            cx,
            |app| app.home.lyrics_open = !app.home.lyrics_open,
        ))
        .child(icon_button(
            "player-queue",
            IconName::ListMusic,
            queue_open,
            colors,
            cx,
            |app| app.home.queue_open = !app.home.queue_open,
        ))
        .child(icon_button(
            "player-mute",
            if is_muted || volume == 0. {
                IconName::VolumeX
            } else {
                IconName::Volume2
            },
            false,
            colors,
            cx,
            |app| app.home.muted = !app.home.muted,
        ))
        .child(slider(
            "player-volume",
            volume,
            Some(88.),
            slider_colors,
            cx,
            |app, ratio| app.home.set_volume(ratio),
        ))
        .child(icon_button(
            "player-fullscreen",
            IconName::Maximize2,
            fullscreen,
            colors,
            cx,
            |app| app.home.fullscreen = !app.home.fullscreen,
        ));

    // 播放条本体：比主内容区略亮的深青灰底 + 顶部细边框与圆角
    h_flex()
        .w_full()
        .h(px(PLAYER_BAR_HEIGHT))
        .flex_shrink_0()
        .gap(px(20.))
        .items_center()
        .px(px(20.))
        .bg(bar_bg)
        .border_t_1()
        .border_color(border)
        .rounded_t(px(10.))
        .child(left)
        .child(center)
        .child(right)
}
