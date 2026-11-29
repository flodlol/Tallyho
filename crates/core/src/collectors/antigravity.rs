//! Gemini via Antigravity (CLI / IDE): one SQLite database per conversation
//! under `~/.gemini/antigravity*/conversations/*.db`. Usage lives in protobuf
//! blobs in `gen_metadata` (and `steps`). Field numbers follow ccusage's
//! Antigravity adapter (MIT, ryoppippi/ccusage).

use super::{title_of, Batch, SessionMeta};
use crate::db;
use crate::model::Event;
use crate::paths;
use rusqlite::{Connection, OpenFlags};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

pub fn roots() -> Vec<(String, PathBuf)> {
    let home = paths::home();
    let mut v = Vec::new();
    for name in ["antigravity-cli", "antigravity", "antigravity-ide", "antigravity-backup", "antigravity-acp"] {
        v.push((name.to_string(), home.join(".gemini").join(name).join("conversations")));
    }
    v.push(("antigravity".into(), home.join(".config/antigravity/conversations")));
    v.into_iter().filter(|(_, p)| p.is_dir()).collect()
}

pub fn collect(conn: &Connection) -> Batch {
    let mut b = Batch { replace: true, ..Default::default() };
    for (variant, dir) in roots() {
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        for e in rd.flatten() {
            let path = e.path();
            if path.extension().and_then(|x| x.to_str()) != Some("db") {
                continue;
            }
            // A conversation changes when its db or WAL changes.
            let stamp = |p: &Path| {
                std::fs::metadata(p)
                    .ok()
                    .map(|m| m.len() as i64 ^ m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_millis() as i64).unwrap_or(0))
                    .unwrap_or(0)
            };
            let sig = stamp(&path) ^ stamp(&path.with_extension("db-wal")).rotate_left(7);
            let key = format!("antigravity:{}", path.display());
            if db::get_source(conn, &key).ok().flatten().map(|s| s.size) == Some(sig) {
                continue;
            }
            let session = path.file_stem().and_then(|s| s.to_str()).unwrap_or("unknown").to_string();
            match parse_db(&path, &session, &variant) {
                Ok(evs) => b.events.extend(evs),
                Err(err) => b.notes.push(format!("antigravity {}: {err}", path.display())),
            }
            b.sources.push((key, 0, sig, None));
        }
        // Titles from the CLI's summary index, when present.
        let summaries = dir.parent().map(|p| p.join("conversation_summaries.db"));
        if let Some(sdb) = summaries.filter(|p| p.exists()) {
            if let Ok(c) = Connection::open_with_flags(&sdb, OpenFlags::SQLITE_OPEN_READ_ONLY) {
                if let Ok(mut st) = c.prepare("SELECT conversation_id, title, preview FROM conversation_summaries") {
                    if let Ok(rows) = st.query_map([], |r| {
                        Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?, r.get::<_, Option<String>>(2)?))
                    }) {
                        for (id, title, preview) in rows.flatten() {
                            let t = title.filter(|t| !t.trim().is_empty()).or(preview);
                            b.metas.push(SessionMeta { provider: "gemini", session_id: id, title: t.as_deref().and_then(title_of), branch: None });
                        }
                    }
                }
            }
        }
    }
    b
}

#[derive(Default, Clone)]
struct Usage {
    input: i64,
    output: i64,
    cache_write: i64,
    cache_read: i64,
    reasoning: i64,
    ids: Vec<String>,
}

