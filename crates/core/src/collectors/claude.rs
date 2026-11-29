//! Claude Code: `<config dir>/projects/**/*.jsonl`, one line per message.
//! Assistant lines carry `message.usage`. A message can be split over several
//! lines and resumed sessions copy history into new files, so events are
//! keyed by `message.id:requestId` and the first copy wins (like ccusage).
//!
//! Multi-account setups (ccam) share one `projects/` folder between profiles,
//! so the folder doesn't identify the account. Each profile does keep its own
//! `session-env/<sessionId>` and `sessions/<pid>.json`, which are recorded in
//! `session_accounts` so attribution survives Claude's cleanup.

use super::{gap, i, lines, read_appended, s, title_of, Batch, SessionMeta};
use crate::config::ClaudeAccount;
use crate::db;
use crate::model::{parse_iso_ms, Event};
use rusqlite::Connection;
use std::collections::{HashMap, HashSet};

/// Records which profile each session ran under.
pub fn learn_session_accounts(conn: &Connection, accounts: &[ClaudeAccount]) {
    for acc in accounts {
        let mut ids: Vec<String> = Vec::new();
        if let Ok(rd) = std::fs::read_dir(acc.dir.join("session-env")) {
            ids.extend(rd.flatten().map(|e| e.file_name().to_string_lossy().to_string()));
        }
        if let Ok(rd) = std::fs::read_dir(acc.dir.join("sessions")) {
            for e in rd.flatten() {
                if e.path().extension().and_then(|x| x.to_str()) != Some("json") {
                    continue;
                }
                if let Some(id) = std::fs::read_to_string(e.path())
                    .ok()
                    .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
                    .and_then(|v| v["sessionId"].as_str().map(String::from))
                {
                    ids.push(id);
                }
            }
        }
        for id in ids {
            let _ = conn.execute(
                "INSERT OR IGNORE INTO session_accounts(session_id, account) VALUES(?1, ?2)",
                [&id, &acc.label],
            );
        }
    }
}

/// Re-labels events whose session was attributed after they were stored.
pub fn apply_session_accounts(conn: &Connection) {
    let _ = conn.execute(
        "UPDATE events SET account = (SELECT account FROM session_accounts sa WHERE sa.session_id = events.session_id)
         WHERE provider = 'claude' AND session_id IN (SELECT session_id FROM session_accounts)
           AND account != (SELECT account FROM session_accounts sa WHERE sa.session_id = events.session_id)",
        [],
    );
}

