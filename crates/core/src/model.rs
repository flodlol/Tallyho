use serde::{Deserialize, Serialize};

/// One model response (or, for backfilled history, one day/model bucket).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Event {
    /// Stable id, unique per provider; used to deduplicate re-reads.
    pub id: String,
    pub provider: String,
    pub account: String,
    pub session_id: Option<String>,
    /// Working directory the CLI ran in; resolved to a project later.
    pub cwd: Option<String>,
    /// Pre-resolved project (e.g. Copilot stores the repository itself).
    pub project: Option<String>,
    pub model: Option<String>,
    /// Unix epoch milliseconds.
    pub ts: i64,
    /// Fresh (uncached) input tokens.
    pub input: i64,
    /// Output tokens, including any reasoning/thinking tokens.
    pub output: i64,
    pub cache_read: i64,
    pub cache_write: i64,
    /// Informational: reasoning tokens already contained in `output`.
    pub reasoning: i64,
    /// Total when only a total is known (backfill); otherwise computed.
    pub total_override: Option<i64>,
    /// Cost reported by the tool itself, used when no API price is known.
    pub reported_cost: Option<f64>,
    /// Generation time for this response, when known or estimated.
    pub duration_ms: Option<i64>,
    pub source: &'static str,
}

impl Event {
    pub fn total(&self) -> i64 {
        self.total_override
            .unwrap_or(self.input + self.output + self.cache_read + self.cache_write)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Limit {
    pub provider: String,
    pub account: String,
    /// Stable key part, e.g. "5h", "weekly", "premium".
    pub key: String,
    pub label: String,
    pub used_percent: f64,
    /// Unix epoch milliseconds.
    pub resets_at: Option<i64>,
    pub detail: Option<String>,
    pub fetched_at: i64,
    pub error: Option<String>,
}

impl Limit {
    pub fn id(&self) -> String {
        format!("{}:{}:{}", self.provider, self.account, self.key)
    }
}

pub fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

pub fn parse_iso_ms(s: &str) -> Option<i64> {
    chrono::DateTime::parse_from_rfc3339(s)
        .ok()
        .map(|d| d.timestamp_millis())
        .or_else(|| {
            // SQLite style "2026-08-17 19:54:16"
            chrono::NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S")
                .ok()
                .map(|n| n.and_utc().timestamp_millis())
        })
}