fn parse_db(path: &Path, session: &str, variant: &str) -> anyhow::Result<Vec<Event>> {
    let c = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let _ = c.busy_timeout(std::time::Duration::from_secs(2));
    let has = |t: &str| -> bool {
        c.query_row("SELECT 1 FROM sqlite_master WHERE type='table' AND name=?1", [t], |_| Ok(())).is_ok()
    };
    let fallback_ts: i64 = if has("trajectory_metadata_blob") {
        c.query_row("SELECT data FROM trajectory_metadata_blob LIMIT 1", [], |r| r.get::<_, Vec<u8>>(0))
            .ok()
            .and_then(|blob| field_bytes(&decode(&blob)?, 2).and_then(timestamp))
    } else {
        None
    }
    .unwrap_or_else(|| {
        std::fs::metadata(path)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0)
    });

    let mut out = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut last_model: Option<String> = None;
    let push = |idx: i64, kind: &str, u: Usage, model: Option<String>, ts: Option<i64>, seen: &mut HashSet<String>, out: &mut Vec<Event>| {
        if u.input + u.output + u.cache_read + u.cache_write == 0 {
            return;
        }
        if u.ids.iter().any(|id| seen.contains(id)) {
            return;
        }
        seen.extend(u.ids.iter().cloned());
        let id = u.ids.first().cloned().unwrap_or_else(|| format!("{kind}:{idx}"));
        out.push(Event {
            id: format!("ag:{session}:{id}"),
            provider: "gemini".into(),
            account: variant.to_string(),
            session_id: Some(session.to_string()),
            cwd: None,
            project: None,
            model: Some(model.unwrap_or_else(|| "gemini".into())),
            ts: ts.unwrap_or(fallback_ts),
            input: u.input,
            output: u.output,
            cache_read: u.cache_read,
            cache_write: u.cache_write,
            reasoning: u.reasoning,
            total_override: None,
            reported_cost: None,
            duration_ms: None,
            source: "antigravity-db",
        });
    };

    if has("gen_metadata") {
        let mut st = c.prepare("SELECT idx, data FROM gen_metadata ORDER BY idx")?;
        let rows: Vec<(i64, Vec<u8>)> = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.filter_map(|r| r.ok()).collect();
        for (idx, blob) in rows {
            let Some(root) = decode(&blob) else { continue };
            let Some(chat) = field_bytes(&root, 1).and_then(decode) else { continue };
            let model = [19, 21].iter().find_map(|f| field_text(&chat, *f)).map(normalize_model);
            if model.is_some() {
                last_model = model.clone();
            }
            let ts = field_bytes(&chat, 9).and_then(decode).and_then(|g| field_bytes(&g, 4).and_then(timestamp));
            if let Some(u) = field_bytes(&chat, 4).and_then(usage) {
                push(idx, "gen", u, model.or_else(|| last_model.clone()), ts, &mut seen, &mut out);
            }
        }
    }
    if has("steps") {
        let mut st = c.prepare("SELECT idx, metadata FROM steps WHERE metadata IS NOT NULL ORDER BY idx")?;
        let rows: Vec<(i64, Vec<u8>)> = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.filter_map(|r| r.ok()).collect();
        for (idx, blob) in rows {
            let Some(f) = decode(&blob) else { continue };
            let Some(u) = field_bytes(&f, 9).and_then(usage) else { continue };
            // Steps without message ids can't be matched against gen_metadata; skip to avoid double counting.
            if u.ids.is_empty() {
                continue;
            }
            let model = field_bytes(&f, 24)
                .and_then(decode)
                .and_then(|m| field_text(&m, 12).or_else(|| field_text(&m, 8)))
                .map(normalize_model);
            let ts = field_bytes(&f, 8).or_else(|| field_bytes(&f, 1)).and_then(timestamp);
            push(idx, "step", u, model.or_else(|| last_model.clone()), ts, &mut seen, &mut out);
        }
    }
    Ok(out)
}

/// "Gemini 3.8 Flash High" -> "gemini-3.8-flash-high"
fn normalize_model(m: String) -> String {
    m.trim().to_lowercase().split_whitespace().collect::<Vec<_>>().join("-")
}

fn usage(blob: &[u8]) -> Option<Usage> {
    let f = decode(blob)?;
    let v = |n| field_varint(&f, n).unwrap_or(0) as i64;
    let ids = [11u32, 12, 7]
        .iter()
        .filter_map(|n| field_text(&f, *n))
        .collect();
    Some(Usage { input: v(2), output: v(3), cache_write: v(4), cache_read: v(5), reasoning: v(9), ids })
}

fn timestamp(blob: &[u8]) -> Option<i64> {
    let f = decode(blob)?;
    let secs = field_varint(&f, 1)? as i64;
    if secs <= 0 {
        return None;
    }
    let nanos = field_varint(&f, 2).unwrap_or(0).min(999_999_999) as i64;
    Some(secs * 1000 + nanos / 1_000_000)
}

// ------------------------------------------------------------------ minimal protobuf reader

enum Val<'a> {
    Int(u64),
    Bytes(&'a [u8]),
    Other,
}

fn varint(b: &mut &[u8]) -> Option<u64> {
    let mut v = 0u64;
    for shift in (0..64).step_by(7) {
        let (&byte, rest) = b.split_first()?;
        *b = rest;
        v |= u64::from(byte & 0x7f) << shift;
        if byte & 0x80 == 0 {
            return Some(v);
        }
    }
    None
}

fn decode(mut b: &[u8]) -> Option<Vec<(u32, Val<'_>)>> {
    let mut out = Vec::new();
    while !b.is_empty() {
        let tag = varint(&mut b)?;
        let n = (tag >> 3) as u32;
        if n == 0 {
            return None;
        }
        let v = match tag & 7 {
            0 => Val::Int(varint(&mut b)?),
            1 => {
                b = b.get(8..)?;
                Val::Other
            }
            2 => {
                let len = varint(&mut b)? as usize;
                let (data, rest) = (b.get(..len)?, b.get(len..)?);
                b = rest;
                Val::Bytes(data)
            }
            5 => {
                b = b.get(4..)?;
                Val::Other
            }
            _ => return None,
        };
        out.push((n, v));
    }
    Some(out)
}

fn field_varint(f: &[(u32, Val<'_>)], n: u32) -> Option<u64> {
    f.iter().rev().find_map(|(k, v)| match v {
        Val::Int(x) if *k == n => Some(*x),
        _ => None,
    })
}

fn field_bytes<'a>(f: &[(u32, Val<'a>)], n: u32) -> Option<&'a [u8]> {
    f.iter().find_map(|(k, v)| match v {
        Val::Bytes(x) if *k == n => Some(*x),
        _ => None,
    })
}

fn field_text(f: &[(u32, Val<'_>)], n: u32) -> Option<String> {
    f.iter()
        .rev()
        .find_map(|(k, v)| match v {
            Val::Bytes(x) if *k == n => std::str::from_utf8(x).ok(),
            _ => None,
        })
        .filter(|s| !s.trim().is_empty())
        .map(String::from)
}
