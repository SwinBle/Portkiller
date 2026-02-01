use chrono::Local;
use rusqlite::{params, Connection, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: i64,
    pub pid: u32,
    pub process_name: String,
    pub port: u16,
    pub action: String,
    pub timestamp: String,
}

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn new<P: AsRef<Path>>(path: P) -> Result<Self> {
        let conn = Connection::open(path)?;

        // Initialize tables
        conn.execute(
            "CREATE TABLE IF NOT EXISTS history (
                id INTEGER PRIMARY KEY,
                pid INTEGER NOT NULL,
                process_name TEXT NOT NULL,
                port INTEGER NOT NULL,
                action TEXT NOT NULL,
                timestamp TEXT NOT NULL
            )",
            [],
        )?;

        conn.execute(
            "CREATE TABLE IF NOT EXISTS whitelist (
                port INTEGER PRIMARY KEY,
                added_at TEXT NOT NULL
            )",
            [],
        )?;

        Ok(Self { conn })
    }

    pub fn log_kill(&self, pid: u32, process_name: &str, port: u16) -> Result<()> {
        let now = Local::now().to_rfc3339();
        self.conn.execute(
            "INSERT INTO history (pid, process_name, port, action, timestamp) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![pid, process_name, port, "KILL", now],
        )?;
        Ok(())
    }

    pub fn get_history(&self, limit: u32) -> Result<Vec<HistoryEntry>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, pid, process_name, port, action, timestamp FROM history ORDER BY id DESC LIMIT ?"
        )?;

        let rows = stmt.query_map(params![limit], |row| {
            Ok(HistoryEntry {
                id: row.get(0)?,
                pid: row.get(1)?,
                process_name: row.get(2)?,
                port: row.get(3)?,
                action: row.get(4)?,
                timestamp: row.get(5)?,
            })
        })?;

        let mut history = Vec::new();
        for row in rows {
            history.push(row?);
        }

        Ok(history)
    }

    pub fn add_whitelist(&self, port: u16) -> Result<()> {
        let now = Local::now().to_rfc3339();
        self.conn.execute(
            "INSERT OR IGNORE INTO whitelist (port, added_at) VALUES (?1, ?2)",
            params![port, now],
        )?;
        Ok(())
    }

    pub fn remove_whitelist(&self, port: u16) -> Result<()> {
        self.conn
            .execute("DELETE FROM whitelist WHERE port = ?1", params![port])?;
        Ok(())
    }

    pub fn get_whitelist(&self) -> Result<Vec<u16>> {
        let mut stmt = self.conn.prepare("SELECT port FROM whitelist")?;
        let rows = stmt.query_map([], |row| row.get(0))?;

        let mut ports = Vec::new();
        for row in rows {
            ports.push(row?);
        }
        Ok(ports)
    }
}
