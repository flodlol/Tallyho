//! Read-side queries for the dashboard, tray and widgets.

use anyhow::Result;
use rusqlite::types::Value as Sql;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Filter {
    /// Free-text search over session titles, projects and models (sessions only).
    #[serde(default)]
    pub search: Option<String>,
    pub device: Option<String>,
    pub provider: Option<String>,
    pub account: Option<String>,
    pub project: Option<String>,
    pub from: Option<i64>,
    pub to: Option<i64>,
}

impl Filter {
    fn sql(&self) -> (String, Vec<Sql>) {
        let mut w = vec!["1=1".to_string()];
        let mut p: Vec<Sql> = vec![];
        let mut add = |col: &str, v: &Option<String>| {
            if let Some(v) = v.as_ref().filter(|v| !v.is_empty()) {
                p.push(Sql::Text(v.clone()));
                w.push(format!("{col} = ?{}", p.len()));
            }
        };
        add("device", &self.device);
        add("provider", &self.provider);
        add("account", &self.account);
        add("project", &self.project);
        if let Some(f) = self.from {
            p.push(Sql::Integer(f));
            w.push(format!("ts >= ?{}", p.len()));
        }
        if let Some(t) = self.to {
            p.push(Sql::Integer(t));
            w.push(format!("ts < ?{}", p.len()));
        }
        (w.join(" AND "), p)
    }
}

#[derive(Debug, Default, Serialize)]
pub struct Totals {
    pub tokens: i64,
    pub input: i64,
    pub output: i64,
    pub cache_read: i64,
    pub cache_write: i64,
    pub cost: f64,
    pub messages: i64,
    pub sessions: i64,
}

pub fn totals(c: &Connection, f: &Filter) -> Result<Totals> {
    let (w, p) = f.sql();
    let q = format!(
        "SELECT COALESCE(SUM(total),0), COALESCE(SUM(input),0), COALESCE(SUM(output),0),
                COALESCE(SUM(cache_read),0), COALESCE(SUM(cache_write),0), COALESCE(SUM(cost),0),
                COUNT(*), COUNT(DISTINCT provider || ':' || session_id)
         FROM events WHERE {w}"
    );
    Ok(c.query_row(&q, rusqlite::params_from_iter(p), |r| {
        Ok(Totals {
            tokens: r.get(0)?,
            input: r.get(1)?,
            output: r.get(2)?,
            cache_read: r.get(3)?,
            cache_write: r.get(4)?,
            cost: r.get(5)?,
            messages: r.get(6)?,
            sessions: r.get(7)?,
        })
    })?)
}

#[derive(Debug, Serialize)]
pub struct Point {
    pub bucket: String,
    pub key: String,
    pub tokens: i64,
    pub cost: f64,
}

fn bucket_expr(bucket: &str) -> &'static str {
    match bucket {
        "hour" => "strftime('%Y-%m-%d %H:00', ts/1000, 'unixepoch', 'localtime')",
        "week" => "date(ts/1000, 'unixepoch', 'localtime', 'weekday 0', '-6 days')",
        "month" => "strftime('%Y-%m', ts/1000, 'unixepoch', 'localtime')",
        _ => "date(ts/1000, 'unixepoch', 'localtime')",
    }
}

/// Token series grouped by time bucket and by `group` (provider, account,
/// device, model or project).
pub fn series(c: &Connection, f: &Filter, bucket: &str, group: &str) -> Result<Vec<Point>> {
    let g = match group {
        "account" => "provider || ':' || account",
        "device" => "device",
        "model" => "COALESCE(model,'?')",
        "project" => "COALESCE(project,'?')",
        _ => "provider",
    };
    let (w, p) = f.sql();
    let q = format!(
        "SELECT {b} AS bk, {g} AS k, SUM(total), COALESCE(SUM(cost),0) FROM events WHERE {w}
         GROUP BY bk, k ORDER BY bk",
        b = bucket_expr(bucket)
    );
    let mut st = c.prepare(&q)?;
    let rows = st.query_map(rusqlite::params_from_iter(p), |r| {
        Ok(Point { bucket: r.get(0)?, key: r.get(1)?, tokens: r.get(2)?, cost: r.get(3)? })
    })?;
    Ok(rows.filter_map(|r| r.ok()).collect())
}

#[derive(Debug, Serialize)]
pub struct HeatCell {
    pub date: String,
    pub tokens: i64,
    pub messages: i64,
}

