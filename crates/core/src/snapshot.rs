//! Small JSON file read by the macOS widget, the Windows widget provider and
//! the tray. Totals here combine all synced devices.

use crate::aggregate::{self, Filter};
use crate::config::{Config, Subscription};
use crate::db;
use crate::model::{now_ms, Limit};
use crate::paths;
use anyhow::Result;
use chrono::{Local, Months, NaiveDate};
use rusqlite::Connection;
use serde::Serialize;

#[derive(Serialize)]
pub struct PeriodTotal {
    pub tokens: i64,
    pub cost: f64,
}

#[derive(Serialize)]
pub struct ProviderTotal {
    pub provider: String,
    pub tokens: i64,
}

#[derive(Serialize)]
pub struct SnapLimit {
    pub id: String,
    pub provider: String,
    pub account: String,
    pub label: String,
    pub used_percent: f64,
    pub resets_at: Option<i64>,
    pub resets_in: Option<String>,
    pub detail: Option<String>,
    pub visible: bool,
    pub error: Option<String>,
}

#[derive(Serialize)]
pub struct Renewal {
    pub name: String,
    pub provider: String,
    pub date: String,
    pub days: i64,
    pub price: Option<f64>,
    pub currency: String,
}

#[derive(Serialize)]
pub struct Snapshot {
    pub generated_at: i64,
    pub device: String,
    pub today: PeriodTotal,
    pub week: PeriodTotal,
    pub month: PeriodTotal,
    pub all_time: PeriodTotal,
    pub headline_period: String,
    pub headline: PeriodTotal,
    pub today_by_provider: Vec<ProviderTotal>,
    /// Daily tokens for the last 14 days, oldest first.
    pub spark14: Vec<i64>,
    pub limits: Vec<SnapLimit>,
    pub renewals: Vec<Renewal>,
    pub menubar_text: String,
}

fn period(c: &Connection, p: &str) -> PeriodTotal {
    let f = Filter { from: aggregate::period_start(p), ..Default::default() };
    let t = aggregate::totals(c, &f).unwrap_or_default();
    PeriodTotal { tokens: t.tokens, cost: t.cost }
}

pub fn human_tokens(n: i64) -> String {
    let f = n as f64;
    if f >= 1e9 {
        format!("{:.2}B", f / 1e9)
    } else if f >= 1e6 {
        format!("{:.1}M", f / 1e6)
    } else if f >= 1e3 {
        format!("{:.0}K", f / 1e3)
    } else {
        n.to_string()
    }
}

pub fn human_until(ts: i64) -> String {
    let s = ((ts - now_ms()) / 1000).max(0);
    let (d, h, m) = (s / 86400, (s % 86400) / 3600, (s % 3600) / 60);
    if d > 0 {
        format!("{d}d {h}h")
    } else if h > 0 {
        format!("{h}h {m:02}m")
    } else {
        format!("{m}m")
    }
}

pub fn next_renewal(s: &Subscription) -> Option<NaiveDate> {
    let base = NaiveDate::parse_from_str(&s.renews_on, "%Y-%m-%d").ok()?;
    let today = Local::now().date_naive();
    let step = if s.period == "yearly" { 12 } else { 1 };
    // Count from the anchor date each time so the 31st stays the 31st (or month end).
    (0..1200u32)
        .filter_map(|i| base.checked_add_months(Months::new(step * i)))
        .find(|d| *d >= today)
}

pub fn renewals(cfg: &Config) -> Vec<Renewal> {
    let today = Local::now().date_naive();
    let mut v: Vec<Renewal> = cfg
        .subscriptions
        .iter()
        .filter_map(|s| {
            let d = next_renewal(s)?;
            Some(Renewal {
                name: s.name.clone(),
                provider: s.provider.clone(),
                date: d.format("%Y-%m-%d").to_string(),
                days: (d - today).num_days(),
                price: s.price,
                currency: s.currency.clone(),
            })
        })
        .collect();
    v.sort_by_key(|r| r.days);
    v
}

