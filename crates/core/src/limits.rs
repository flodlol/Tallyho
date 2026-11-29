//! Live plan limits from each provider's usage endpoint, authenticated with
//! the login the CLI already stored. Tokens are only read, never refreshed:
//! refreshing would rotate the CLI's refresh token and log it out. When a
//! token has expired, using the CLI once refreshes it.
//!
//! Endpoints and headers follow heyhuynhgiabuu/proxypal (MIT) and CodexBar,
//! checked against live responses.

use crate::collectors::codex::window_label;
use crate::config::{ClaudeAccount, Config};
use crate::model::{now_ms, parse_iso_ms, Limit};
use serde_json::Value;
use std::time::Duration;

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new().timeout(Duration::from_secs(15)).build()
}

/// Error text that says what happened and how to fix it. `cli` is the
/// command that refreshes this provider's login.
fn http_err(e: ureq::Error, cli: &str) -> String {
    match e {
        ureq::Error::Status(429, _) => {
            "Usage API is rate limiting us. Nothing to do: it retries by itself in 5 minutes.".into()
        }
        ureq::Error::Status(401 | 403, _) => {
            format!("Login was rejected. Fix: run `{cli}` once with this account so it refreshes its login, then press Refresh.")
        }
        ureq::Error::Status(c, _) => format!("Usage API returned HTTP {c}. Usually temporary; it retries in 5 minutes."),
        ureq::Error::Transport(_) => "Can't reach the usage API. Check your internet connection; it retries in 5 minutes.".into(),
    }
}

fn err(provider: &str, account: &str, msg: String) -> Limit {
    Limit {
        provider: provider.into(),
        account: account.into(),
        key: "_status".into(),
        label: "status".into(),
        used_percent: 0.0,
        resets_at: None,
        detail: None,
        fetched_at: now_ms(),
        error: Some(msg),
    }
}

pub fn fetch_all(cfg: &Config) -> Vec<Limit> {
    let mut out = Vec::new();
    for acc in &cfg.claude_accounts {
        out.extend(claude(acc));
    }
    for a in cfg.codex_list() {
        out.extend(codex(&a.dir, &a.label));
    }
    out.extend(copilot(&cfg.copilot_token_command));
    out
}

// ---------------------------------------------------------------- Claude

fn claude_token(acc: &ClaudeAccount) -> Result<(String, Option<i64>, Option<String>), String> {
    #[allow(unused_mut)]
    let mut json: Option<Value> = std::fs::read_to_string(acc.dir.join(".credentials.json"))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok());
    #[cfg(target_os = "macos")]
    if json.as_ref().and_then(|j| j.get("claudeAiOauth")).is_none() {
        json = macos_keychain_claude(acc);
    }
    let j = json.ok_or("No Claude login found for this account")?;
    let o = &j["claudeAiOauth"];
    let tok = o["accessToken"].as_str().ok_or("This account uses an API key, which has no plan limits")?;
    Ok((tok.to_string(), o["expiresAt"].as_i64(), o["subscriptionType"].as_str().map(String::from)))
}

#[cfg(target_os = "macos")]
fn macos_keychain_claude(acc: &ClaudeAccount) -> Option<Value> {
    // Default config dir uses the plain service name; custom dirs get a
    // suffixed service. Try the plain one, then any "Claude Code-credentials*".
    let read = |svc: &str| -> Option<Value> {
        let out = std::process::Command::new("security")
            .args(["find-generic-password", "-s", svc, "-w"])
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        serde_json::from_slice(&out.stdout).ok()
    };
    let is_default = acc.dir == crate::paths::home().join(".claude");
    if is_default {
        return read("Claude Code-credentials");
    }
    let dump = std::process::Command::new("security").arg("dump-keychain").output().ok()?;
    let text = String::from_utf8_lossy(&dump.stdout);
    for line in text.lines() {
        if let Some(i) = line.find("\"Claude Code-credentials-") {
            let svc = line[i + 1..].split('"').next()?;
            if let Some(v) = read(svc) {
                return Some(v);
            }
        }
    }
    None
}

pub fn claude(acc: &ClaudeAccount) -> Vec<Limit> {
    let label = acc.label.clone();
    let (token, expires, plan) = match claude_token(acc) {
        Ok(x) => x,
        Err(e) => return vec![err("claude", &label, format!("{e}. Fix: run `claude` and log in with this account."))],
    };
    if expires.map(|e| e < now_ms()).unwrap_or(false) {
        return vec![err("claude", &label, "Login expired. Fix: run `claude` once with this account (it refreshes the login), then press Refresh.".into())];
    }
    let resp = agent()
        .get("https://api.anthropic.com/api/oauth/usage")
        .set("Authorization", &format!("Bearer {token}"))
        .set("anthropic-beta", "oauth-2025-04-20")
        .set("User-Agent", "tallyho")
        .call();
    let body: Value = match resp {
        Ok(r) => r.into_json().unwrap_or_default(),
        Err(e) => return vec![err("claude", &label, http_err(e, "claude"))],
    };
    let now = now_ms();
    let windows = [
        ("five_hour", "5h", "5-hour"),
        ("seven_day", "weekly", "Weekly"),
        ("seven_day_opus", "weekly-opus", "Weekly Opus"),
        ("seven_day_sonnet", "weekly-sonnet", "Weekly Sonnet"),
    ];
    let mut out = Vec::new();
    for (field, key, name) in windows {
        let w = &body[field];
        if w.is_null() {
            continue;
        }
        out.push(Limit {
            provider: "claude".into(),
            account: label.clone(),
            key: key.into(),
            label: name.into(),
            used_percent: w["utilization"].as_f64().unwrap_or(0.0),
            resets_at: w["resets_at"].as_str().and_then(parse_iso_ms),
            detail: plan.clone().map(|p| format!("{p} plan")),
            fetched_at: now,
            error: None,
        });
    }
    let x = &body["extra_usage"];
    if x["is_enabled"].as_bool() == Some(true) {
        out.push(Limit {
            provider: "claude".into(),
            account: label.clone(),
            key: "extra".into(),
            label: "Extra usage".into(),
            used_percent: x["utilization"].as_f64().unwrap_or(0.0),
            resets_at: None,
            detail: x["used_credits"].as_f64().map(|c| format!("{c} credits used")),
            fetched_at: now,
            error: None,
        });
    }
    out
}