pub fn heatmap_days(c: &Connection, f: &Filter) -> Result<Vec<HeatCell>> {
    let (w, p) = f.sql();
    let q = format!(
        "SELECT date(ts/1000,'unixepoch','localtime') d, SUM(total), COUNT(*) FROM events WHERE {w}
         GROUP BY d ORDER BY d"
    );
    let mut st = c.prepare(&q)?;
    let rows = st.query_map(rusqlite::params_from_iter(p), |r| {
        Ok(HeatCell { date: r.get(0)?, tokens: r.get(1)?, messages: r.get(2)? })
    })?;
    Ok(rows.filter_map(|r| r.ok()).collect())
}

/// 7x24 matrix (weekday 0=Monday) of tokens by local hour.
pub fn heatmap_hours(c: &Connection, f: &Filter) -> Result<Vec<Vec<i64>>> {
    let (w, p) = f.sql();
    let q = format!(
        "SELECT (CAST(strftime('%w', ts/1000,'unixepoch','localtime') AS INTEGER)+6)%7,
                CAST(strftime('%H', ts/1000,'unixepoch','localtime') AS INTEGER), SUM(total)
         FROM events WHERE {w} AND source NOT LIKE '%stats-cache' GROUP BY 1,2"
    );
    let mut m = vec![vec![0i64; 24]; 7];
    let mut st = c.prepare(&q)?;
    let rows = st.query_map(rusqlite::params_from_iter(p), |r| {
        Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?, r.get::<_, i64>(2)?))
    })?;
    for (d, h, t) in rows.flatten() {
        if (0..7).contains(&d) && (0..24).contains(&h) {
            m[d as usize][h as usize] += t;
        }
    }
    Ok(m)
}

#[derive(Debug, Serialize)]
pub struct Session {
    pub title: Option<String>,
    pub branch: Option<String>,
    pub models: Option<String>,
    pub provider: String,
    pub account: String,
    pub device: String,
    pub session_id: String,
    pub project: Option<String>,
    pub model: Option<String>,
    pub start: i64,
    pub end: i64,
    pub messages: i64,
    pub input: i64,
    pub output: i64,
    pub cache_read: i64,
    pub cache_write: i64,
    pub tokens: i64,
    pub cost: f64,
    /// Summed generation time (measured or estimated from log gaps).
    pub gen_ms: i64,
    /// Output tokens per second of generation time.
    pub tok_per_s: Option<f64>,
    /// Average tokens per minute of wall-clock session time.
    pub tok_per_min: Option<f64>,
}

pub fn sessions(c: &Connection, f: &Filter, limit: i64) -> Result<Vec<Session>> {
    let (w, mut p) = f.sql();
    let mut having = String::new();
    if let Some(q) = f.search.as_ref().filter(|q| !q.trim().is_empty()) {
        p.push(Sql::Text(format!("%{}%", q.trim())));
        let i = p.len();
        having = format!(
            "HAVING COALESCE(m.title,'') LIKE ?{i} OR COALESCE(MAX(e.project),'') LIKE ?{i}
               OR GROUP_CONCAT(DISTINCT e.model) LIKE ?{i} OR COALESCE(m.branch,'') LIKE ?{i}"
        );
    }
    p.push(Sql::Integer(limit));
    let q = format!(
        "SELECT e.provider, e.account, e.device, e.session_id, MAX(e.project), MAX(e.model), MIN(e.ts), MAX(e.ts), COUNT(*),
                SUM(e.input), SUM(e.output), SUM(e.cache_read), SUM(e.cache_write), SUM(e.total), COALESCE(SUM(e.cost),0),
                COALESCE(SUM(e.duration_ms),0), m.title, m.branch, GROUP_CONCAT(DISTINCT e.model)
         FROM (SELECT * FROM events WHERE {w} AND session_id IS NOT NULL) e
         LEFT JOIN session_meta m ON m.provider = e.provider AND m.session_id = e.session_id
         GROUP BY e.provider, e.account, e.device, e.session_id {having}
         ORDER BY MAX(e.ts) DESC LIMIT ?{}",
        p.len()
    );
    let mut st = c.prepare(&q)?;
    let rows = st.query_map(rusqlite::params_from_iter(p), |r| {
        let output: i64 = r.get(10)?;
        let gen_ms: i64 = r.get(15)?;
        let start: i64 = r.get(6)?;
        let end: i64 = r.get(7)?;
        let tokens: i64 = r.get(13)?;
        Ok(Session {
            title: r.get(16)?,
            branch: r.get(17)?,
            models: r.get(18)?,
            provider: r.get(0)?,
            account: r.get(1)?,
            device: r.get(2)?,
            session_id: r.get(3)?,
            project: r.get(4)?,
            model: r.get(5)?,
            start,
            end,
            messages: r.get(8)?,
            input: r.get(9)?,
            output,
            cache_read: r.get(11)?,
            cache_write: r.get(12)?,
            tokens,
            cost: r.get(14)?,
            gen_ms,
            tok_per_s: (gen_ms > 1000).then(|| output as f64 / (gen_ms as f64 / 1000.0)),
            tok_per_min: (end - start > 60_000).then(|| tokens as f64 / ((end - start) as f64 / 60_000.0)),
        })
    })?;
    Ok(rows.filter_map(|r| r.ok()).collect())
}

