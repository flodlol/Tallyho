//! GitHub Copilot CLI: `~/.copilot/session-store.db`, table
//! `assistant_usage_events` (one row per model call, with real durations).

use super::{title_of, Batch, SessionMeta};
use crate::db;
use crate::model::{parse_iso_ms, Event};
use rusqlite::{Connection, OpenFlags};
use std::path::Path;

pub fn collect(conn: &Connection, home: &Path) -> Batch {
    let mut b = Batch { replace: true, ..Default::default() };
    let path = home.join("session-store.db");
    if !path.exists() {
        return b;
    }
    let key = format!("copilot:{}", path.display());
    let last = db::get_source(conn, &key).ok().flatten().map(|s| s.offset).unwrap_or(0);
    let src = match Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY) {
        Ok(c) => c,
        Err(e) => {
            b.notes.push(format!("copilot: {e}"));
            return b;
        }
    };
    let _ = src.busy_timeout(std::time::Duration::from_secs(3));
    let q = "SELECT e.id, e.session_id, e.model, COALESCE(e.input_tokens,0), COALESCE(e.output_tokens,0),
                    COALESCE(e.cache_read_tokens,0), COALESCE(e.cache_write_tokens,0), COALESCE(e.reasoning_tokens,0),
                    e.duration_ms, e.created_at, s.cwd, s.repository
             FROM assistant_usage_events e LEFT JOIN sessions s ON s.id = e.session_id
             WHERE e.id > ?1 ORDER BY e.id";
    let mut max_id = last;
    let res = src.prepare(q).and_then(|mut st| {
        let rows = st.query_map([last], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                [r.get::<_, i64>(3)?, r.get(4)?, r.get(5)?, r.get(6)?, r.get(7)?],
                r.get::<_, Option<i64>>(8)?,
                r.get::<_, Option<String>>(9)?,
                r.get::<_, Option<String>>(10)?,
                r.get::<_, Option<String>>(11)?,
            ))
        })?;
        for row in rows.flatten() {
            let (id, session, model, t, dur, created, cwd, repo) = row;
            max_id = max_id.max(id);
            let Some(ts) = created.as_deref().and_then(parse_iso_ms) else { continue };
            // OpenAI-style counts: input includes the cached part.
            let fresh = if t[0] >= t[2] { t[0] - t[2] } else { t[0] };
            b.events.push(Event {
                id: format!("copilot:{id}"),
                provider: "copilot".into(),
                account: "copilot".into(),
                session_id: Some(session),
                cwd,
                project: repo.filter(|r| !r.is_empty()),
                model: Some(model),
                ts,
                input: fresh,
                output: t[1],
                cache_read: t[2],
                cache_write: t[3],
                reasoning: t[4],
                total_override: None,
                reported_cost: None,
                duration_ms: dur,
                source: "copilot-db",
            });
        }
        Ok(())
    });
    if let Err(e) = res {
        b.notes.push(format!("copilot: {e}"));
    }
    if let Ok(mut st) = src.prepare("SELECT id, summary, branch FROM sessions") {
        if let Ok(rows) = st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?, r.get::<_, Option<String>>(2)?))) {
            for (id, summary, branch) in rows.flatten() {
                b.metas.push(SessionMeta { provider: "copilot", session_id: id, title: summary.as_deref().and_then(title_of), branch });
            }
        }
    }
    b.sources.push((key, max_id, 0, None));
    b
}
