use crate::models::common::Track;

/// 可排序的列
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SortColumn {
    Title,
    Artist,
    Length,
}

/// Home 页状态，挂在 MyApp 上：`pub home: HomeState`
///
/// 播放条（player_bar）与 Home 页共用这份状态，避免两处进度/播放状态不一致。
pub struct HomeState {
    pub tracks: Vec<Track>,
    /// 当前曲目编号（Track::no）
    pub current: Option<usize>,
    /// 是否正在播放（false = 暂停）
    pub playing: bool,
    /// None = 专辑顺序；Some((列, 是否升序))
    pub sort: Option<(SortColumn, bool)>,
    /// 随机播放
    pub shuffle: bool,
    /// 列表循环（播到末尾回到第一首）
    pub repeat: bool,
    /// 音量 0.0..=1.0
    pub volume: f32,
    /// 静音
    pub muted: bool,
    /// 当前曲目已播放秒数
    pub elapsed: u32,
    /// 歌词面板开关（播放条右侧按钮）
    pub lyrics_open: bool,
    /// 队列面板开关（播放条右侧按钮）
    pub queue_open: bool,
    /// 沉浸/全屏模式开关
    pub fullscreen: bool,
}

impl Default for HomeState {
    fn default() -> Self {
        const ALBUM: &[(usize, &str, &str, u32, bool)] = &[
            (1, "西楼别序", "赵兮月", 227, true),
            (2, "长大成人", "范茹", 216, false),
            (3, "天高地厚", "信乐团", 301, false),
            (4, "青花瓷", "周杰伦", 242, false),
            (5, "Secret Garden", "Spiritbox", 219, false),
            (6, "Silk In The Strings", "Spiritbox", 177, true),
            (7, "Holy Roller", "Spiritbox", 173, true),
            (8, "Eternal Blue", "Spiritbox", 239, false),
            (9, "We Live In A Strange World", "Spiritbox", 168, true),
            (10, "Halcyon", "Spiritbox", 220, false),
            (11, "Constance", "Spiritbox", 211, false),
            (12, "Soft Spine", "Spiritbox", 177, false),
            (13, "Soft Spine", "Spiritbox", 177, false),
            (14, "Soft Spine", "Spiritbox", 3634, false),
            (15, "Soft Spine", "Spiritbox", 177, false),
            (16, "Soft Spine", "Spiritbox", 177, false),
            (17, "Soft Spine", "Spiritbox", 3599, false),
            (18, "Soft Spine", "Spiritbox", 177, false),
            (19, "Soft Spine", "Spiritbox", 177, false),
            (20, "Soft Spine", "Spiritbox", 177, false),
            (21, "Soft Spine", "Spiritbox", 4392, false),
            (22, "Soft Spine", "Spiritbox", 177, false),
            (23, "Soft Spine", "Spiritbox", 177, false),
            (24, "Soft Spine", "Spiritbox", 177, false),
            (25, "Soft Spine", "Spiritbox", 177, false),
            (26, "Soft Spine", "Spiritbox", 177, false),
            (27, "Soft Spine", "Spiritbox", 177, false),
            (28, "Soft Spine", "Spiritbox", 177, false),
            (29, "Soft Spine", "Spiritbox", 177, false),
            (30, "Soft Spine", "Spiritbox", 177, false),
            (31, "Soft Spine", "Spiritbox", 177, false),
            (32, "Soft Spine", "Spiritbox", 177, false),
            (33, "Soft Spine", "Spiritbox", 177, false),
            (34, "Soft Spine", "Spiritbox", 177, false),
            (35, "Soft Spine", "Spiritbox", 177, false),
        ];
        Self {
            tracks: ALBUM
                .iter()
                .map(|&(no, title, artist, duration, liked)| Track {
                    no,
                    title: title.into(),
                    artist: artist.into(),
                    duration,
                    liked,
                })
                .collect(),
            current: Some(3),
            playing: true,
            sort: None,
            shuffle: false,
            repeat: false,
            volume: 0.7,
            muted: false,
            elapsed: 45,
            lyrics_open: false,
            queue_open: true,
            fullscreen: false,
        }
    }
}

