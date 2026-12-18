use anyhow::Context;
use sqlx::{Pool, Sqlite};

use crate::models::track::MusicInfo;

const SQL_GET_BY_ID: &str = r#"
SELECT id, bvid, cid, title, artist, owner, pic, duration,
       is_liked, is_collected, search, is_deleted, created_at, updated_at
FROM musics
WHERE id = ?
"#;

const SQL_GET_BY_BVID: &str = r#"
SELECT id, bvid, cid, title, artist, owner, pic, duration,
       is_liked, is_collected, search, is_deleted, created_at, updated_at
FROM musics
WHERE bvid = ? AND is_deleted = 0
ORDER BY duration ASC, id ASC
"#;

/// LIKE 模式转义：`\`、`%`、`_` 一律按字面量匹配
#[inline]
fn like(kw: &str) -> String {
    format!(
        "%{}%",
        kw.replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_")
    )
}
/// 按自增主键查询。
pub async fn get_by_id(pool: &Pool<Sqlite>, id: i64) -> anyhow::Result<Option<MusicInfo>> {
    sqlx::query_as::<_, MusicInfo>(SQL_GET_BY_ID)
        .bind(id)
        .fetch_optional(pool)
        .await
        .context("get_by_id musics")
}

const SQL_GET: &str = r#"
SELECT id, bvid, cid, title, artist, owner, pic, duration,
       is_liked, is_collected, search, is_deleted, created_at, updated_at
FROM musics
WHERE bvid = ? AND cid = ?
"#;

/// 按业务唯一键查询（包含软删除记录，由调用方看 `is_deleted`）。
pub async fn get(pool: &Pool<Sqlite>, bvid: &str, cid: &str) -> anyhow::Result<Option<MusicInfo>> {
    sqlx::query_as::<_, MusicInfo>(SQL_GET)
        .bind(bvid)
        .bind(cid)
        .fetch_optional(pool)
        .await
        .context("get musics")
}

/// 某个视频下的全部分 P（未删除，按时长升序）。
pub async fn get_by_bvid(pool: &Pool<Sqlite>, bvid: &str) -> anyhow::Result<Vec<MusicInfo>> {
    sqlx::query_as::<_, MusicInfo>(SQL_GET_BY_BVID)
        .bind(bvid)
        .fetch_all(pool)
        .await
        .context("get_by_bvid musics")
}

const SQL_SEARCH: &str = r#"
SELECT id, bvid, cid, title, artist, owner, pic, duration,
       is_liked, is_collected, search, is_deleted, created_at, updated_at
FROM musics
WHERE is_deleted = 0
  AND (
        search LIKE ?1 ESCAPE '\'
     OR title LIKE ?1 ESCAPE '\'
     OR IFNULL(artist, '') LIKE ?1 ESCAPE '\'
     OR owner LIKE ?1 ESCAPE '\'
  )
ORDER BY created_at DESC, id DESC
LIMIT ?2 OFFSET ?3
"#;
/// 关键词模糊查询：命中 `search` / 标题 / 歌手 / UP 主。
pub async fn search_by_keyword(
    pool: &Pool<Sqlite>,
    keyword: &str,
    limit: i64,
    offset: i64,
) -> anyhow::Result<Vec<MusicInfo>> {
    sqlx::query_as::<_, MusicInfo>(SQL_SEARCH)
        .bind(like(keyword))
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await
        .context("search_by_keyword musics")
}

const SQL_LIST: &str = r#"
SELECT id, bvid, cid, title, artist, owner, pic, duration,
       is_liked, is_collected, search, is_deleted, created_at, updated_at
FROM musics
WHERE is_deleted = 0
ORDER BY created_at DESC, id DESC
LIMIT ? OFFSET ?
"#;

// 分页列表。`ORDER BY created_at DESC, id DESC`：同一秒入库的多条靠自增 id 稳定排序。
pub async fn list(
    pool: &Pool<Sqlite>,
    page: i64,
    page_size: i64,
) -> anyhow::Result<Vec<MusicInfo>> {
    let offset = (page.max(1) - 1) * page_size;
    sqlx::query_as::<_, MusicInfo>(SQL_LIST)
        .bind(page_size)
        .bind(offset)
        .fetch_all(pool)
        .await
        .context("list musics")
}

const SQL_QUERY_ALL: &str = r#"
SELECT id, bvid, cid, title, artist, owner, pic, duration,
       is_liked, is_collected, search, is_deleted, created_at, updated_at
FROM musics
WHERE is_deleted = 0
ORDER BY created_at DESC, id DESC
"#;

pub async fn query_all(pool: &Pool<Sqlite>) -> anyhow::Result<Vec<MusicInfo>> {
    sqlx::query_as::<_, MusicInfo>(SQL_QUERY_ALL)
        .fetch_all(pool)
        .await
        .context("list musics")
}
