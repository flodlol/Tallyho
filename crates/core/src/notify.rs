//! Decides which desktop notifications are due: a limit crossing the warning
//! threshold, a limit hitting 100%, and a used limit resetting. Each event is
//! keyed by limit id + window end, so it fires once per window.

use crate::config::Config;
use crate::db;
use crate::model::{now_ms, Limit};
use crate::snapshot::human_until;
use rusqlite::Connection;

#[derive(Debug, Clone, serde::Serialize)]
pub struct Note {
    pub title: String,
    pub body: String,
}

fn name(l: &Limit) -> String {
    let p = match l.provider.as_str() {
        "claude" => "Claude",
        "codex" => "Codex",
        "copilot" => "Copilot",
        "opencode" => "opencode",
        "gemini" => "Gemini",
        x => x,
    };
    if l.account == l.provider || l.account.is_empty() {
        format!("{p} {}", l.label.to_lowercase())
    } else {
        format!("{p} {} {}", l.account, l.label.to_lowercase())
    }
}

fn when(ts: i64) -> String {
    chrono::DateTime::from_timestamp_millis(ts)
        .map(|d| d.with_timezone(&chrono::Local).format("%a %H:%M").to_string())
        .unwrap_or_default()
}

/// Returns notifications that haven't been sent yet and marks them sent.
/// The first call only records the current state, so installing the app
/// doesn't produce a burst of old alerts.
pub fn due(conn: &Connection, cfg: &Config) -> Vec<Note> {
    let n = &cfg.notifications;
    if !n.enabled {
        return vec![];
    }
    let limits = match db::load_limits(conn) {
        Ok(l) => l,
        Err(_) => return vec![],
    };
    let now = now_ms();
    let first_run = db::kv_get(conn, "notify:init").is_none();
    let mut out = Vec::new();
    let mut fire = |key: String, note: Note| {
        if db::kv_get(conn, &key).is_none() {
            let _ = db::kv_set(conn, &key, &now.to_string());
            if !first_run {
                out.push(note);
            }
        }
    };
    for l in limits.iter().filter(|l| l.key != "_status") {
        let window = l.resets_at.unwrap_or(0);
        let left = l.resets_at.filter(|t| *t > now).map(|t| format!("Resets in {} ({}).", human_until(t), when(t)));
        if l.used_percent >= 100.0 {
            fire(
                format!("notify:full:{}:{window}", l.id()),
                Note { title: format!("{} limit reached", name(l)), body: left.clone().unwrap_or_else(|| "Limit is full.".into()) },
            );
        } else if l.used_percent >= n.threshold as f64 {
            fire(
                format!("notify:warn:{}:{window}", l.id()),
                Note {
                    title: format!("{} at {:.0}%", name(l), l.used_percent),
                    body: left.clone().unwrap_or_else(|| "Getting close to the limit.".into()),
                },
            );
        }
        // The stored window ended: that limit is available again.
        if n.resets {
            if let Some(t) = l.resets_at {
                if t <= now && now - t < 6 * 3_600_000 && l.used_percent >= n.reset_min_used as f64 {
                    fire(
                        format!("notify:reset:{}:{t}", l.id()),
                        Note {
                            title: format!("{} reset", name(l)),
                            body: format!("Was at {:.0}%. It's available again.", l.used_percent),
                        },
                    );
                }
            }
        }
    }
    if first_run {
        let _ = db::kv_set(conn, "notify:init", "1");
    }
    out
}
