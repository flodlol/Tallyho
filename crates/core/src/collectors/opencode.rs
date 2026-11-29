//! opencode: `~/.local/share/opencode/opencode.db`. Older versions store
//! assistant messages in `message`, newer ones in `session_message`; both are
//! read. Token counts are filled in after a message starts, so rows are
//! re-read by `time_updated` and replaced.

use super::{i, s, title_of, Batch, SessionMeta};
use crate::db;
use crate::model::{now_ms, Event, Limit};
use rusqlite::{Connection, OpenFlags};
use std::path::Path;

pub fn collect(conn: &Connection, path: &Path) -> Batch {
    let mut b = Batch { replace: true, ..Default::default() };
    if !path.exists() {
        return b;
    }
    let src = match Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY) {
        Ok(c) => c,
        Err(e) => {
            b.notes.push(format!("opencode: {e}"));
            return b;
        }
    };
    let _ = src.busy_timeout(std::time::Duration::from_secs(3));
    let tables = [
        ("v1", "SELECT m.id, m.session_id, m.time_updated, m.data, s.directory FROM message m
                LEFT JOIN session s ON s.id = m.session_id WHERE m.time_updated > ?1"),
        ("v2", "SELECT m.id, m.session_id, m.time_updated, m.data, s.directory FROM session_message m
                LEFT JOIN session_v2 s ON s.id = m.session_id WHERE m.type = 'assistant' AND m.time_updated > ?1"),
    ];
    for (ver, q) in tables {
        let key = format!("opencode:{ver}:{}", path.display());
        let last = db::get_source(conn, &key).ok().flatten().map(|s| s.offset).unwrap_or(0);
        let mut max_t = last;
        let res = src.prepare(q).and_then(|mut st| {
            let rows = st.query_map([last], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, Option<String>>(4)?,
                ))
            })?;
            for (id, session, updated, data, dir) in rows.flatten() {
                max_t = max_t.max(updated);
                let Ok(v) = serde_json::from_str::<serde_json::Value>(&data) else { continue };
                if ver == "v1" && s(&v, &["role"]) != Some("assistant") {
                    continue;
                }
                let tk = &v["tokens"];
                let (inp, out, rsn, cr, cw) = (
                    i(tk, &["input"]),
                    i(tk, &["output"]),
                    i(tk, &["reasoning"]),
                    i(tk, &["cache", "read"]),
                    i(tk, &["cache", "write"]),
                );
                if inp + out + rsn + cr + cw == 0 {
                    continue;
                }
                let created = i(&v, &["time", "created"]);
                let completed = i(&v, &["time", "completed"]);
                let first = i(&v, &["time", "firstToken"]);
                let gen_start = if first > 0 { first } else { created };
                let model = s(&v, &["modelID"]).or(s(&v, &["model", "id"])).map(String::from);
                let provider_id = s(&v, &["providerID"]).or(s(&v, &["model", "providerID"]));
                b.events.push(Event {
                    id: format!("opencode:{id}"),
                    provider: "opencode".into(),
                    account: provider_id.unwrap_or("opencode").to_string(),
                    session_id: Some(session),
                    cwd: s(&v, &["path", "cwd"]).map(String::from).or(dir),
                    project: None,
                    model,
                    ts: if created > 0 { created } else { updated },
                    input: inp,
                    output: out + rsn,
                    cache_read: cr,
                    cache_write: cw,
                    reasoning: rsn,
                    total_override: None,
                    reported_cost: v["cost"].as_f64().filter(|c| *c > 0.0),
                    duration_ms: (completed > gen_start && gen_start > 0).then(|| completed - gen_start),
                    source: "opencode-db",
                });
            }
            Ok(())
        });
        if res.is_ok() {
            b.sources.push((key, max_t, 0, None));
        }
    }
    for q in ["SELECT id, title FROM session", "SELECT id, title FROM session_v2"] {
        if let Ok(mut st) = src.prepare(q) {
            if let Ok(rows) = st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?))) {
                for (id, title) in rows.flatten() {
                    b.metas.push(SessionMeta { provider: "opencode", session_id: id, title: title.as_deref().and_then(title_of), branch: None });
                }
            }
        }
    }
    b.limits.extend(go_limit(&src));
    b
}

/// opencode Go reports its usage limit only as an error with `retryAfterMs`;
/// the latest one gives the reset time.
fn go_limit(src: &Connection) -> Option<Limit> {
    let data: String = src
        .query_row(
            "SELECT data FROM session_message WHERE data LIKE '%retryAfterMs%' AND data LIKE '%limit%'
             ORDER BY time_created DESC LIMIT 1",
            [],
            |r| r.get(0),
        )
        .ok()?;
    let v: serde_json::Value = serde_json::from_str(&data).ok()?;
    let created = i(&v, &["time", "created"]);
    let retry = i(&v, &["retryAfterMs"]);
    let resets = created + retry;
    if retry <= 0 || resets < now_ms() {
        return None;
    }
    let body = s(&v, &["error", "response", "body"]).unwrap_or("");
    let name = serde_json::from_str::<serde_json::Value>(body)
        .ok()
        .and_then(|b| b["error"]["metadata"]["limitName"].as_str().or(b["metadata"]["limitName"].as_str()).map(String::from))
        .unwrap_or_else(|| "usage".into());
    Some(Limit {
        provider: "opencode".into(),
        account: "opencode-go".into(),
        key: name.clone(),
        label: format!("Go {name}"),
        used_percent: 100.0,
        resets_at: Some(resets),
        detail: Some("limit reached (from opencode logs)".into()),
        fetched_at: created,
        error: None,
    })
}
