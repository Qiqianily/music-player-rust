use gpui::{
    Animation, AnimationExt, Context, Hsla, InteractiveElement, IntoElement, MouseButton,
    ParentElement, SharedString, StatefulInteractiveElement, Styled as _, Window, div, px,
    relative,
};
use gpui_kit::{
    assets::IconName,
    base::{StyledExt, h_flex, v_flex},
    component::{ActiveTheme, Icon},
    prelude::FluentBuilder,
};
use std::time::Duration;

use crate::{
    app::MyApp,
    constants::{EQ_BARS, EQ_HEIGHTS},
    models::{common::Track, home::SortColumn},
    utils::convert::format_duration,
};

// pub fn render(
//     _app: &mut MyApp,
//     _window: &mut Window,
//     cx: &mut gpui::Context<MyApp>,
// ) -> impl IntoElement {
//     let theme = cx.theme();
//     h_flex()
//         .gap_6()
//         .child("Home page")
//         .text_3xl()
//         .text_color(theme.colors.accent)
// }
/// 表头排序指示图标
fn sort_icon(column: SortColumn, sort: Option<(SortColumn, bool)>, muted: Hsla, fg: Hsla) -> Icon {
    match sort {
        Some((c, asc)) if c == column => Icon::new(if asc {
            IconName::ChevronUp
        } else {
            IconName::ChevronDown
        })
        .font_medium()
        .text_color(fg),
        _ => Icon::new(IconName::ChevronsUpDown)
            .font_medium()
            .text_color(muted.opacity(0.7)),
    }
}

/// 正在播放的均衡器动画（暂停时静止、变暗）
fn equalizer(active: bool, color: Hsla) -> impl IntoElement {
    h_flex() // 横向 flex 容器（flex + flex_row）
        .gap(px(2.)) // 子元素之间留 2px 间隙
        .items_end() // 交叉轴对齐到末端 → 竖向底部对齐
        .h(px(14.)) // 容器固定高 14px，给柱子留"生长空间"
        // 生成 3 根柱子，move 把 color 移进闭包
        .children((0..EQ_BARS).map(move |i| {
            // 每根柱子的基础样式：宽 3px、小圆角、背景色
            let bar = div().w(px(2.)).rounded_sm().bg(color);
            if active {
                // —— 播放中：挂一个循环动画 ——
                bar.with_animation(
                    // 动画唯一 ID，每根柱子不同
                    SharedString::from(format!("home-eq-{i}")),
                    // 1.8s 一个周期，无限重复
                    Animation::new(Duration::from_millis(1800)).repeat(),
                    // 每帧回调：delta 是 0.0 → 1.0 的进度
                    move |this, delta| {
                        // 相位偏移，让三根柱子错开，不同步
                        // let phase = i as f32 * 2.1;
                        let phase = i as f32 * (std::f32::consts::TAU / EQ_BARS as f32);
                        // 正弦波 + 取绝对值 → 0..1 的往复振荡；TAU=2π，一个动画周期正好一个正弦周期
                        let t = (delta * std::f32::consts::TAU + phase).sin().abs();
                        // 高度在 4px ~ 14px 之间变化
                        this.h(px(4. + 10. * t))
                    },
                )
                .into_any_element() // 转成统一类型 AnyElement
            } else {
                // if 的两个分支返回的具体类型不同（带 with_animation 的类型 vs 普通 Div），
                // Rust 要求 if/else 类型一致，所以两边都转成擦除类型的 AnyElement
                // （等价于 Box<dyn ...> 的轻量封装）。
                // —— 暂停：静止，使用固定的错落高度 ——
                bar.h(px(EQ_HEIGHTS[i])).into_any_element()
            }
        }))
}

