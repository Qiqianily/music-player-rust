use gpui_kit::SharedString;

// [1] 《西楼别序》(03:46) bvid: BV1oZqqBZEGZ cid: 34856567673 演唱: 赵兮月 上传者:夕照影音

/// 一首曲目
#[derive(Clone)]
pub struct Track {
    pub no: usize,            // index
    pub title: SharedString,  // 歌名
    pub artist: SharedString, // 歌手
    pub duration: u32,        // 时长（秒）
    pub liked: bool,          // 是否喜欢
}
