-- Add up migration script here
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

CREATE INDEX IF NOT EXISTS idx_musics_search      ON musics(search);
CREATE INDEX IF NOT EXISTS idx_musics_is_deleted  ON musics(is_deleted);
CREATE INDEX IF NOT EXISTS idx_musics_created_at  ON musics(created_at);
CREATE INDEX IF NOT EXISTS idx_musics_owner       ON musics(owner);
