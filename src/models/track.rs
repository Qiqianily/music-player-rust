#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackInfo {
    pub bvid: String,           // BV1oZqqBZEGZ
    pub cid: String,            // 34856567673
    pub title: String,          // 西楼别序
    pub artist: Option<String>, // 赵夕月
    pub owner: String,          // 夕照影音
    pub pic: Option<String>,    // https://i0.hdslb.com/bfs/archive/
    pub duration: u64,          // 227 秒 03:47
}
