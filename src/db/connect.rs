use std::str::FromStr;

use anyhow::Context;
use sqlx::{
    Pool, Sqlite,
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions},
};

// ============================ SQL 片段（编译期拼接） ============================

// ---- 表结构（与你给的脚本逐字一致，可重复执行） ----
const DDL_TABLE: &str = r#"
CREATE TABLE IF NOT EXISTS musics (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    bvid         TEXT    NOT NULL,
    cid          TEXT    NOT NULL,
    title        TEXT    NOT NULL,
    artist       TEXT,
    owner        TEXT    NOT NULL,
    pic          TEXT,
    duration     INTEGER NOT NULL DEFAULT 0 CHECK (duration >= 0),
    is_liked     INTEGER NOT NULL DEFAULT 0 CHECK (is_liked     IN (0, 1)),
    is_collected INTEGER NOT NULL DEFAULT 0 CHECK (is_collected IN (0, 1)),
    search       TEXT    NOT NULL DEFAULT '',
    is_deleted   INTEGER NOT NULL DEFAULT 0 CHECK (is_deleted   IN (0, 1)),
    created_at   TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%d %H:%M:%S', 'now', 'localtime')),
    updated_at   TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%d %H:%M:%S', 'now', 'localtime')),
    UNIQUE (bvid, cid)
)
"#;

const DDL_INDEXES: [&str; 4] = [
    "CREATE INDEX IF NOT EXISTS idx_musics_search     ON musics(search)",
    "CREATE INDEX IF NOT EXISTS idx_musics_is_deleted ON musics(is_deleted)",
    "CREATE INDEX IF NOT EXISTS idx_musics_created_at ON musics(created_at)",
    "CREATE INDEX IF NOT EXISTS idx_musics_owner      ON musics(owner)",
];

/// 执行建表与索引（全部 `IF NOT EXISTS`，可重复调用）。
pub async fn init(pool: &Pool<Sqlite>) -> anyhow::Result<()> {
    sqlx::query(DDL_TABLE)
        .execute(pool)
        .await
        .context("create table musics")?;
    for ddl in DDL_INDEXES {
        sqlx::query(ddl)
            .execute(pool)
            .await
            .with_context(|| format!("create index: {ddl}"))?;
    }
    Ok(())
}

/// 自动建库文件 + WAL + 忙等超时。
pub async fn connect_db() -> anyhow::Result<Pool<Sqlite>> {
    let options = SqliteConnectOptions::from_str("sqlite:data.db")?
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .busy_timeout(std::time::Duration::from_secs(5))
        .foreign_keys(true);

    let pool = SqlitePoolOptions::new()
        .max_connections(8)
        .connect_with(options)
        .await?;

    init(&pool).await?;
    Ok(pool)
}
