use crate::models::audio::DashAudio;

#[derive(serde::Deserialize, serde::Serialize, Debug)]
pub struct VideoData {
    pub bvid: String,
    pub title: String,
    pub cid: i64,
    pub owner: Owner,
    pub duration: i64,
    pub pic: Option<String>,
}

#[derive(serde::Deserialize, serde::Serialize, Debug)]
pub struct Owner {
    pub name: String,
}

#[derive(Debug, serde::Deserialize, serde::Serialize)]
pub struct Dash {
    #[serde(default)]
    // pub video: Vec<DashVideo>,
    pub audio: Vec<DashAudio>,
}

// #[derive(Debug, serde::Deserialize, serde::Serialize)]
// pub struct DashVideo {
//     /// 视频质量 id：
//     /// - 120 超清 4K
//     /// - 112 高清 1080P+
//     /// - 80  高清 1080P
//     /// - 64  高清 720P
//     /// - 32  清晰 480P
//     /// - 16  流畅 360P
//     pub id: u32,
//     #[serde(default)]
//     pub base_url: Option<String>, // 主播放地址
//     #[serde(default)]
//     pub backup_url: Vec<String>, // 备用播放地址
//     #[serde(default)]
//     pub codecs: String, // 音频编解码器标识
// }
// https://api.bilibili.com/x/player/playurl?bvid=BV1r7411p7R4&cid=321818216&fnval=4048&fnver=0&fourk=1
// "accept_description": [
// "超清 4K",
// "高清 1080P+",
// "高清 1080P",
// "高清 720P",
// "清晰 480P",
// "流畅 360P"
// ],
//
// "accept_quality": [
// 120,
// 112,
// 80,
// 64,
// 32,
// 16
// ],
