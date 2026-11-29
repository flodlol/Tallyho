//! One module per tool. Each collector reads only what changed since the last
//! scan (byte offsets for JSONL logs, row cursors for SQLite stores) and
//! returns the new events plus the cursor updates to persist with them.

pub mod antigravity;
pub mod claude;
pub mod codex;
pub mod copilot;
pub mod opencode;

use crate::model::{Event, Limit};
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

/// Human context for a session: its first prompt / title and git branch.
#[derive(Debug, Clone, Default)]
pub struct SessionMeta {
    pub provider: &'static str,
    pub session_id: String,
    pub title: Option<String>,
    pub branch: Option<String>,
}

/// Cleans a prompt into a one-line title.
pub fn title_of(text: &str) -> Option<String> {
    let t = text.trim();
    if t.is_empty() || t.starts_with('<') || t.starts_with("Caveat:") || t.starts_with("[Request interrupted") {
        return None;
    }
    let line = t.lines().map(str::trim).find(|l| !l.is_empty())?;
    let mut out: String = line.chars().take(140).collect();
    if line.chars().count() > 140 {
        out.push('…');
    }
    Some(out)
}

#[derive(Default)]
pub struct Batch {
    pub events: Vec<Event>,
    /// (key, offset, size, state)
    pub sources: Vec<(String, i64, i64, Option<String>)>,
    /// Limits observed in local logs (used when the API is unavailable).
    pub limits: Vec<Limit>,
    /// Replace rows with the same id instead of keeping the first copy.
    pub replace: bool,
    pub notes: Vec<String>,
    pub metas: Vec<SessionMeta>,
}

impl Batch {
    pub fn merge(&mut self, other: Batch) {
        self.events.extend(other.events);
        self.sources.extend(other.sources);
        self.limits.extend(other.limits);
        self.notes.extend(other.notes);
        self.metas.extend(other.metas);
    }
}

/// Reads complete lines appended after `start`. Returns the bytes and the
/// offset just past the last newline.
pub fn read_appended(path: &Path, start: u64) -> std::io::Result<(Vec<u8>, u64)> {
    let mut f = std::fs::File::open(path)?;
    f.seek(SeekFrom::Start(start))?;
    let mut buf = Vec::new();
    f.read_to_end(&mut buf)?;
    match buf.iter().rposition(|&b| b == b'\n') {
        Some(i) => {
            buf.truncate(i + 1);
            let n = buf.len() as u64;
            Ok((buf, start + n))
        }
        None => Ok((Vec::new(), start)),
    }
}

pub fn lines(buf: &[u8]) -> impl Iterator<Item = &[u8]> {
    buf.split(|&b| b == b'\n').filter(|l| l.len() > 2)
}

pub fn i(v: &serde_json::Value, path: &[&str]) -> i64 {
    let mut cur = v;
    for p in path {
        match cur.get(p) {
            Some(x) => cur = x,
            None => return 0,
        }
    }
    cur.as_i64().or_else(|| cur.as_f64().map(|f| f as i64)).unwrap_or(0)
}

pub fn s<'a>(v: &'a serde_json::Value, path: &[&str]) -> Option<&'a str> {
    let mut cur = v;
    for p in path {
        cur = cur.get(p)?;
    }
    cur.as_str()
}

/// Gap between two log lines, used as an estimate of generation time.
/// Gaps over 10 minutes are idle time, not generation.
pub fn gap(prev: Option<i64>, ts: i64) -> Option<i64> {
    let d = ts - prev?;
    (d > 0 && d < 600_000).then_some(d)
}
