//! Multi-device sync through a folder the user already syncs (OneDrive,
//! iCloud Drive, Dropbox, Syncthing). Each device writes only its own file,
//! `devices/<device-id>.db`, so there are never write conflicts; every device
//! reads the others' files and merges them, keeping the device column so the
//! dashboard can show per-device and combined totals.

use crate::db;
use crate::model::now_ms;
use anyhow::Result;
use rusqlite::{params, Connection, OpenFlags};
use std::path::Path;

const COLS: &str = "device,id,provider,account,session_id,project,model,ts,input,output,cache_read,
                    cache_write,reasoning,total,cost,reported_cost,duration_ms,source";

pub fn run(conn: &mut Connection, sync_dir: &Path, device_id: &str, device_name: &str) -> Result<Vec<String>> {
    let dir = sync_dir.join("token-tracker").join("devices");
    std::fs::create_dir_all(&dir)?;
    let mut notes = Vec::new();
    export(conn, &dir, device_id, device_name)?;
    for entry in std::fs::read_dir(&dir)?.flatten() {
        let path = entry.path();
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()).map(String::from) else { continue };
        if path.extension().and_then(|e| e.to_str()) != Some("db") || stem == device_id {
            continue;
        }
        let mtime = entry
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0);
        let key = format!("sync:{stem}");
        if db::kv_get(conn, &key).and_then(|v| v.parse::<i64>().ok()) == Some(mtime) {
            continue;
        }
        match import(conn, &path, &stem) {
            Ok(n) => {
                notes.push(format!("imported {n} events from {stem}"));
                db::kv_set(conn, &key, &mtime.to_string())?;
            }
            Err(e) => notes.push(format!("sync {stem}: {e}")),
        }
    }
    Ok(notes)
}

fn export(conn: &Connection, dir: &Path, device_id: &str, device_name: &str) -> Result<()> {
    // Skip when nothing changed since the last export.
    let sig: String = conn.query_row(
        "SELECT COUNT(*) || ':' || COALESCE(MAX(ts),0) || ':' || COALESCE(SUM(total),0) FROM events WHERE device=?1",
        [device_id],
        |r| r.get(0),
    )?;
    let target = dir.join(format!("{device_id}.db"));
    if target.exists() && db::kv_get(conn, "sync:export-sig").as_deref() == Some(&sig) {
        return Ok(());
    }
    let tmp = std::env::temp_dir().join(format!("tt-export-{device_id}.db"));
    let _ = std::fs::remove_file(&tmp);
    {
        let out = Connection::open(&tmp)?;
        out.execute_batch(db::SCHEMA)?;
        out.execute(
            "INSERT INTO devices(id,name,synced_at) VALUES(?1,?2,?3)",
            params![device_id, device_name, now_ms()],
        )?;
    }
    conn.execute("ATTACH DATABASE ?1 AS ex", [tmp.to_string_lossy()])?;
    let r = conn
        .execute(
            &format!("INSERT INTO ex.events({COLS}) SELECT {COLS} FROM main.events WHERE device=?1"),
            [device_id],
        )
        .and_then(|_| {
            conn.execute("INSERT OR REPLACE INTO ex.limits SELECT * FROM main.limits WHERE key != '_status' AND error IS NULL", [])?;
            conn.execute(
                "INSERT OR IGNORE INTO ex.session_meta SELECT m.* FROM main.session_meta m
                 WHERE EXISTS(SELECT 1 FROM main.events e WHERE e.device=?1 AND e.provider=m.provider AND e.session_id=m.session_id)",
                [device_id],
            )
        });
    conn.execute("DETACH DATABASE ex", [])?;
    r?;
    // Copy then rename so other machines never read a half-written file.
    let partial = dir.join(format!("{device_id}.db.partial"));
    std::fs::copy(&tmp, &partial)?;
    std::fs::rename(&partial, &target)?;
    let _ = std::fs::remove_file(&tmp);
    db::kv_set(conn, "sync:export-sig", &sig)?;
    Ok(())
}

fn import(conn: &mut Connection, path: &Path, device_id: &str) -> Result<usize> {
    let src = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let name: String = src
        .query_row("SELECT name FROM devices LIMIT 1", [], |r| r.get(0))
        .unwrap_or_else(|_| device_id.to_string());
    let tx = conn.transaction()?;
    tx.execute("DELETE FROM events WHERE device=?1", [device_id])?;
    let mut n = 0;
    {
        let mut ins = tx.prepare(&format!(
            "INSERT OR REPLACE INTO events({COLS}) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18)"
        ))?;
        let mut st = src.prepare(&format!("SELECT {COLS} FROM events WHERE device=?1"))?;
        let mut rows = st.query([device_id])?;
        while let Some(r) = rows.next()? {
            let vals: Vec<rusqlite::types::Value> = (0..18).map(|i| r.get(i)).collect::<Result<_, _>>()?;
            ins.execute(rusqlite::params_from_iter(vals))?;
            n += 1;
        }
    }
    if let Ok(mut st) = src.prepare("SELECT provider, session_id, title, branch FROM session_meta") {
        let rows: Vec<(String, String, Option<String>, Option<String>)> = st
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
            .filter_map(|r| r.ok())
            .collect();
        for (p, s, t, b) in rows {
            tx.execute(
                "INSERT OR IGNORE INTO session_meta(provider, session_id, title, branch) VALUES(?1,?2,?3,?4)",
                params![p, s, t, b],
            )?;
        }
    }
    if let Ok(limits) = db::load_limits(&src) {
        db::merge_limits(&tx, &limits)?;
    }
    tx.execute(
        "INSERT OR REPLACE INTO devices(id,name,synced_at) VALUES(?1,?2,?3)",
        params![device_id, name, now_ms()],
    )?;
    tx.commit()?;
    Ok(n)
}
