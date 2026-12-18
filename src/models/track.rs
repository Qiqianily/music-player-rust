use sqlx::{prelude::FromRow, types::chrono::NaiveDateTime};

use crate::utils;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct MusicInfo {
    #[serde(default)]
    pub id: i64, // 自增主键；写入时忽略，`0` 表示尚未落库
    pub bvid: String,           // BV1oZqqBZEGZ
    pub cid: String,            // 34856567673
    pub title: String,          // 西楼别序
    pub artist: Option<String>, // 赵夕月
    pub owner: String,          // 夕照影音
    pub pic: Option<String>,    // https://i0.hdslb.com/bfs/archive/
    pub duration: i64,          // 227 秒 03:47
    pub is_liked: bool,         // 是否喜欢
    pub is_collected: bool,     // 是否收藏
    pub search: String,         // 搜索关键词
    pub is_deleted: bool,       // 是否删除
    #[serde(skip)]
    pub created_at: NaiveDateTime, // 创建时间
    #[serde(skip)]
    pub updated_at: NaiveDateTime, // 更新时间
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct TrackInfo {
    pub bvid: String,           // BV1oZqqBZEGZ
    pub cid: String,            // 34856567673
    pub title: String,          // 西楼别序
    pub artist: Option<String>, // 赵夕月
    pub owner: String,          // 夕照影音
    pub pic: Option<String>,    // https://i0.hdslb.com/bfs/archive/
    pub duration: i64,          // 227 秒 03:47
}

impl From<TrackInfo> for MusicInfo {
    fn from(data: TrackInfo) -> Self {
        let songer = data.artist.clone().unwrap_or("Unknown".to_string());
        let search = format!("{}-{}", data.title, songer);
        let time = utils::time::get_local_naive_datetime();
        MusicInfo {
            id: 0,
            bvid: data.bvid,
            cid: data.cid,
            title: data.title,
            artist: data.artist,
            owner: data.owner,
            pic: None,
            duration: data.duration,
            is_liked: false,
            is_collected: false,
            search,
            is_deleted: false,
            created_at: time,
            updated_at: time,
        }
    }
}