pub fn collect(conn: &Connection, accounts: &[ClaudeAccount]) -> Batch {
    let mut b = Batch::default();
    let mut seen = HashSet::new();
    let owner: HashMap<String, String> = conn
        .prepare("SELECT session_id, account FROM session_accounts")
        .and_then(|mut st| {
            st.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
                .map(|rows| rows.filter_map(|r| r.ok()).collect())
        })
        .unwrap_or_default();
    let mut walked: HashSet<std::path::PathBuf> = HashSet::new();
    let mut titled: HashSet<String> = HashSet::new();
    for acc in accounts {
        let root = acc.dir.join("projects");
        let canon = std::fs::canonicalize(&root).unwrap_or_else(|_| root.clone());
        if !walked.insert(canon.clone()) {
            continue; // shared with an earlier profile
        }
        for entry in walkdir::WalkDir::new(&canon).into_iter().flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("jsonl") {
                continue;
            }
            let size = match entry.metadata() {
                Ok(m) => m.len() as i64,
                Err(_) => continue,
            };
            let key = format!("claude:{}", path.display());
            let st = db::get_source(conn, &key).ok().flatten();
            let (mut start, mut last_ts) = (0i64, None);
            if let Some(st) = &st {
                if st.size == size {
                    continue;
                }
                if size >= st.offset {
                    start = st.offset;
                    last_ts = st.state.as_deref().and_then(|x| x.parse().ok());
                }
            }
            let (buf, new_off) = match read_appended(path, start as u64) {
                Ok(x) => x,
                Err(_) => continue,
            };
            // One API response is written as several lines (thinking, text,
            // tool calls). Generation time = last input line -> last line of
            // the response. `last_ts` holds the latest non-assistant line.
            let mut in_file: HashMap<String, (usize, Option<i64>)> = HashMap::new();
            for line in lines(&buf) {
                let v: serde_json::Value = match serde_json::from_slice(line) {
                    Ok(v) => v,
                    Err(_) => continue,
                };
                let Some(ts) = s(&v, &["timestamp"]).and_then(parse_iso_ms) else { continue };
                if s(&v, &["type"]) != Some("assistant") {
                    last_ts = Some(ts);
                    if s(&v, &["type"]) == Some("user") && v.get("isMeta").is_none() && v.get("toolUseResult").is_none() {
                        if let Some(sid) = s(&v, &["sessionId"]) {
                            if !titled.contains(sid) {
                                let c = &v["message"]["content"];
                                let text = c.as_str().map(String::from).or_else(|| {
                                    c.as_array().and_then(|a| a.iter().find(|x| x["type"] == "text")).and_then(|x| x["text"].as_str()).map(String::from)
                                });
                                if let Some(title) = text.as_deref().and_then(title_of) {
                                    titled.insert(sid.to_string());
                                    b.metas.push(SessionMeta {
                                        provider: "claude",
                                        session_id: sid.to_string(),
                                        title: Some(title),
                                        branch: s(&v, &["gitBranch"]).filter(|x| !x.is_empty()).map(String::from),
                                    });
                                }
                            }
                        }
                    }
                    continue;
                }
                let prev = last_ts;
                let Some(u) = v.get("message").and_then(|m| m.get("usage")) else { continue };
                let model = s(&v, &["message", "model"]).unwrap_or("unknown");
                if model == "<synthetic>" {
                    continue;
                }
                let mid = s(&v, &["message", "id"]).unwrap_or("");
                let rid = s(&v, &["requestId"]).unwrap_or("");
                let id = if mid.is_empty() {
                    format!("uuid:{}", s(&v, &["uuid"]).unwrap_or(""))
                } else {
                    format!("{mid}:{rid}")
                };
                if let Some((idx, start)) = in_file.get(&id) {
                    let e = &mut b.events[*idx];
                    e.duration_ms = gap(*start, ts);
                    e.output = e.output.max(i(u, &["output_tokens"]));
                    continue;
                }
                if !seen.insert(id.clone()) {
                    continue;
                }
                in_file.insert(id.clone(), (b.events.len(), prev));
                let session = s(&v, &["sessionId"]).map(String::from);
                let account = session
                    .as_ref()
                    .and_then(|sid| owner.get(sid))
                    .cloned()
                    .unwrap_or_else(|| acc.label.clone());
                b.events.push(Event {
                    id,
                    provider: "claude".into(),
                    account,
                    session_id: session,
                    cwd: s(&v, &["cwd"]).map(String::from),
                    project: None,
                    model: Some(model.to_string()),
                    ts,
                    input: i(u, &["input_tokens"]),
                    output: i(u, &["output_tokens"]),
                    cache_read: i(u, &["cache_read_input_tokens"]),
                    cache_write: i(u, &["cache_creation_input_tokens"]),
                    reasoning: i(u, &["output_tokens_details", "thinking_tokens"]),
                    total_override: None,
                    reported_cost: v.get("costUSD").and_then(|c| c.as_f64()),
                    duration_ms: gap(prev, ts),
                    source: "claude-log",
                });
            }
            b.sources.push((key, new_off as i64, size, last_ts.map(|t| t.to_string())));
        }
    }
    b
}

/// Claude Code deletes session logs after ~30 days but keeps daily per-model
/// totals in `stats-cache.json`. Days with no surviving log events are
/// backfilled from it (totals only, so no cost).
pub fn backfill_from_stats_cache(conn: &Connection, accounts: &[ClaudeAccount]) -> Vec<Event> {
    let mut out = Vec::new();
    for acc in accounts {
        let Ok(text) = std::fs::read_to_string(acc.dir.join("stats-cache.json")) else { continue };
        let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) else { continue };
        let Some(days) = v.get("dailyModelTokens").and_then(|d| d.as_array()) else { continue };
        for day in days {
            let Some(date) = s(day, &["date"]) else { continue };
            let has_logs: bool = conn
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM events WHERE provider='claude' AND account=?1
                       AND source!='claude-stats-cache'
                       AND date(ts/1000,'unixepoch','localtime')=?2)",
                    [&acc.label, date],
                    |r| r.get(0),
                )
                .unwrap_or(true);
            if has_logs {
                continue;
            }
            let Ok(nd) = chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d") else { continue };
            let ts = nd
                .and_hms_opt(12, 0, 0)
                .and_then(|n| n.and_local_timezone(chrono::Local).single())
                .map(|d| d.timestamp_millis())
                .unwrap_or(0);
            if let Some(models) = day.get("tokensByModel").and_then(|m| m.as_object()) {
                for (model, tokens) in models {
                    let t = tokens.as_i64().unwrap_or(0);
                    if t <= 0 {
                        continue;
                    }
                    out.push(Event {
                        id: format!("stats:{date}:{model}"),
                        provider: "claude".into(),
                        account: acc.label.clone(),
                        session_id: None,
                        model: Some(model.clone()),
                        ts,
                        total_override: Some(t),
                        source: "claude-stats-cache",
                        ..Default::default()
                    });
                }
            }
        }
    }
    out
}
