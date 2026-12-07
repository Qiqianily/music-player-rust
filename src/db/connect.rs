use anyhow::Context;
use sqlx::{Pool, Sqlite, SqlitePool};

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
    UNIQUE (bvid, cid)                    -- ← 唯一约束，替代第二个 PRIMARY KEY
);
"#;

const DDL_INDEXES: [&str; 5] = [
    "CREATE INDEX IF NOT EXISTS idx_musics_search      ON musics(search);",
    "CREATE INDEX IF NOT EXISTS idx_musics_is_deleted  ON musics(is_deleted);",
    "CREATE INDEX IF NOT EXISTS idx_musics_created_at  ON musics(created_at);",
    "CREATE INDEX IF NOT EXISTS idx_musics_owner       ON musics(owner);",
    "CREATE INDEX IF NOT EXISTS idx_musics_flags   ON musics(is_liked, is_collected);",
];

/// 建表 + 建索引。建议在 `connect_db` 之后调用一次。
pub async fn init(pool: &Pool<Sqlite>) -> anyhow::Result<()> {
    sqlx::query(DDL_TABLE)
        .execute(pool)
        .await
        .context("create table music_info")?;
    for ddl in DDL_INDEXES {
        sqlx::query(ddl)
            .execute(pool)
            .await
            .with_context(|| format!("create index: {ddl}"))?;
    }
    Ok(())
}
pub async fn connect_db() -> anyhow::Result<Pool<Sqlite>> {
    let database_url = "sqlite:data.db";
    // let options = SqliteConnectOptions::new().filename(database_url);
    let pool = SqlitePool::connect(database_url).await?;
    Ok(pool)
}
