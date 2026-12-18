use anyhow::Context;
use sqlx::{Pool, Sqlite};

use crate::models::track::MusicInfo;

/// 单条 upsert：冲突时覆盖业务字段，保留 id 与 created_at。
const SQL_UPSERT: &str = r#"
INSERT INTO musics (
    bvid, cid, title, artist, owner, pic, duration,
    is_liked, is_collected, search, is_deleted
) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
ON CONFLICT (bvid, cid) DO UPDATE SET
    title        = excluded.title,
    artist       = excluded.artist,
    owner        = excluded.owner,
    pic          = excluded.pic,
    duration     = excluded.duration,
    is_liked     = excluded.is_liked,
    is_collected = excluded.is_collected,
    search       = excluded.search,
    is_deleted   = excluded.is_deleted,
    updated_at   = datetime('now', 'localtime')
RETURNING id, bvid, cid, title, artist, owner, pic, duration,
          is_liked, is_collected, search, is_deleted, created_at, updated_at
"#;

/// 批量 upsert 不带 RETURNING，减少逐行开销。
const SQL_UPSERT_NO_RETURNING: &str = r#"
INSERT INTO musics (
    bvid, cid, title, artist, owner, pic, duration,
    is_liked, is_collected, search, is_deleted
) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
ON CONFLICT (bvid, cid) DO UPDATE SET
    title        = excluded.title,
    artist       = excluded.artist,
    owner        = excluded.owner,
    pic          = excluded.pic,
    duration     = excluded.duration,
    is_liked     = excluded.is_liked,
    is_collected = excluded.is_collected,
    search       = excluded.search,
    is_deleted   = excluded.is_deleted,
    updated_at   = datetime('now', 'localtime')
"#;

/// 新增或按 `(bvid, cid)` 覆盖更新，返回最终落库行（含真实 id 与时间戳）。抓取任务用这个。
pub async fn upsert(pool: &Pool<Sqlite>, m: &MusicInfo) -> anyhow::Result<MusicInfo> {
    sqlx::query_as::<_, MusicInfo>(SQL_UPSERT)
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
        .context("upsert musics")
}

/// 批量 upsert，单事务提交；返回写入条数。
pub async fn upsert_many(pool: &Pool<Sqlite>, items: &[MusicInfo]) -> anyhow::Result<u64> {
    if items.is_empty() {
        return Ok(0);
    }
    let mut tx = pool.begin().await?;
    for m in items {
        sqlx::query(SQL_UPSERT_NO_RETURNING)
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
            .execute(&mut *tx)
            .await
            .context("upsert musics (batch)")?;
    }
    tx.commit().await?;
    Ok(items.len() as u64)
}
