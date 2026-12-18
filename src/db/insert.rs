use anyhow::Context;
use sqlx::{Pool, Sqlite};

use crate::models::track::MusicInfo;

/// 插入：不写 id / created_at / updated_at，全部交给 DDL 默认值。
const SQL_INSERT: &str = r#"
INSERT INTO musics (
    bvid, cid, title, artist, owner, pic, duration,
    is_liked, is_collected, search, is_deleted
) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
RETURNING id, bvid, cid, title, artist, owner, pic, duration,
          is_liked, is_collected, search, is_deleted, created_at, updated_at
"#;

/// 新增一条（业务键冲突则返回错误，适合「首次入库」）。
pub async fn insert(pool: &Pool<Sqlite>, m: &MusicInfo) -> anyhow::Result<MusicInfo> {
    sqlx::query_as::<_, MusicInfo>(SQL_INSERT)
        .bind(&m.bvid)
        .bind(&m.cid)
        .bind(&m.title)
        .bind(&m.artist)
        .bind(&m.owner)
        .bind(&m.pic)
        .bind(m.duration)
        .bind(m.is_liked)
        .bind(m.is_collected)
        .bind(&m.search)
        .bind(m.is_deleted)
        .fetch_one(pool)
        .await
        .context("insert musics")
}