#[derive(Debug, Serialize)]
pub struct Call {
    pub ts: i64,
    pub model: Option<String>,
    pub input: i64,
    pub output: i64,
    pub cache_read: i64,
    pub cache_write: i64,
    pub total: i64,
    pub cost: Option<f64>,
    pub duration_ms: Option<i64>,
}

/// Every model call in one session, oldest first.
pub fn session_calls(c: &Connection, provider: &str, device: &str, session_id: &str) -> Result<Vec<Call>> {
    let mut st = c.prepare(
        "SELECT ts, model, input, output, cache_read, cache_write, total, cost, duration_ms FROM events
         WHERE provider=?1 AND device=?2 AND session_id=?3 ORDER BY ts",
    )?;
    let rows = st.query_map([provider, device, session_id], |r| {
        Ok(Call {
            ts: r.get(0)?,
            model: r.get(1)?,
            input: r.get(2)?,
            output: r.get(3)?,
            cache_read: r.get(4)?,
            cache_write: r.get(5)?,
            total: r.get(6)?,
            cost: r.get(7)?,
            duration_ms: r.get(8)?,
        })
    })?;
    Ok(rows.filter_map(|r| r.ok()).collect())
}

#[derive(Debug, Serialize)]
pub struct Group {
    pub key: String,
    pub tokens: i64,
    pub output: i64,
    pub cost: f64,
    pub messages: i64,
    pub sessions: i64,
    pub last: i64,
    pub providers: String,
}

/// Breakdown by "project", "model", "account", "device" or "provider".
pub fn breakdown(c: &Connection, f: &Filter, by: &str) -> Result<Vec<Group>> {
    let g = match by {
        "project" => "COALESCE(project, CASE WHEN source LIKE '%stats-cache' THEN '(history: daily totals only)' ELSE '(no folder)' END)",
        "model" => "COALESCE(model,'(unknown)')",
        "account" => "provider || ':' || account",
        "device" => "device",
        _ => "provider",
    };
    let (w, p) = f.sql();
    let q = format!(
        "SELECT {g} k, SUM(total), SUM(output), COALESCE(SUM(cost),0), COUNT(*),
                COUNT(DISTINCT provider||':'||session_id), MAX(ts), GROUP_CONCAT(DISTINCT provider)
         FROM events WHERE {w} GROUP BY k ORDER BY 2 DESC"
    );
    let mut st = c.prepare(&q)?;
    let rows = st.query_map(rusqlite::params_from_iter(p), |r| {
        Ok(Group {
            key: r.get(0)?,
            tokens: r.get(1)?,
            output: r.get(2)?,
            cost: r.get(3)?,
            messages: r.get(4)?,
            sessions: r.get(5)?,
            last: r.get(6)?,
            providers: r.get::<_, Option<String>>(7)?.unwrap_or_default(),
        })
    })?;
    Ok(rows.filter_map(|r| r.ok()).collect())
}

#[derive(Debug, Serialize)]
pub struct Device {
    pub id: String,
    pub name: String,
    pub synced_at: Option<i64>,
}

pub fn devices(c: &Connection) -> Result<Vec<Device>> {
    let mut st = c.prepare(
        "SELECT DISTINCT e.device, COALESCE(d.name, e.device), d.synced_at FROM events e
         LEFT JOIN devices d ON d.id = e.device",
    )?;
    let rows = st.query_map([], |r| Ok(Device { id: r.get(0)?, name: r.get(1)?, synced_at: r.get(2)? }))?;
    Ok(rows.filter_map(|r| r.ok()).collect())
}

/// Local-time period starts in epoch ms.
pub fn period_start(period: &str) -> Option<i64> {
    use chrono::{Datelike, Duration, Local, TimeZone};
    let now = Local::now();
    let today = now.date_naive();
    let d = match period {
        "today" => today,
        "week" => today - Duration::days(today.weekday().num_days_from_monday() as i64),
        "month" => today.with_day(1)?,
        "year" => today.with_ordinal(1)?,
        "7d" => today - Duration::days(6),
        "30d" => today - Duration::days(29),
        _ => return None,
    };
    Local
        .from_local_datetime(&d.and_hms_opt(0, 0, 0)?)
        .earliest()
        .map(|t| t.timestamp_millis())
}
