use crate::collectors::{self, Batch};
use crate::config::Config;
use crate::model::Event;
use crate::pricing::Pricing;
use crate::{db, limits, notify, paths, project, snapshot, sync};
use anyhow::Result;
use rusqlite::{params, Connection};

pub struct Engine {
    pub conn: Connection,
    pub cfg: Config,
    pub pricing: Pricing,
}

#[derive(Debug, Default, serde::Serialize)]
pub struct ScanReport {
    pub new_events: usize,
    pub backfilled: usize,
    pub notes: Vec<String>,
}

impl Engine {
    pub fn open() -> Result<Engine> {
        let cfg = Config::load();
        let conn = db::open(&paths::db_path())?;
        conn.execute(
            "INSERT OR REPLACE INTO devices(id,name,synced_at) VALUES(?1,?2,NULL)",
            params![cfg.device_id, cfg.device_name],
        )?;
        // Data-format upgrades: re-read logs once (dedupe keeps counts exact).
        match db::kv_get(&conn, "schema").as_deref() {
            Some("3") => {}
            Some("2") => {
                conn.execute("DELETE FROM sources WHERE key LIKE 'codex:%'", [])?;
            }
            _ => {
                conn.execute("DELETE FROM sources WHERE key LIKE 'claude:%' OR key LIKE 'codex:%'", [])?;
            }
        }
        db::kv_set(&conn, "schema", "3")?;
        let pricing = Pricing::load(&cfg.pricing_overrides, true);
        Ok(Engine { conn, cfg, pricing })
    }

    pub fn reload_config(&mut self) {
        self.cfg = Config::load();
        self.pricing = Pricing::load(&self.cfg.pricing_overrides, false);
    }