/// 一行曲目
fn track_row(
    track: &Track,           // 曲目数据（借用）
    is_current: bool,        // 是否是"当前选中/播放"的那首
    is_playing: bool,        // 是否正在播放（配合 is_current 给均衡器用）
    cx: &mut Context<MyApp>, // GPUI 上下文，用来拿主题、注册事件
) -> impl IntoElement + use<> {
    // 返回可渲染元素；use<> 表示返回类型不捕获任何生命周期/泛型
    let colors = cx.theme().colors; // 拿到主题色板并克隆，避免后续借用冲突
    let no = track.no; // 曲目编号（Copy，直接取）
    let liked = track.liked; // 是否已收藏
    let title = track.title.clone(); // 必须 clone 成 owned String
    let artist = track.artist.clone(); // 同上
    let duration = track.duration; // 时长（Copy）

    // 颜色别名，后面反复用到
    let fg = colors.foreground; // 普通前景色（标题）
    let muted = colors.muted_foreground; // 弱化色（序号、艺术家、时长）
    let hover_bg = colors.list_hover; // hover 背景
    let active_bg = colors.list_active; // 当前曲目背景
    let row_border = colors.border.opacity(0.5); // 半透明边框色

    h_flex() // 横向 flex 容器 = 一整行
        .id(("home-track", no)) // 稳定 ID，每行唯一（用于状态/动画/内部引用）
        .group("home-track-row") // 声明一个 hover group，子元素可监听它
        .h(px(52.)) // 行高固定 52px
        .flex_shrink_0() // 在父 flex 里不被压缩，保证行高稳定
        .px_5() // 水平内边距
        .gap_4() // 子列之间间距
        .text_base() // 基础字号
        .cursor_pointer() // 鼠标变手型
        .border_b_1() // 底部 1px 边框（分隔线）
        .border_color(row_border) // 边框颜色（注意：这里会影响所有边）
        .border_l_2() // 左侧 2px 边框（当前曲目的高亮条）
        .border_color(if is_current {
            // 左边框颜色：当前曲目用主色
            colors.primary
        } else {
            colors.border.opacity(0.) // 否则透明（占位，避免布局跳动）
        })
        .hover(move |s| s.bg(hover_bg)) // hover 整行时换背景
        .when(is_current, move |this| this.bg(active_bg)) // 当前曲目常驻高亮背景
        .on_click(cx.listener(move |app, _, _, cx| {
            app.home.play(no); // 点击整行 → 播放这首
            cx.notify(); // 通知 GPUI 重绘
        }))
        // ── 第一列：# 序号 / 播放指示 ──
        .child(div().w(px(36.)).flex_shrink_0().child(if is_current {
            // 当前曲目：显示均衡器动画（播放中用主色，暂停用弱化色）
            equalizer(is_playing, if is_playing { colors.primary } else { muted })
                .into_any_element()
        } else {
            // 非当前曲目：显示序号
            div()
                .text_color(muted)
                .child(no.to_string())
                .into_any_element()
        }))
        // ── 第二列：标题 + 收藏按钮 ──
        .child(
            h_flex()
                .flex_1() // 占满剩余空间
                .min_w(px(0.)) // 允许收缩到 0（配合 truncate 生效）
                .gap_2() // 标题和心形之间 2px
                .overflow_hidden() // 溢出裁剪，防止撑破
                .child(
                    div()
                        .min_w(px(0.)) // 让 truncate 能真正压缩
                        .truncate() // 超长标题显示省略号
                        .text_color(if is_current { colors.primary } else { fg })
                        .child(title),
                )
                .child(
                    div()
                        .id(("home-like", no)) // 每行唯一的收藏按钮 ID
                        .flex_shrink_0() // 不被压缩
                        .p(px(3.)) // 内边距扩大点击热区
                        .cursor_pointer()
                        .when(!liked, |this| {
                            // 未收藏时：
                            this.invisible()// 隐藏（仍占位）
                                .group_hover("home-track-row", |s| s.visible()) // hover 整行才显示
                        })
                        // 按下时阻止冒泡，避免触发整行的播放
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_click(cx.listener(move |app, _, _, cx| {
                            cx.stop_propagation(); // 点击也不冒泡到行
                            app.home.toggle_like(no); // 切换收藏
                            cx.notify();
                        }))
                        .child(
                            Icon::new(IconName::Heart)
                                .font_medium()
                                .text_color(if liked { colors.primary } else { muted }),
                        ),
                ),
        )
        // ── 第三列：艺术家 ──
        .child(
            div()
                .w(relative(0.3)) // 宽度 = 父容器的 30%
                .overflow_hidden()
                .child(div().truncate().text_color(muted).child(artist)),
        )
        // ── 第四列：时长 ──
        .child(
            h_flex()
                .w(px(88.)) // 固定宽 88px
                .flex_shrink_0() // 不被压缩
                .justify_end() // 内容右对齐
                .text_color(muted)
                .child(format_duration(duration)),
        )
}