pub fn build(c: &Connection, cfg: &Config) -> Result<Snapshot> {
    // Only show limits for accounts that are configured now (removed or renamed
    // accounts can leave rows behind).
    let mut claude: Vec<String> = cfg.claude_accounts.iter().map(|a| a.label.clone()).collect();
    let mut codex: Vec<String> = cfg.codex_list().iter().map(|a| a.label.clone()).collect();
    // Accounts that exist on linked devices count too.
    if let Ok(mut st) = c.prepare("SELECT DISTINCT provider, account FROM events WHERE device != ?1 AND provider IN ('claude','codex')") {
        if let Ok(rows) = st.query_map([&cfg.device_id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))) {
            for (p, a) in rows.flatten() {
                if p == "claude" { claude.push(a) } else { codex.push(a) }
            }
        }
    }
    let limits: Vec<Limit> = db::load_limits(c)?
        .into_iter()
        .filter(|l| match l.provider.as_str() {
            "claude" => claude.contains(&l.account),
            "codex" => codex.contains(&l.account),
            _ => true,
        })
        .collect();
    let sel = &cfg.menubar.limits;
    let snap_limits: Vec<SnapLimit> = limits
        .into_iter()
        .filter(|l| l.key != "_status" || l.error.is_some())
        .map(|l| {
            let id = l.id();
            SnapLimit {
                visible: l.key != "_status" && (sel.is_empty() || sel.contains(&id)),
                resets_in: l.resets_at.filter(|t| *t > now_ms()).map(human_until),
                id,
                provider: l.provider,
                account: l.account,
                label: l.label,
                used_percent: l.used_percent,
                resets_at: l.resets_at,
                detail: l.detail,
                error: l.error,
            }
        })
        .collect();

    let today_f = Filter { from: aggregate::period_start("today"), ..Default::default() };
    let today_by_provider = aggregate::breakdown(c, &today_f, "provider")?
        .into_iter()
        .map(|g| ProviderTotal { provider: g.key, tokens: g.tokens })
        .collect();

    let spark_from = aggregate::period_start("today").unwrap_or(0) - 13 * 86_400_000;
    let days = aggregate::heatmap_days(c, &Filter { from: Some(spark_from), ..Default::default() })?;
    let mut spark14 = vec![0i64; 14];
    let start = Local::now().date_naive() - chrono::Duration::days(13);
    for d in days {
        if let Ok(nd) = NaiveDate::parse_from_str(&d.date, "%Y-%m-%d") {
            let idx = (nd - start).num_days();
            if (0..14).contains(&idx) {
                spark14[idx as usize] = d.tokens;
            }
        }
    }

    let hp = cfg.menubar.total_period.clone();
    let headline = period(c, if hp == "all" { "" } else { &hp });
    let mut text = human_tokens(headline.tokens);
    for l in snap_limits.iter().filter(|l| l.visible).take(3) {
        text.push_str(&format!(" · {:.0}%", l.used_percent));
        if let Some(r) = &l.resets_in {
            text.push_str(&format!(" {r}"));
        }
    }

    Ok(Snapshot {
        generated_at: now_ms(),
        device: cfg.device_name.clone(),
        today: period(c, "today"),
        week: period(c, "week"),
        month: period(c, "month"),
        all_time: period(c, ""),
        headline_period: hp,
        headline,
        today_by_provider,
        spark14,
        limits: snap_limits,
        renewals: renewals(cfg),
        menubar_text: text,
    })
}

pub fn write(s: &Snapshot) -> Result<()> {
    let json = serde_json::to_vec_pretty(s)?;
    let mut targets = vec![paths::snapshot_path()];
    targets.extend(paths::extra_snapshot_paths());
    for t in targets {
        if let Some(parent) = t.parent() {
            if std::fs::create_dir_all(parent).is_err() {
                continue;
            }
        }
        let tmp = t.with_extension("json.tmp");
        if std::fs::write(&tmp, &json).is_ok() {
            let _ = std::fs::rename(&tmp, &t);
        }
    }
    Ok(())
}