    fn store(&mut self, batch: Batch) -> Result<usize> {
        let device = self.cfg.device_id.clone();
        let pricing = &self.pricing;
        let mut memo: std::collections::HashMap<String, String> = Default::default();
        let mut resolve = |c: &Connection, e: &Event| -> Option<String> {
            if e.project.is_some() {
                return e.project.clone();
            }
            let cwd = e.cwd.as_deref()?;
            Some(memo.entry(cwd.to_string()).or_insert_with(|| project::resolve(c, cwd)).clone())
        };
        let price = |e: &Event| pricing.cost(e);
        let n = if batch.replace {
            db::upsert_events(&mut self.conn, &device, &batch.events, &mut resolve, &price)?
        } else {
            insert_new(&mut self.conn, &device, batch.events, &mut resolve, &price)?
        };
        db::upsert_metas(&mut self.conn, &batch.metas)?;
        for (k, off, size, state) in &batch.sources {
            db::set_source(&self.conn, k, *off, *size, state.as_deref())?;
        }
        // Log-derived limits only fill in when nothing newer is stored.
        for l in &batch.limits {
            let newer: bool = self
                .conn
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM limits WHERE id=?1 AND fetched_at>=?2)",
                    params![l.id(), l.fetched_at],
                    |r| r.get(0),
                )
                .unwrap_or(false);
            if !newer {
                db::save_limits(&self.conn, std::slice::from_ref(l))?;
            }
        }
        Ok(n)
    }

    /// Reads everything new from every tool. The first run backfills all
    /// history still on disk.
    pub fn scan(&mut self) -> Result<ScanReport> {
        let mut rep = ScanReport::default();
        let accounts = self.cfg.claude_accounts.clone();
        collectors::claude::learn_session_accounts(&self.conn, &accounts);
        let on = |p: &str| !self.cfg.disabled_providers.iter().any(|d| d == p);
        let mut batches = Vec::new();
        if on("claude") {
            batches.push(collectors::claude::collect(&self.conn, &accounts));
        }
        if on("codex") {
            for a in self.cfg.codex_list() {
                batches.push(collectors::codex::collect(&self.conn, &a.dir, &a.label));
            }
        }
        if on("copilot") {
            batches.push(collectors::copilot::collect(&self.conn, &self.cfg.copilot_home()));
        }
        if on("gemini") {
            batches.push(collectors::antigravity::collect(&self.conn));
        }
        if on("opencode") {
            batches.push(collectors::opencode::collect(&self.conn, &self.cfg.opencode_db()));
        }
        for b in batches {
            rep.notes.extend(b.notes.iter().cloned());
            rep.new_events += self.store(b)?;
        }
        collectors::claude::apply_session_accounts(&self.conn);
        let back = collectors::claude::backfill_from_stats_cache(&self.conn, &accounts);
        rep.backfilled = back.len();
        if !back.is_empty() {
            self.store(Batch { events: back, ..Default::default() })?;
        }
        Ok(rep)
    }

    pub fn refresh_limits(&mut self) -> Result<()> {
        if !self.cfg.fetch_limits {
            return Ok(());
        }
        let fetched = limits::fetch_all(&self.cfg);
        for l in fetched.iter().filter(|l| l.error.is_none()) {
            self.conn.execute(
                "DELETE FROM limits WHERE provider=?1 AND account=?2 AND key='_status'",
                params![l.provider, l.account],
            )?;
        }
        db::save_limits(&self.conn, &fetched)?;
        Ok(())
    }

    /// Fills in API-rate cost for events that don't have one yet (e.g. a model
    /// that wasn't in the price list when it was used). Events that already
    /// have a cost keep it: usage is valued at the price of its own time, so
    /// later price changes never rewrite history.
    pub fn reprice(&mut self) -> Result<usize> {
        let mut st = self.conn.prepare(
            "SELECT id, model, input, output, cache_read, cache_write, reported_cost FROM events
             WHERE device=?1 AND cost IS NULL AND source NOT LIKE '%stats-cache'",
        )?;
        let rows: Vec<(String, Option<f64>)> = st
            .query_map([&self.cfg.device_id], |r| {
                let e = Event {
                    model: r.get(1)?,
                    input: r.get(2)?,
                    output: r.get(3)?,
                    cache_read: r.get(4)?,
                    cache_write: r.get(5)?,
                    ..Default::default()
                };
                let reported: Option<f64> = r.get(6)?;
                Ok((r.get::<_, String>(0)?, self.pricing.cost(&e).or(reported)))
            })?
            .filter_map(|r| r.ok())
            .collect();
        drop(st);
        let tx = self.conn.transaction()?;
        for (id, cost) in &rows {
            tx.execute(
                "UPDATE events SET cost=?1 WHERE device=?2 AND id=?3",
                params![cost, self.cfg.device_id, id],
            )?;
        }
        tx.commit()?;
        Ok(rows.len())
    }

    /// Renames an account everywhere its label is stored (history, limits, config).
    pub fn rename_account(&mut self, provider: &str, old: &str, new: &str) -> Result<()> {
        let new = new.trim();
        if new.is_empty() || new == old {
            return Ok(());
        }
        let tx = self.conn.transaction()?;
        tx.execute("UPDATE events SET account=?3 WHERE provider=?1 AND account=?2", params![provider, old, new])?;
        tx.execute("UPDATE limits SET account=?3, id=provider||':'||?3||':'||key WHERE provider=?1 AND account=?2", params![provider, old, new])?;
        if provider == "claude" {
            tx.execute("UPDATE session_accounts SET account=?2 WHERE account=?1", params![old, new])?;
        }
        tx.commit()?;
        if provider == "claude" {
            for a in self.cfg.claude_accounts.iter_mut().filter(|a| a.label == old) {
                a.label = new.to_string();
            }
        }
        if provider == "codex" {
            if self.cfg.codex_accounts.is_empty() {
                self.cfg.codex_accounts = self.cfg.codex_list();
            }
            for a in self.cfg.codex_accounts.iter_mut().filter(|a| a.label == old) {
                a.label = new.to_string();
            }
        }
        let prefix = format!("{provider}:{old}:");
        for id in self.cfg.menubar.limits.iter_mut().filter(|i| i.starts_with(&prefix)) {
            *id = format!("{provider}:{new}:{}", &id[prefix.len()..]);
        }
        self.cfg.save()?;
        Ok(())
    }

    /// Adds usage by hand (e.g. from before Tallyho was installed).
    pub fn add_manual(&mut self, m: &ManualEntry) -> Result<String> {
        let day = chrono::NaiveDate::parse_from_str(&m.date, "%Y-%m-%d").map_err(|_| anyhow::anyhow!("Use a date like 2026-11-29."))?;
        let ts = day
            .and_hms_opt(12, 0, 0)
            .and_then(|n| n.and_local_timezone(chrono::Local).single())
            .map(|d| d.timestamp_millis())
            .ok_or_else(|| anyhow::anyhow!("invalid date"))?;
        let split = m.input + m.output + m.cache_read + m.cache_write;
        if split == 0 && m.total <= 0 {
            anyhow::bail!("Enter a number of tokens.");
        }
        let id = format!("manual:{}:{}", crate::model::now_ms(), std::process::id());
        let ev = Event {
            id: id.clone(),
            provider: m.provider.clone(),
            account: if m.account.trim().is_empty() { m.provider.clone() } else { m.account.trim().to_string() },
            session_id: Some(id.clone()),
            project: m.project.clone().filter(|p| !p.trim().is_empty()),
            model: m.model.clone().filter(|x| !x.trim().is_empty()),
            ts,
            input: m.input,
            output: m.output,
            cache_read: m.cache_read,
            cache_write: m.cache_write,
            total_override: (split == 0).then_some(m.total),
            reported_cost: m.cost,
            source: "manual",
            ..Default::default()
        };
        let price = |e: &Event| m.cost.or_else(|| self.pricing.cost(e));
        let cost = price(&ev);
        db::upsert_events(&mut self.conn, &self.cfg.device_id.clone(), std::slice::from_ref(&ev), &mut |_, e| e.project.clone(), &|_| cost)?;
        if let Some(note) = m.note.as_ref().filter(|n| !n.trim().is_empty()) {
            db::upsert_metas(&mut self.conn, &[crate::collectors::SessionMeta { provider: "manual", session_id: id.clone(), title: Some(note.trim().to_string()), branch: None }])?;
            self.conn.execute("UPDATE session_meta SET provider=?1 WHERE session_id=?2", params![m.provider, id])?;
        }
        Ok(id)
    }

    pub fn manual_entries(&self) -> Result<Vec<serde_json::Value>> {
        let mut st = self.conn.prepare(
            "SELECT e.id, e.provider, e.account, e.model, e.project, e.ts, e.total, e.cost, m.title FROM events e
             LEFT JOIN session_meta m ON m.session_id = e.session_id AND m.provider = e.provider
             WHERE e.source='manual' ORDER BY e.ts DESC",
        )?;
        let rows = st
            .query_map([], |r| {
                Ok(serde_json::json!({
                    "id": r.get::<_, String>(0)?, "provider": r.get::<_, String>(1)?, "account": r.get::<_, String>(2)?,
                    "model": r.get::<_, Option<String>>(3)?, "project": r.get::<_, Option<String>>(4)?, "ts": r.get::<_, i64>(5)?,
                    "tokens": r.get::<_, i64>(6)?, "cost": r.get::<_, Option<f64>>(7)?, "note": r.get::<_, Option<String>>(8)?,
                }))
            })?
            .filter_map(|r| r.ok())
            .collect();
        Ok(rows)
    }

    pub fn delete_manual(&mut self, id: &str) -> Result<()> {
        if !id.starts_with("manual:") {
            anyhow::bail!("only manual entries can be removed");
        }
        self.conn.execute("DELETE FROM events WHERE id=?1 AND source='manual'", [id])?;
        Ok(())
    }

    pub fn sync(&mut self) -> Result<Vec<String>> {
        match self.cfg.sync_dir.clone() {
            Some(dir) => sync::run(&mut self.conn, &dir, &self.cfg.device_id, &self.cfg.device_name),
            None => Ok(vec![]),
        }
    }

    pub fn snapshot(&self) -> Result<snapshot::Snapshot> {
        snapshot::build(&self.conn, &self.cfg)
    }

    /// One full cycle: scan, limits, sync, write the widget snapshot.
    /// Returns the snapshot and any notifications that became due.
    pub fn tick(&mut self, with_limits: bool) -> Result<(snapshot::Snapshot, Vec<notify::Note>)> {
        self.scan()?;
        // Check before refetching too: a fetch replaces an ended window with
        // the next one, which would hide the reset.
        let mut notes = notify::due(&self.conn, &self.cfg);
        if with_limits {
            let _ = self.refresh_limits();
            notes.extend(notify::due(&self.conn, &self.cfg));
        }
        let _ = self.sync();
        let s = self.snapshot()?;
        snapshot::write(&s)?;
        Ok((s, notes))
    }
}

