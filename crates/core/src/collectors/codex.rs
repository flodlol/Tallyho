//! Codex CLI: `$CODEX_HOME/sessions/YYYY/MM/DD/rollout-*.jsonl` plus
//! `archived_sessions/*.jsonl[.zst]`. `token_count` events carry running
//! totals; each increase becomes one event. They also carry the account's
//! rate-limit windows, which gives limits even without network access.

use super::{gap, i, lines, read_appended, s, title_of, Batch, SessionMeta};
use crate::db;
use crate::model::{parse_iso_ms, Event, Limit};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::io::Read;
use std::path::Path;

#[derive(Default, Serialize, Deserialize)]
struct State {
    session: Option<String>,
    cwd: Option<String>,
    model: Option<String>,
    last_ts: Option<i64>,
    /// When the model last received input (user message or tool output);
    /// the next token_count marks the end of that generation.
    #[serde(default)]
    last_input_ts: Option<i64>,
    /// Input-to-first-output time of the latest model call; Codex writes the
    /// matching token_count later (after the tool has run).
    #[serde(default)]
    pending_gen_ms: Option<i64>,
    /// input, cached, output, reasoning, total
    prev: [i64; 5],
}

pub fn collect(conn: &Connection, home: &Path, label: &str) -> Batch {
    let mut b = Batch::default();
    let mut newest_limit_ts = 0i64;
    for dir in ["sessions", "archived_sessions"] {
        for entry in walkdir::WalkDir::new(home.join(dir)).into_iter().flatten() {
            let path = entry.path();
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            let zst = name.ends_with(".jsonl.zst");
            if !(name.ends_with(".jsonl") || zst) {
                continue;
            }
            let size = match entry.metadata() {
                Ok(m) => m.len() as i64,
                Err(_) => continue,
            };
            let key = format!("codex:{}", path.display());
            let prev = db::get_source(conn, &key).ok().flatten();
            let mut st = State::default();
            let mut start = 0i64;
            if let Some(p) = &prev {
                if p.size == size {
                    continue;
                }
                if !zst && size >= p.offset {
                    start = p.offset;
                    st = p.state.as_deref().and_then(|x| serde_json::from_str(x).ok()).unwrap_or_default();
                }
            }
            let (buf, new_off) = if zst {
                let mut out = Vec::new();
                let ok = std::fs::File::open(path)
                    .ok()
                    .and_then(|f| ruzstd::StreamingDecoder::new(f).ok())
                    .map(|mut d| d.read_to_end(&mut out).is_ok())
                    .unwrap_or(false);
                if !ok {
                    continue;
                }
                (out, size as u64)
            } else {
                match read_appended(path, start as u64) {
                    Ok(x) => x,
                    Err(_) => continue,
                }
            };
            for line in lines(&buf) {
                let v: serde_json::Value = match serde_json::from_slice(line) {
                    Ok(v) => v,
                    Err(_) => continue,
                };
                let Some(ts) = s(&v, &["timestamp"]).and_then(parse_iso_ms) else { continue };
                st.last_ts = Some(ts);
                let p = &v["payload"];
                let ptype = s(p, &["type"]).unwrap_or("");
                let is_input = match s(&v, &["type"]) {
                    Some("response_item") => {
                        ptype.ends_with("_call_output") || (ptype == "message" && s(p, &["role"]) == Some("user"))
                    }
                    Some("event_msg") => matches!(ptype, "task_started" | "user_message" | "exec_command_end"),
                    _ => false,
                };
                let is_output = s(&v, &["type"]) == Some("response_item")
                    && (matches!(ptype, "custom_tool_call" | "function_call" | "local_shell_call" | "web_search_call" | "reasoning")
                        || (ptype == "message" && s(p, &["role"]) == Some("assistant")));
                if is_input {
                    st.last_input_ts = Some(ts);
                } else if is_output {
                    if let Some(start) = st.last_input_ts.take() {
                        st.pending_gen_ms = gap(Some(start), ts);
                    }
                }
                match s(&v, &["type"]) {
                    Some("session_meta") => {
                        st.session = s(p, &["id"]).or(s(p, &["session_id"])).map(String::from);
                        st.cwd = s(p, &["cwd"]).map(String::from);
                        if let (Some(sid), Some(br)) = (&st.session, s(p, &["git", "branch"])) {
                            b.metas.push(SessionMeta { provider: "codex", session_id: sid.clone(), title: None, branch: Some(br.to_string()) });
                        }
                    }
                    Some("response_item") if ptype == "message" && s(p, &["role"]) == Some("user") => {
                        let first = p["content"].as_array().into_iter().flatten().filter_map(|c| c["text"].as_str()).find_map(|t| {
                            if t.starts_with("# AGENTS.md") || t.starts_with("# Context from my IDE") { None } else { title_of(t) }
                        });
                        if let (Some(sid), Some(title)) = (&st.session, first) {
                            b.metas.push(SessionMeta { provider: "codex", session_id: sid.clone(), title: Some(title), branch: None });
                        }
                    }
                    Some("event_msg") if ptype == "user_message" => {
                        if let (Some(sid), Some(title)) = (&st.session, s(p, &["message"]).and_then(title_of)) {
                            b.metas.push(SessionMeta { provider: "codex", session_id: sid.clone(), title: Some(title), branch: None });
                        }
                    }
                    Some("turn_context") => {
                        if let Some(m) = s(p, &["model"]) {
                            st.model = Some(m.to_string());
                        }
                        if let Some(c) = s(p, &["cwd"]) {
                            st.cwd = Some(c.to_string());
                        }
                    }
                    Some("event_msg") if s(p, &["type"]) == Some("token_count") => {
                        if let Some(rl) = p.get("rate_limits").filter(|r| !r.is_null()) {
                            if ts > newest_limit_ts {
                                newest_limit_ts = ts;
                                b.limits.retain(|l| l.provider != "codex");
                                b.limits.extend(limits_from_log(rl, ts, label));
                            }
                        }
                        let t = &p["info"]["total_token_usage"];
                        if t.is_null() {
                            continue;
                        }
                        let cur = [
                            i(t, &["input_tokens"]),
                            i(t, &["cached_input_tokens"]),
                            i(t, &["output_tokens"]),
                            i(t, &["reasoning_output_tokens"]),
                            i(t, &["total_tokens"]),
                        ];
                        if cur[4] <= st.prev[4] {
                            if cur[4] < st.prev[4] {
                                st.prev = cur; // counter reset (new session in same file)
                            }
                            continue;
                        }
                        let gen_ms = st.pending_gen_ms.take();
                        let d: Vec<i64> = cur.iter().zip(st.prev.iter()).map(|(a, b)| (a - b).max(0)).collect();
                        st.prev = cur;
                        let session = st.session.clone().unwrap_or_else(|| name.to_string());
                        b.events.push(Event {
                            id: format!("{session}:{}", cur[4]),
                            provider: "codex".into(),
                            account: label.to_string(),
                            session_id: Some(session),
                            cwd: st.cwd.clone(),
                            project: None,
                            model: st.model.clone(),
                            ts,
                            input: (d[0] - d[1]).max(0),
                            cache_read: d[1],
                            cache_write: 0,
                            output: d[2],
                            reasoning: d[3],
                            total_override: None,
                            reported_cost: None,
                            duration_ms: gen_ms,
                            source: "codex-log",
                        });
                    }
                    _ => {}
                }
            }
            b.sources.push((key, new_off as i64, size, serde_json::to_string(&st).ok()));
        }
    }
    b
}

pub fn window_label(minutes: i64) -> (&'static str, &'static str) {
    match minutes {
        m if m <= 360 => ("5h", "5-hour"),
        m if m <= 1440 => ("daily", "Daily"),
        m if m <= 10080 => ("weekly", "Weekly"),
        _ => ("monthly", "Monthly"),
    }
}

fn limits_from_log(rl: &serde_json::Value, ts: i64, account: &str) -> Vec<Limit> {
    let mut out = Vec::new();
    for w in ["primary", "secondary"] {
        let x = &rl[w];
        if x.is_null() {
            continue;
        }
        let (key, label) = window_label(i(x, &["window_minutes"]));
        out.push(Limit {
            provider: "codex".into(),
            account: account.to_string(),
            key: key.into(),
            label: label.into(),
            used_percent: x["used_percent"].as_f64().unwrap_or(0.0),
            resets_at: x["resets_at"].as_i64().map(|s| s * 1000),
            detail: s(rl, &["plan_type"]).map(|p| format!("{p} plan (from logs)")),
            fetched_at: ts,
            error: None,
        });
    }
    out
}