/// Home Page 入口（替换原来的 render 占位实现）
pub fn render(
    app: &mut MyApp,         // 应用状态（可变，为了排序/播放等操作）
    _window: &mut Window,    // 窗口句柄，本函数未用到
    cx: &mut Context<MyApp>, // GPUI 上下文，用于主题、事件、重绘
) -> impl IntoElement {
    let colors = cx.theme().colors; // 拿主题色板并克隆，避免后续借用冲突
    let muted = colors.muted_foreground; // 弱化色（表头、空状态、未激活排序箭头）
    let fg = colors.foreground; // 前景色（hover 高亮）
    let border = colors.border; // 边框色（表头分隔线）
    let sort = app.home.sort; // 当前排序列：Option<SortColumn>（Copy）
    let current = app.home.current; // 当前曲目编号：Option<usize>
    let playing = app.home.playing; // 是否正在播放
    let is_empty = app.home.tracks.is_empty(); // 列表是否为空（决定是否显示空状态）

    // ────────────────────────────────────────
    // 固定表头：不随列表滚动
    // ────────────────────────────────────────
    let header = h_flex()
        .h(px(44.)) // 表头高 44px
        .flex_shrink_0() // 不被父 flex 压缩
        .px_5() // 水平内边距，和 track_row 一致（px_5）
        .gap_4() // 列间距，和 track_row 一致（gap_4）
        .text_sm() // 小字号
        .text_color(muted) // 默认弱化色
        .border_b_1() // 底部 1px 分隔线
        .border_color(border)
        // 列 1：# —— 点击重置排序
        .child(
            h_flex()
                .id("home-sort-reset") // 稳定 ID
                .w(px(36.)) // 宽 36px，和 track_row 的序号列一致
                .flex_shrink_0()
                .cursor_pointer()
                .hover(move |s| s.text_color(fg)) // hover 变亮
                .on_click(cx.listener(|app, _, _, cx| {
                    app.home.sort = None; // 清空排序，恢复默认顺序
                    cx.notify();
                }))
                .child("#"),
        )
        // 列 2：Title —— 点击按标题排序
        .child(
            h_flex()
                .id("home-sort-title")
                .flex_1() // 占满剩余宽度，和 track_row 的标题列一致
                .min_w(px(0.)) // 允许收缩（flex 子项默认 min-width:auto）
                .justify_between() // 文字靠左、箭头靠右
                .cursor_pointer()
                .hover(move |s| s.text_color(fg))
                .on_click(cx.listener(|app, _, _, cx| {
                    app.home.toggle_sort(SortColumn::Title); // 切换：升序→降序→无
                    cx.notify();
                }))
                .child("Title")
                .child(sort_icon(SortColumn::Title, sort, muted, fg)), // 排序列指示箭头
        )
        // 列 3：Artist —— 点击按艺术家排序
        .child(
            h_flex()
                .id("home-sort-artist")
                .w(relative(0.3)) // 父宽 30%，和 track_row 的艺术家列一致
                .justify_between()
                .cursor_pointer()
                .hover(move |s| s.text_color(fg))
                .on_click(cx.listener(|app, _, _, cx| {
                    app.home.toggle_sort(SortColumn::Artist);
                    cx.notify();
                }))
                .child("Artist")
                .child(sort_icon(SortColumn::Artist, sort, muted, fg)),
        )
        // 列 4：Length —— 点击按时长排序
        .child(
            h_flex()
                .id("home-sort-length")
                .w(px(88.)) // 固定 88px，和 track_row 的时长列一致
                .flex_shrink_0()
                .justify_end() // 时长数值右对齐
                .gap_1()
                .cursor_pointer()
                .hover(move |s| s.text_color(fg))
                .on_click(cx.listener(|app, _, _, cx| {
                    app.home.toggle_sort(SortColumn::Length);
                    cx.notify();
                }))
                .child("Length")
                .child(sort_icon(SortColumn::Length, sort, muted, fg)),
        );

    // ────────────────────────────────────────
    // 构建所有曲目行
    // ────────────────────────────────────────
    let mut rows = Vec::new();
    for track in app.home.ordered() {
        // 按当前排序规则遍历曲目
        rows.push(track_row(
            track,                     // 借用单条曲目
            current == Some(track.no), // 是否是当前曲目
            playing,                   // 是否正在播放（给均衡器用）
            cx,                        // 需要 &mut Context 注册事件
        ));
    }

    // ────────────────────────────────────────
    // 外层纵向容器：表头 + 可滚动列表
    // ────────────────────────────────────────
    v_flex()
        .w_full() // 占满宽度
        .flex_1() // 占满父容器剩余高度
        .min_h_0() // 允许收缩
        .child(header) // 固定表头
        .child(
            v_flex()
                .id("home-track-list") // 稳定 ID（滚动位置等状态保持）
                .flex_1() // 占满表头下方剩余高度
                .min_h_0() // 允许收缩，否则 overflow 不生效
                .overflow_y_scroll() // 纵向滚动
                .pb_2() // 底部留白
                .children(rows) // 所有曲目行
                .when(is_empty, |this| {
                    // 空列表时追加空状态
                    this.child(
                        v_flex()
                            .flex_1()
                            .items_center() // 水平居中
                            .justify_center() // 垂直居中
                            .py_10()
                            .text_base()
                            .text_color(muted)
                            .child("No tracks in this album"),
                    )
                }),
        )
}
