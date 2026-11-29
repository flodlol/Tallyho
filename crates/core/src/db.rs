use crate::model::{Event, Limit};
use anyhow::Result;
use rusqlite::{params, Connection, OptionalExtension};
use std::path::Path;

pub const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS events(
  device TEXT NOT NULL,
  id TEXT NOT NULL,
  provider TEXT NOT NULL,
  account TEXT NOT NULL,
  session_id TEXT,
  project TEXT,
  model TEXT,
  ts INTEGER NOT NULL,
  input INTEGER NOT NULL DEFAULT 0,
  output INTEGER NOT NULL DEFAULT 0,
  cache_read INTEGER NOT NULL DEFAULT 0,
  cache_write INTEGER NOT NULL DEFAULT 0,
  reasoning INTEGER NOT NULL DEFAULT 0,
  total INTEGER NOT NULL DEFAULT 0,
  cost REAL,
  reported_cost REAL,
  duration_ms INTEGER,
  source TEXT NOT NULL,
  PRIMARY KEY(device, id)
);
CREATE INDEX IF NOT EXISTS events_ts ON events(ts);
CREATE INDEX IF NOT EXISTS events_session ON events(provider, session_id);
CREATE TABLE IF NOT EXISTS sources(
  key TEXT PRIMARY KEY,
  offset INTEGER NOT NULL DEFAULT 0,
  size INTEGER NOT NULL DEFAULT 0,
  state TEXT
);
CREATE TABLE IF NOT EXISTS projects(cwd TEXT PRIMARY KEY, project TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS limits(
  id TEXT PRIMARY KEY,
  provider TEXT NOT NULL,
  account TEXT NOT NULL,
  key TEXT NOT NULL,
  label TEXT NOT NULL,
  used_percent REAL NOT NULL,
  resets_at INTEGER,
  detail TEXT,
  fetched_at INTEGER NOT NULL,
  error TEXT
);
CREATE TABLE IF NOT EXISTS devices(id TEXT PRIMARY KEY, name TEXT NOT NULL, synced_at INTEGER);
CREATE TABLE IF NOT EXISTS session_meta(
  provider TEXT NOT NULL,
  session_id TEXT NOT NULL,
  title TEXT,
  branch TEXT,
  PRIMARY KEY(provider, session_id)
);
CREATE TABLE IF NOT EXISTS session_accounts(session_id TEXT PRIMARY KEY, account TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS peers(
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  key BLOB NOT NULL,
  addr TEXT,
  cursor INTEGER NOT NULL DEFAULT 0,
  last_sync INTEGER
);
CREATE TABLE IF NOT EXISTS kv(key TEXT PRIMARY KEY, value TEXT);
"#;

pub fn open(path: &Path) -> Result<Connection> {
    let conn = Connection::open(path)?;
    conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL; PRAGMA busy_timeout=5000;")?;
    conn.execute_batch(SCHEMA)?;
    Ok(conn)
}

pub struct SourceState {
    pub offset: i64,
    pub size: i64,
    pub state: Option<String>,
}

pub fn get_source(conn: &Connection, key: &str) -> Result<Option<SourceState>> {
    Ok(conn
        .query_row(
            "SELECT offset,size,state FROM sources WHERE key=?1",
            [key],
            |r| Ok(SourceState { offset: r.get(0)?, size: r.get(1)?, state: r.get(2)? }),
        )
        .optional()?)
}

pub fn set_source(conn: &Connection, key: &str, offset: i64, size: i64, state: Option<&str>) -> Result<()> {
    conn.execute(
        "INSERT INTO sources(key,offset,size,state) VALUES(?1,?2,?3,?4)
         ON CONFLICT(key) DO UPDATE SET offset=?2,size=?3,state=?4",
        params![key, offset, size, state],
    )?;
    Ok(())
}

pub fn kv_get(conn: &Connection, key: &str) -> Option<String> {
    conn.query_row("SELECT value FROM kv WHERE key=?1", [key], |r| r.get(0))
        .optional()
        .ok()
        .flatten()
}

pub fn kv_set(conn: &Connection, key: &str, value: &str) -> Result<()> {
    conn.execute(
        "INSERT INTO kv(key,value) VALUES(?1,?2) ON CONFLICT(key) DO UPDATE SET value=?2",
        params![key, value],
    )?;
    Ok(())
}

/// Inserts events, replacing earlier copies with the same id (tools such as
/// opencode fill in token counts after a message was first written).
pub fn upsert_events(
    conn: &mut Connection,
    device: &str,
    events: &[Event],
    resolve_project: &mut dyn FnMut(&Connection, &Event) -> Option<String>,
    price: &dyn Fn(&Event) -> Option<f64>,
) -> Result<usize> {
    if events.is_empty() {
        return Ok(0);
    }
    let tx = conn.transaction()?;
    {
        let mut st = tx.prepare_cached(
            "INSERT OR REPLACE INTO events(device,id,provider,account,session_id,project,model,ts,
              input,output,cache_read,cache_write,reasoning,total,cost,reported_cost,duration_ms,source)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18)",
        )?;
        for e in events {
            let project = resolve_project(&tx, e);
            let cost = price(e).or(e.reported_cost);
            st.execute(params![
                device,
                e.id,
                e.provider,
                e.account,
                e.session_id,
                project,
                e.model,
                e.ts,
                e.input,
                e.output,
                e.cache_read,
                e.cache_write,
                e.reasoning,
                e.total(),
                cost,
                e.reported_cost,
                e.duration_ms,
                e.source
            ])?;
        }
    }
    tx.commit()?;
    Ok(events.len())
}

