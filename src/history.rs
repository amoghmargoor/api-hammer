use anyhow::{Context, Result};
use rusqlite::{params, Connection};
use std::path::Path;
use chrono::{DateTime, Utc};
use crate::models::HistoryEntry;

const DB_PATH: &str = "history.db";

pub fn init_db() -> Result<()> {
    let conn = Connection::open(DB_PATH)?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS request_history (
            id INTEGER PRIMARY KEY,
            timestamp TEXT NOT NULL,
            method TEXT NOT NULL,
            url TEXT NOT NULL,
            status INTEGER NOT NULL,
            time_ms INTEGER NOT NULL,
            request_body TEXT,
            response_body TEXT
        )",
        [],
    )?;

    Ok(())
}

pub fn save_request(
    method: &str,
    url: &str,
    status: u16,
    time_ms: u128,
    request_body: Option<&str>,
    response_body: Option<&str>,
) -> Result<()> {
    let conn = Connection::open(DB_PATH)?;
    let timestamp = Utc::now().to_rfc3339();

    conn.execute(
        "INSERT INTO request_history (timestamp, method, url, status, time_ms, request_body, response_body)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            timestamp,
            method,
            url,
            status as i32,
            time_ms as i64,
            request_body,
            response_body
        ],
    )?;

    Ok(())
}

pub fn get_history(limit: usize) -> Result<Vec<HistoryEntry>> {
    let conn = Connection::open(DB_PATH)?;
    let mut stmt = conn.prepare(
        "SELECT id, timestamp, method, url, status, time_ms, request_body, response_body
         FROM request_history
         ORDER BY id DESC
         LIMIT ?1"
    )?;

    let history_iter = stmt.query_map(params![limit], |row| {
        let timestamp_str: String = row.get(1)?;
        let timestamp = DateTime::parse_from_rfc3339(&timestamp_str)
            .map(|dt| dt.with_timezone(&Utc))
            .unwrap_or_else(|_| Utc::now());

        Ok(HistoryEntry {
            id: row.get(0)?,
            timestamp,
            method: row.get(2)?,
            url: row.get(3)?,
            status: row.get::<_, i32>(4)? as u16,
            time_ms: row.get::<_, i64>(5)? as u128,
            request_body: row.get(6)?,
            response_body: row.get(7)?,
        })
    })?;

    let mut entries = Vec::new();
    for entry in history_iter {
        entries.push(entry?);
    }

    Ok(entries)
}

pub fn clear_history() -> Result<()> {
    let conn = Connection::open(DB_PATH)?;
    conn.execute("DELETE FROM request_history", [])?;
    Ok(())
}

pub fn get_history_stats() -> Result<(usize, usize)> {
    let conn = Connection::open(DB_PATH)?;

    let total_requests: i32 = conn.query_row(
        "SELECT COUNT(*) FROM request_history",
        [],
        |row| row.get(0),
    )?;

    let unique_urls: i32 = conn.query_row(
        "SELECT COUNT(DISTINCT url) FROM request_history",
        [],
        |row| row.get(0),
    )?;

    Ok((total_requests as usize, unique_urls as usize))
}