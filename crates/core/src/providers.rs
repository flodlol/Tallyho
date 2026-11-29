//! What is installed and connected: one entry per provider, with its
//! accounts, where the data comes from, login state and how much was read.

use crate::config::Config;
use rusqlite::Connection;
use serde::Serialize;
use std::path::Path;

#[derive(Debug, Serialize)]
pub struct AccountStatus {
    pub label: String,
    pub path: String,
    pub found: bool,
    /// "ok", "missing" or "unsupported"
    pub login: String,
    pub plan: Option<String>,
    pub events: i64,
    pub last: Option<i64>,
    pub removable: bool,
}

#[derive(Debug, Serialize)]
pub struct ProviderStatus {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub detected: bool,
    pub tokens_supported: bool,
    pub note: Option<String>,
    pub accounts: Vec<AccountStatus>,
}

fn usage(conn: &Connection, provider: &str, account: Option<&str>) -> (i64, Option<i64>) {
    let q = match account {
        Some(_) => "SELECT COUNT(*), MAX(ts) FROM events WHERE provider=?1 AND account=?2",
        None => "SELECT COUNT(*), MAX(ts) FROM events WHERE provider=?1 AND ?2 IS NULL",
    };
    conn.query_row(q, rusqlite::params![provider, account], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap_or((0, None))
}

fn read_json(p: &Path) -> Option<serde_json::Value> {
    serde_json::from_str(&std::fs::read_to_string(p).ok()?).ok()
}

pub fn status(conn: &Connection, cfg: &Config) -> Vec<ProviderStatus> {
    let on = |p: &str| !cfg.disabled_providers.iter().any(|d| d == p);
    let mut out = Vec::new();

    // Claude Code: one account per config dir.
    let claude_accounts: Vec<AccountStatus> = cfg
        .claude_accounts
        .iter()
        .map(|a| {
            let creds = read_json(&a.dir.join(".credentials.json"));
            let oauth = creds.as_ref().map(|c| c["claudeAiOauth"].clone()).filter(|o| !o.is_null());
            let login = if oauth.is_some() || cfg!(target_os = "macos") { "ok" } else { "missing" };
            let (events, last) = usage(conn, "claude", Some(&a.label));
            AccountStatus {
                label: a.label.clone(),
                path: a.dir.display().to_string(),
                found: a.dir.join("projects").exists(),
                login: login.into(),
                plan: oauth.and_then(|o| o["subscriptionType"].as_str().map(String::from)),
                events,
                last,
                removable: true,
            }
        })
        .collect();
    out.push(ProviderStatus {
        id: "claude".into(),
        name: "Claude Code".into(),
        enabled: on("claude"),
        detected: !claude_accounts.is_empty(),
        tokens_supported: true,
        note: None,
        accounts: claude_accounts,
    });

    // Codex: one account per CODEX_HOME folder.
    let codex: Vec<AccountStatus> = cfg
        .codex_list()
        .into_iter()
        .map(|a| {
            let auth = read_json(&a.dir.join("auth.json"));
            let (events, last) = usage(conn, "codex", Some(&a.label));
            AccountStatus {
                label: a.label.clone(),
                path: a.dir.display().to_string(),
                found: a.dir.join("sessions").exists(),
                login: match &auth {
                    Some(x) if x["tokens"]["access_token"].is_string() => "ok".into(),
                    Some(_) => "api-key".into(),
                    None => "missing".into(),
                },
                plan: None,
                events,
                last,
                removable: true,
            }
        })
        .collect();
    out.push(ProviderStatus {
        id: "codex".into(),
        name: "Codex".into(),
        enabled: on("codex"),
        detected: codex.iter().any(|a| a.found),
        tokens_supported: true,
        note: None,
        accounts: codex,
    });

    // Copilot CLI
    let ch = cfg.copilot_home();
    let (events, last) = usage(conn, "copilot", Some("copilot"));
    out.push(ProviderStatus {
        id: "copilot".into(),
        name: "GitHub Copilot".into(),
        enabled: on("copilot"),
        detected: ch.join("session-store.db").exists(),
        tokens_supported: true,
        note: Some("Token counts come from the Copilot CLI. Copilot in editors only reports premium requests.".into()),
        accounts: vec![AccountStatus {
            label: "copilot".into(),
            path: ch.display().to_string(),
            found: ch.join("session-store.db").exists(),
            login: "ok".into(),
            plan: None,
            events,
            last,
            removable: false,
        }],
    });

    // opencode: accounts are its model providers.
    let db = cfg.opencode_db();
    let mut oc: Vec<AccountStatus> = conn
        .prepare("SELECT account, COUNT(*), MAX(ts) FROM events WHERE provider='opencode' GROUP BY account")
        .and_then(|mut st| {
            st.query_map([], |r| {
                Ok(AccountStatus {
                    label: r.get(0)?,
                    path: db.display().to_string(),
                    found: true,
                    login: "ok".into(),
                    plan: None,
                    events: r.get(1)?,
                    last: r.get(2)?,
                    removable: false,
                })
            })
            .map(|rows| rows.filter_map(|r| r.ok()).collect())
        })
        .unwrap_or_default();
    if oc.is_empty() {
        oc.push(AccountStatus {
            label: "opencode".into(),
            path: db.display().to_string(),
            found: db.exists(),
            login: "ok".into(),
            plan: None,
            events: 0,
            last: None,
            removable: false,
        });
    }
    out.push(ProviderStatus {
        id: "opencode".into(),
        name: "opencode".into(),
        enabled: on("opencode"),
        detected: db.exists(),
        tokens_supported: true,
        note: None,
        accounts: oc,
    });

    // Gemini via Antigravity: one "account" per Antigravity variant (cli / ide).
    let roots = crate::collectors::antigravity::roots();
    let mut ga: Vec<AccountStatus> = roots
        .iter()
        .map(|(variant, dir)| {
            let (events, last) = usage(conn, "gemini", Some(variant));
            AccountStatus {
                label: variant.clone(),
                path: dir.display().to_string(),
                found: true,
                login: "ok".into(),
                plan: None,
                events,
                last,
                removable: false,
            }
        })
        .collect();
    ga.dedup_by(|a, b| a.label == b.label);
    out.push(ProviderStatus {
        id: "gemini".into(),
        name: "Gemini (Antigravity)".into(),
        enabled: on("gemini"),
        detected: !ga.is_empty(),
        tokens_supported: true,
        note: Some("Read from Antigravity's local conversation databases. Plan limits aren't available yet.".into()),
        accounts: ga,
    });
    out
}

/// Latest GitHub release, compared with this build.
#[derive(Debug, Serialize)]
pub struct UpdateInfo {
    pub current: String,
    pub latest: Option<String>,
    pub url: Option<String>,
    pub newer: bool,
    pub error: Option<String>,
}

pub fn check_update(repo: &str, current: &str) -> UpdateInfo {
    let url = format!("https://api.github.com/repos/{repo}/releases/latest");
    let res = ureq::get(&url)
        .set("User-Agent", "tallyho")
        .set("Accept", "application/vnd.github+json")
        .timeout(std::time::Duration::from_secs(10))
        .call();
    match res {
        Ok(r) => {
            let v: serde_json::Value = r.into_json().unwrap_or_default();
            let tag = v["tag_name"].as_str().map(|t| t.trim_start_matches('v').to_string());
            let newer = tag.as_deref().map(|t| version_gt(t, current)).unwrap_or(false);
            UpdateInfo {
                current: current.into(),
                latest: tag,
                url: v["html_url"].as_str().map(String::from),
                newer,
                error: None,
            }
        }
        Err(ureq::Error::Status(404, _)) => UpdateInfo {
            current: current.into(),
            latest: None,
            url: None,
            newer: false,
            error: Some("No releases published yet.".into()),
        },
        Err(_) => UpdateInfo {
            current: current.into(),
            latest: None,
            url: None,
            newer: false,
            error: Some("Couldn't reach GitHub. Check your connection and try again.".into()),
        },
    }
}

fn version_gt(a: &str, b: &str) -> bool {
    let p = |s: &str| s.split(['.', '-']).map(|x| x.parse::<u64>().unwrap_or(0)).collect::<Vec<_>>();
    p(a) > p(b)
}

/// Remembers GitHub lookups in the data folder: the anonymous API allows 60
/// requests an hour per network, so show the last good value when it says no.
fn cached(key: &str, max_age_secs: u64, fetch: impl FnOnce() -> Option<serde_json::Value>) -> Option<serde_json::Value> {
    let path = crate::paths::data_dir().join("github-cache.json");
    let mut cache: serde_json::Map<String, serde_json::Value> =
        std::fs::read_to_string(&path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let now = crate::model::now_ms();
    if let Some(e) = cache.get(key) {
        if now - e["at"].as_i64().unwrap_or(0) < (max_age_secs * 1000) as i64 {
            return Some(e["v"].clone());
        }
    }
    match fetch() {
        Some(v) => {
            cache.insert(key.into(), serde_json::json!({ "at": now, "v": v }));
            let _ = std::fs::write(&path, serde_json::Value::Object(cache).to_string());
            Some(v)
        }
        None => cache.get(key).map(|e| e["v"].clone()),
    }
}

pub fn repo_stars(repo: &str) -> Option<u64> {
    cached("stars", 3600, || fetch_stars(repo).map(serde_json::Value::from)).and_then(|v| v.as_u64())
}

fn fetch_stars(repo: &str) -> Option<u64> {
    let v: serde_json::Value = ureq::get(&format!("https://api.github.com/repos/{repo}"))
        .set("User-Agent", "tallyho")
        .timeout(std::time::Duration::from_secs(8))
        .call()
        .ok()?
        .into_json()
        .ok()?;
    v["stargazers_count"].as_u64()
}

/// Public contributors of the repo (bots and AI assistants left out).
pub fn repo_contributors(repo: &str) -> Vec<serde_json::Value> {
    cached("contributors", 6 * 3600, || {
        let list = fetch_contributors(repo);
        (!list.is_empty()).then(|| serde_json::Value::Array(list))
    })
    .and_then(|v| v.as_array().cloned())
    .unwrap_or_default()
}

fn fetch_contributors(repo: &str) -> Vec<serde_json::Value> {
    let Ok(resp) = ureq::get(&format!("https://api.github.com/repos/{repo}/contributors?per_page=30"))
        .set("User-Agent", "tallyho")
        .timeout(std::time::Duration::from_secs(8))
        .call()
    else {
        return vec![];
    };
    let list: Vec<serde_json::Value> = resp.into_json().unwrap_or_default();
    list.into_iter()
        .filter(|c| {
            let login = c["login"].as_str().unwrap_or("").to_lowercase();
            c["type"].as_str() != Some("Bot") && !login.contains("claude") && !login.ends_with("[bot]")
        })
        .map(|c| serde_json::json!({ "login": c["login"], "avatar": c["avatar_url"], "url": c["html_url"] }))
        .collect()
}
