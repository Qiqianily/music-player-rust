use crate::models::common::Track;

/// 可排序的列
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SortColumn {
    Title,
    Artist,
    Length,
}

/// Home 页状态，挂在 MyApp 上：`pub home: HomeState`
pub struct HomeState {
    pub tracks: Vec<Track>,
    /// 当前曲目编号（Track::no）
    pub current: Option<usize>,
    /// 是否正在播放（false = 暂停）
    pub playing: bool,
    /// None = 专辑顺序；Some((列, 是否升序))
    pub sort: Option<(SortColumn, bool)>,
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
}