/// First title wins (it is the opening prompt); branch keeps the latest.
pub fn upsert_metas(conn: &mut Connection, metas: &[crate::collectors::SessionMeta]) -> Result<()> {
    if metas.is_empty() {
        return Ok(());
    }
    let tx = conn.transaction()?;
    {
        let mut st = tx.prepare_cached(
            "INSERT INTO session_meta(provider, session_id, title, branch) VALUES(?1,?2,?3,?4)
             ON CONFLICT(provider, session_id) DO UPDATE SET
               title = COALESCE(session_meta.title, excluded.title),
               branch = COALESCE(excluded.branch, session_meta.branch)",
        )?;
        for m in metas {
            st.execute(params![m.provider, m.session_id, m.title, m.branch])?;
        }
    }
    tx.commit()?;
    Ok(())
}

pub fn save_limits(conn: &Connection, limits: &[Limit]) -> Result<()> {
    for l in limits {
        // Keep the last good value when a fetch fails.
        if l.error.is_some() {
            let updated = conn.execute(
                "UPDATE limits SET error=?2 WHERE id=?1",
                params![l.id(), l.error],
            )?;
            if updated > 0 {
                continue;
            }
        }
        conn.execute(
            "INSERT OR REPLACE INTO limits(id,provider,account,key,label,used_percent,resets_at,detail,fetched_at,error)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
            params![
                l.id(),
                l.provider,
                l.account,
                l.key,
                l.label,
                l.used_percent,
                l.resets_at,
                l.detail,
                l.fetched_at,
                l.error
            ],
        )?;
    }
    Ok(())
}

/// Merges limits seen by another device: newer readings win. Lets an account
/// that only lives on another computer show its limits here too.
pub fn merge_limits(conn: &Connection, rows: &[Limit]) -> Result<usize> {
    let mut n = 0;
    for l in rows.iter().filter(|l| l.key != "_status" && l.error.is_none()) {
        n += conn.execute(
            "INSERT INTO limits(id,provider,account,key,label,used_percent,resets_at,detail,fetched_at,error)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,NULL)
             ON CONFLICT(id) DO UPDATE SET used_percent=?6, resets_at=?7, detail=?8, fetched_at=?9, label=?5
             WHERE excluded.fetched_at > limits.fetched_at",
            params![l.id(), l.provider, l.account, l.key, l.label, l.used_percent, l.resets_at, l.detail, l.fetched_at],
        )?;
    }
    Ok(n)
}

pub fn load_limits(conn: &Connection) -> Result<Vec<Limit>> {
    let mut st = conn.prepare(
        "SELECT provider,account,key,label,used_percent,resets_at,detail,fetched_at,error FROM limits
         ORDER BY provider,account,key",
    )?;
    let rows = st.query_map([], |r| {
        Ok(Limit {
            provider: r.get(0)?,
            account: r.get(1)?,
            key: r.get(2)?,
            label: r.get(3)?,
            used_percent: r.get(4)?,
            resets_at: r.get(5)?,
            detail: r.get(6)?,
            fetched_at: r.get(7)?,
            error: r.get(8)?,
        })
    })?;
    Ok(rows.filter_map(|r| r.ok()).collect())
}