/// Insert-if-absent: first copy of a Claude/Codex message wins.
fn insert_new(
    conn: &mut Connection,
    device: &str,
    events: Vec<Event>,
    resolve: &mut dyn FnMut(&Connection, &Event) -> Option<String>,
    price: &dyn Fn(&Event) -> Option<f64>,
) -> Result<usize> {
    let fresh: Vec<Event> = {
        let mut st = conn.prepare_cached("SELECT 1 FROM events WHERE device=?1 AND id=?2")?;
        events
            .into_iter()
            .filter(|e| !st.exists(params![device, e.id]).unwrap_or(false))
            .collect()
    };
    db::upsert_events(conn, device, &fresh, resolve, price)
}

/// A usage entry typed in by hand.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct ManualEntry {
    /// YYYY-MM-DD
    pub date: String,
    pub provider: String,
    #[serde(default)]
    pub account: String,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub project: Option<String>,
    #[serde(default)]
    pub input: i64,
    #[serde(default)]
    pub output: i64,
    #[serde(default)]
    pub cache_read: i64,
    #[serde(default)]
    pub cache_write: i64,
    /// Used when no split is given.
    #[serde(default)]
    pub total: i64,
    /// Overrides the price-list value.
    #[serde(default)]
    pub cost: Option<f64>,
    #[serde(default)]
    pub note: Option<String>,
}