// ---------------------------------------------------------------- Codex

pub fn codex(home: &std::path::Path, label: &str) -> Vec<Limit> {
    let auth: Option<Value> = std::fs::read_to_string(home.join("auth.json"))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok());
    let Some(auth) = auth else { return vec![] };
    let Some(token) = auth["tokens"]["access_token"].as_str() else {
        return vec![err("codex", label, "Codex uses an API key, which has no plan limits. Fix: run `codex login` and sign in with ChatGPT to see limits.".into())];
    };
    let mut req = agent()
        .get("https://chatgpt.com/backend-api/wham/usage")
        .set("Authorization", &format!("Bearer {token}"))
        .set("User-Agent", "tallyho");
    if let Some(a) = auth["tokens"]["account_id"].as_str() {
        req = req.set("ChatGPT-Account-Id", a);
    }
    let body: Value = match req.call() {
        Ok(r) => r.into_json().unwrap_or_default(),
        Err(e) => return vec![err("codex", label, http_err(e, "codex"))],
    };
    let plan = body["plan_type"].as_str().map(|p| format!("{p} plan"));
    let now = now_ms();
    let mut out = Vec::new();
    for w in ["primary_window", "secondary_window"] {
        let x = &body["rate_limit"][w];
        if x.is_null() {
            continue;
        }
        let (key, label) = window_label(x["limit_window_seconds"].as_i64().unwrap_or(0) / 60);
        out.push(Limit {
            provider: "codex".into(),
            account: label.to_string(),
            key: key.into(),
            label: label.into(),
            used_percent: x["used_percent"].as_f64().unwrap_or(0.0),
            resets_at: x["reset_at"].as_i64().map(|s| s * 1000),
            detail: plan.clone(),
            fetched_at: now,
            error: None,
        });
    }
    out
}

// ---------------------------------------------------------------- Copilot

fn run_token_command(cmd: &str) -> Option<String> {
    if let Ok(t) = std::env::var("GH_TOKEN").or_else(|_| std::env::var("GITHUB_TOKEN")) {
        return Some(t);
    }
    let mut parts = cmd.split_whitespace();
    let prog = parts.next()?;
    let mut c = std::process::Command::new(prog);
    c.args(parts);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let out = c.output().ok()?;
    let t = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (!t.is_empty()).then_some(t)
}

pub fn copilot(token_cmd: &str) -> Vec<Limit> {
    let Some(token) = run_token_command(token_cmd) else {
        return vec![err("copilot", "copilot", "No GitHub login found. Fix: install the GitHub CLI and run `gh auth login`, then press Refresh.".into())];
    };
    let body: Value = match agent()
        .get("https://api.github.com/copilot_internal/user")
        .set("Authorization", &format!("token {token}"))
        .set("Accept", "application/json")
        .set("User-Agent", "tallyho")
        .set("X-Github-Api-Version", "2025-04-01")
        .call()
    {
        Ok(r) => r.into_json().unwrap_or_default(),
        Err(e) => return vec![err("copilot", "copilot", http_err(e, "gh auth login"))],
    };
    let resets = body["quota_reset_date_utc"]
        .as_str()
        .and_then(parse_iso_ms)
        .or_else(|| {
            body["quota_reset_date"].as_str().and_then(|d| parse_iso_ms(&format!("{d}T00:00:00Z")))
        });
    let plan = body["copilot_plan"].as_str().unwrap_or("copilot");
    let now = now_ms();
    let mut out = Vec::new();
    let snaps = &body["quota_snapshots"];
    for (field, key, label) in [
        ("premium_interactions", "premium", "Premium requests"),
        ("chat", "chat", "Chat"),
        ("completions", "completions", "Completions"),
    ] {
        let q = &snaps[field];
        if q.is_null() || q["unlimited"].as_bool() == Some(true) {
            continue;
        }
        let remaining_pct = q["percent_remaining"].as_f64().unwrap_or(100.0);
        let ent = q["entitlement"].as_f64().unwrap_or(0.0);
        let rem = q["remaining"].as_f64().unwrap_or(0.0);
        out.push(Limit {
            provider: "copilot".into(),
            account: "copilot".into(),
            key: key.into(),
            label: label.into(),
            used_percent: (100.0 - remaining_pct).clamp(0.0, 100.0),
            resets_at: resets,
            detail: Some(format!("{} / {} used · {plan}", (ent - rem).max(0.0), ent)),
            fetched_at: now,
            error: None,
        });
    }
    out
}