impl HomeState {
    /// 按当前排序返回曲目（默认专辑顺序，排序稳定）
    pub fn ordered(&self) -> Vec<&Track> {
        // 先把数据收集起来
        let mut rows: Vec<&Track> = self.tracks.iter().collect();
        // 根据排序的规则，
        if let Some((column, asc)) = self.sort {
            // 根据每一列的属性来排
            rows.sort_by(|pre, next| {
                let ord = match column {
                    SortColumn::Title => pre.title.to_lowercase().cmp(&next.title.to_lowercase()),
                    SortColumn::Artist => {
                        pre.artist.to_lowercase().cmp(&next.artist.to_lowercase())
                    }
                    SortColumn::Length => pre.duration.cmp(&next.duration),
                };
                // 按序号来排
                let ord = ord.then_with(|| pre.no.cmp(&next.no));
                // 如果是升序，就反转
                if asc { ord } else { ord.reverse() }
            });
        }
        rows
    }
    /// 点击表头：升序 → 降序 → 恢复专辑顺序
    pub fn toggle_sort(&mut self, column: SortColumn) {
        self.sort = match self.sort {
            Some((c, true)) if c == column => Some((c, false)),
            Some((c, false)) if c == column => None,
            _ => Some((column, true)),
        };
    }

    /// 点击行：切换曲目；点击当前曲目则播放 / 暂停
    pub fn play(&mut self, no: usize) {
        if self.current == Some(no) {
            self.playing = !self.playing;
        } else {
            self.current = Some(no);
            self.playing = true;
        }
    }
    /// 切换喜欢与否
    pub fn toggle_like(&mut self, no: usize) {
        if let Some(track) = self.tracks.iter_mut().find(|t| t.no == no) {
            // track.liked.toggle(); // 从 1.100.0 开始可用
            track.liked = !track.liked;
        }
    }

    // ────────────────────────────────────────
    // 播放条（player_bar）使用的状态与方法
    // ────────────────────────────────────────

    /// 当前曲目
    pub fn current_track(&self) -> Option<&Track> {
        self.current
            .and_then(|no| self.tracks.iter().find(|t| t.no == no))
    }

    /// 当前曲目的总时长（秒），无曲目时为 0
    pub fn duration(&self) -> u32 {
        self.current_track().map_or(0, |t| t.duration)
    }

    /// 播放进度 0.0..=1.0
    pub fn progress(&self) -> f32 {
        let duration = self.duration();
        if duration == 0 {
            0.
        } else {
            (self.elapsed as f32 / duration as f32).clamp(0., 1.)
        }
    }

    /// 播放 / 暂停；尚未选择曲目时自动选中排序后的第一首
    pub fn toggle_play(&mut self) {
        if self.current.is_none() {
            self.current = self.ordered().first().map(|t| t.no);
            self.elapsed = 0;
        }
        self.playing = !self.playing;
    }

    /// 切到指定曲目并重置进度
    fn select(&mut self, no: usize) {
        self.current = Some(no);
        self.elapsed = 0;
        self.playing = true;
    }

    /// 按当前排序得到曲目编号序列（切歌仍遵循列表所见顺序）
    fn order(&self) -> Vec<usize> {
        self.ordered().iter().map(|t| t.no).collect()
    }

    /// 下一首：随机 / 顺序 / 循环；到末尾且未开循环时暂停
    pub fn next(&mut self) {
        let order = self.order();
        if order.is_empty() {
            return;
        }
        let Some(index) = self
            .current
            .and_then(|no| order.iter().position(|&n| n == no))
        else {
            self.select(order[0]);
            return;
        };

        if self.shuffle && order.len() > 1 {
            // 用系统纳秒做轻量随机源，避免为 UI 引入 rand 依赖；保证不重复当前曲目
            let seed = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.subsec_nanos() as usize)
                .unwrap_or(0);
            let mut next = seed % order.len();
            if next == index {
                next = (next + 1) % order.len();
            }
            self.select(order[next]);
            return;
        }

        if index + 1 < order.len() {
            self.select(order[index + 1]);
        } else if self.repeat {
            self.select(order[0]);
        } else {
            self.elapsed = self.duration();
            self.playing = false;
        }
    }

    /// 上一首：播放超过 3 秒时先回到开头，否则切到上一首
    pub fn prev(&mut self) {
        if self.elapsed > 3 {
            self.elapsed = 0;
            return;
        }
        let order = self.order();
        if order.is_empty() {
            return;
        }
        let index = self
            .current
            .and_then(|no| order.iter().position(|&n| n == no))
            .unwrap_or(0);
        let previous = if index == 0 {
            order.len() - 1
        } else {
            index - 1
        };
        self.select(order[previous]);
    }

    /// 跳转到指定比例（0.0..=1.0）
    pub fn seek(&mut self, ratio: f32) {
        self.elapsed = (self.duration() as f32 * ratio.clamp(0., 1.)) as u32;
    }

    /// 设置音量比例（0.0..=1.0），0 视为静音
    pub fn set_volume(&mut self, ratio: f32) {
        self.volume = ratio.clamp(0., 1.);
        self.muted = self.volume == 0.;
    }
}
