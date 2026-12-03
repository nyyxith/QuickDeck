// SQLite database layer – stores recent launches, favourites, website shortcuts,
// custom commands and workflow definitions.

use anyhow::{Context, Result};
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

// ── Schema ────────────────────────────────────────────────────────────────────

const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS recent_launches (
    id        INTEGER PRIMARY KEY AUTOINCREMENT,
    item_id   TEXT    NOT NULL,
    item_type TEXT    NOT NULL,
    launched_at TEXT  NOT NULL,
    launch_count INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE IF NOT EXISTS favourites (
    id        INTEGER PRIMARY KEY AUTOINCREMENT,
    item_id   TEXT    NOT NULL UNIQUE,
    item_type TEXT    NOT NULL,
    added_at  TEXT    NOT NULL
);

CREATE TABLE IF NOT EXISTS website_shortcuts (
    id       INTEGER PRIMARY KEY AUTOINCREMENT,
    name     TEXT NOT NULL,
    url      TEXT NOT NULL,
    icon_url TEXT,
    category TEXT NOT NULL DEFAULT 'General',
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS custom_commands (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    name        TEXT NOT NULL,
    description TEXT,
    command     TEXT NOT NULL,
    args        TEXT,
    created_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS workflows (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    name        TEXT NOT NULL,
    description TEXT,
    steps       TEXT NOT NULL,
    created_at  TEXT NOT NULL
);
"#;

// ── Data structures ───────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecentLaunch {
    pub id: i64,
    pub item_id: String,
    pub item_type: String,
    pub launched_at: String,
    pub launch_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebsiteShortcut {
    pub id: i64,
    pub name: String,
    pub url: String,
    pub icon_url: Option<String>,
    pub category: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomCommand {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    pub command: String,
    pub args: Option<String>,
    pub created_at: String,
}

// ── Database wrapper ──────────────────────────────────────────────────────────

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn open() -> Result<Self> {
        let path = Self::db_path();
        let conn = Connection::open(&path)
            .with_context(|| format!("Failed to open database at {:?}", path))?;

        // Performance tuning for a local single-writer DB.
        conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL;")?;
        conn.execute_batch(SCHEMA)?;

        Ok(Self { conn })
    }

    fn db_path() -> PathBuf {
        let mut path = dirs::data_local_dir().unwrap_or_else(|| PathBuf::from("."));
        path.push("QuickDeck");
        std::fs::create_dir_all(&path).ok();
        path.push("quickdeck.db");
        path
    }

    // ── Recent launches ───────────────────────────────────────────────────────

    pub fn record_launch(&self, item_id: &str, item_type: &str) -> Result<()> {
        let now = chrono::Local::now().to_rfc3339();
        self.conn.execute(
            "INSERT INTO recent_launches (item_id, item_type, launched_at, launch_count)
             VALUES (?1, ?2, ?3, 1)
             ON CONFLICT DO NOTHING",
            params![item_id, item_type, now],
        )?;
        // Update count + timestamp if already exists.
        self.conn.execute(
            "UPDATE recent_launches
             SET launch_count = launch_count + 1, launched_at = ?3
             WHERE item_id = ?1 AND item_type = ?2",
            params![item_id, item_type, now],
        )?;
        Ok(())
    }

    pub fn get_recent_launches(&self, limit: usize) -> Result<Vec<RecentLaunch>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, item_id, item_type, launched_at, launch_count
             FROM recent_launches
             ORDER BY launched_at DESC
             LIMIT ?1",
        )?;
        let items = stmt
            .query_map(params![limit as i64], |row| {
                Ok(RecentLaunch {
                    id: row.get(0)?,
                    item_id: row.get(1)?,
                    item_type: row.get(2)?,
                    launched_at: row.get(3)?,
                    launch_count: row.get(4)?,
                })
            })?
            .filter_map(|r| r.ok())
            .collect();
        Ok(items)
    }

    pub fn clear_recent(&self) -> Result<()> {
        self.conn.execute("DELETE FROM recent_launches", [])?;
        Ok(())
    }

    // ── Favourites ────────────────────────────────────────────────────────────

    pub fn add_favourite(&self, item_id: &str, item_type: &str) -> Result<()> {
        let now = chrono::Local::now().to_rfc3339();
        self.conn.execute(
            "INSERT OR IGNORE INTO favourites (item_id, item_type, added_at)
             VALUES (?1, ?2, ?3)",
            params![item_id, item_type, now],
        )?;
        Ok(())
    }

    pub fn remove_favourite(&self, item_id: &str) -> Result<()> {
        self.conn
            .execute("DELETE FROM favourites WHERE item_id = ?1", params![item_id])?;
        Ok(())
    }

    pub fn get_favourites(&self) -> Result<Vec<(String, String)>> {
        let mut stmt = self
            .conn
            .prepare("SELECT item_id, item_type FROM favourites ORDER BY added_at DESC")?;
        let items = stmt
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
            .filter_map(|r| r.ok())
            .collect();
        Ok(items)
    }

    pub fn is_favourite(&self, item_id: &str) -> bool {
        self.conn
            .query_row(
                "SELECT 1 FROM favourites WHERE item_id = ?1",
                params![item_id],
                |_| Ok(()),
            )
            .is_ok()
    }

    // ── Website shortcuts ─────────────────────────────────────────────────────

    pub fn add_website(&self, name: &str, url: &str, icon_url: Option<&str>, category: &str) -> Result<i64> {
        let now = chrono::Local::now().to_rfc3339();
        self.conn.execute(
            "INSERT INTO website_shortcuts (name, url, icon_url, category, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![name, url, icon_url, category, now],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn get_websites(&self) -> Result<Vec<WebsiteShortcut>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, url, icon_url, category, created_at
             FROM website_shortcuts
             ORDER BY category, name",
        )?;
        let items = stmt
            .query_map([], |row| {
                Ok(WebsiteShortcut {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    url: row.get(2)?,
                    icon_url: row.get(3)?,
                    category: row.get(4)?,
                    created_at: row.get(5)?,
                })
            })?
            .filter_map(|r| r.ok())
            .collect();
        Ok(items)
    }

    pub fn delete_website(&self, id: i64) -> Result<()> {
        self.conn.execute("DELETE FROM website_shortcuts WHERE id = ?1", params![id])?;
        Ok(())
    }

    // ── Custom commands ───────────────────────────────────────────────────────

    pub fn add_command(&self, name: &str, description: Option<&str>, command: &str, args: Option<&str>) -> Result<i64> {
        let now = chrono::Local::now().to_rfc3339();
        self.conn.execute(
            "INSERT INTO custom_commands (name, description, command, args, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![name, description, command, args, now],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn get_commands(&self) -> Result<Vec<CustomCommand>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, description, command, args, created_at
             FROM custom_commands ORDER BY name",
        )?;
        let items = stmt
            .query_map([], |row| {
                Ok(CustomCommand {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    description: row.get(2)?,
                    command: row.get(3)?,
                    args: row.get(4)?,
                    created_at: row.get(5)?,
                })
            })?
            .filter_map(|r| r.ok())
            .collect();
        Ok(items)
    }

    pub fn delete_command(&self, id: i64) -> Result<()> {
        self.conn.execute("DELETE FROM custom_commands WHERE id = ?1", params![id])?;
        Ok(())
    }
}
