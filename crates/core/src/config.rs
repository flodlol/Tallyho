use crate::paths;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClaudeAccount {
    pub label: String,
    /// A Claude Code config dir (contains `projects/` and `.credentials.json`).
    pub dir: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Subscription {
    pub name: String,
    /// Provider key this subscription belongs to (claude, codex, copilot, gemini, opencode).
    pub provider: String,
    #[serde(default)]
    pub account: Option<String>,
    #[serde(default)]
    pub price: Option<f64>,
    #[serde(default = "default_currency")]
    pub currency: String,
    /// Any past or future renewal date (YYYY-MM-DD); rolled forward automatically.
    pub renews_on: String,
    /// "monthly" or "yearly".
    #[serde(default = "default_period")]
    pub period: String,
}

fn default_currency() -> String {
    "USD".into()
}
fn default_period() -> String {
    "monthly".into()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceOverride {
    /// USD per million tokens.
    pub input: f64,
    pub output: f64,
    #[serde(default)]
    pub cache_read: Option<f64>,
    #[serde(default)]
    pub cache_write: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MenuBar {
    /// "today" | "week" | "month" | "all"
    #[serde(default = "default_period_today")]
    pub total_period: String,
    /// Limit ids ("provider:account:key") to show in the menu bar / widget.
    /// Empty = show every limit.
    #[serde(default)]
    pub limits: Vec<String>,
}

fn default_period_today() -> String {
    "today".into()
}

impl Default for MenuBar {
    fn default() -> Self {
        Self { total_period: "today".into(), limits: vec![] }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Notifications {
    #[serde(default = "yes")]
    pub enabled: bool,
    /// Warn once per window when a limit reaches this percentage.
    #[serde(default = "default_threshold")]
    pub threshold: u8,
    /// Notify when a limit window resets.
    #[serde(default = "yes")]
    pub resets: bool,
    /// Only announce resets of windows that were at least this full.
    #[serde(default = "default_reset_min")]
    pub reset_min_used: u8,
}

fn default_threshold() -> u8 {
    90
}
fn default_reset_min() -> u8 {
    50
}

impl Default for Notifications {
    fn default() -> Self {
        Self { enabled: true, threshold: 90, resets: true, reset_min_used: 50 }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub device_id: String,
    pub device_name: String,
    /// Folder synced between machines (OneDrive, iCloud Drive, Dropbox, Syncthing).
    #[serde(default)]
    pub sync_dir: Option<PathBuf>,
    #[serde(default)]
    pub claude_accounts: Vec<ClaudeAccount>,
    #[serde(default)]
    pub codex_home: Option<PathBuf>,
    /// Codex accounts, one per CODEX_HOME folder. Empty = the default folder.
    #[serde(default)]
    pub codex_accounts: Vec<ClaudeAccount>,
    #[serde(default)]
    pub copilot_home: Option<PathBuf>,
    #[serde(default)]
    pub opencode_db: Option<PathBuf>,
    /// Command whose stdout is a GitHub token for the Copilot quota API.
    #[serde(default = "default_gh_cmd")]
    pub copilot_token_command: String,
    #[serde(default)]
    pub menubar: MenuBar,
    #[serde(default)]
    pub subscriptions: Vec<Subscription>,
    /// Model-name prefix -> price, applied before LiteLLM prices.
    #[serde(default)]
    pub pricing_overrides: BTreeMap<String, PriceOverride>,
    /// Fetch live limits from provider APIs using the CLIs' stored logins.
    #[serde(default = "yes")]
    pub fetch_limits: bool,
    #[serde(default)]
    pub notifications: Notifications,
    /// Providers the user switched off: claude, codex, copilot, opencode, gemini.
    #[serde(default)]
    pub disabled_providers: Vec<String>,
    /// Detected Claude config dirs the user removed; not re-added by detection.
    #[serde(default)]
    pub ignored_claude_dirs: Vec<PathBuf>,
    /// macOS: also show Tallyho in the Dock (it is always in the menu bar).
    #[serde(default = "yes")]
    pub show_in_dock: bool,
    /// macOS: show the menu bar item (off by default). Windows always has its tray icon.
    #[serde(default)]
    pub show_in_menubar: bool,
}

fn default_gh_cmd() -> String {
    "gh auth token".into()
}
fn yes() -> bool {
    true
}

impl Config {
    pub fn load() -> Config {
        let p = paths::config_path();
        let mut cfg = std::fs::read_to_string(&p)
            .ok()
            .and_then(|s| serde_json::from_str::<Config>(&s).ok())
            .unwrap_or_else(Config::fresh);
        cfg.detect_new_accounts();
        let _ = cfg.save();
        cfg
    }

    pub fn save(&self) -> anyhow::Result<()> {
        let p = paths::config_path();
        let tmp = p.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_string_pretty(self)?)?;
        std::fs::rename(tmp, p)?;
        Ok(())
    }

    fn fresh() -> Config {
        let name = gethostname::gethostname().to_string_lossy().to_string();
        let id = format!(
            "{}-{:08x}",
            sanitize(&name),
            (crate::model::now_ms() as u64 ^ std::process::id() as u64) as u32
        );
        Config {
            device_id: id,
            device_name: name,
            sync_dir: None,
            claude_accounts: vec![],
            codex_home: None,
            codex_accounts: vec![],
            copilot_home: None,
            opencode_db: None,
            copilot_token_command: default_gh_cmd(),
            menubar: MenuBar::default(),
            subscriptions: vec![],
            pricing_overrides: BTreeMap::new(),
            fetch_limits: true,
            notifications: Notifications::default(),
            disabled_providers: vec![],
            ignored_claude_dirs: vec![],
            show_in_dock: true,
            show_in_menubar: false,
        }
    }

    /// Adds Claude config dirs found on disk that aren't configured yet.
    /// Returns the labels that were added.
    pub fn detect_new_accounts(&mut self) -> Vec<String> {
        let canon = |p: &PathBuf| std::fs::canonicalize(p).unwrap_or_else(|_| p.clone());
        let known: Vec<PathBuf> = self
            .claude_accounts
            .iter()
            .map(|a| canon(&a.dir))
            .chain(self.ignored_claude_dirs.iter().map(canon))
            .collect();
        let mut added = Vec::new();
        // Codex: the default home plus any `~/.codex-*` folders.
        let mut codex_found = vec![ClaudeAccount { label: "codex".into(), dir: self.codex_home() }];
        if let Ok(rd) = std::fs::read_dir(paths::home()) {
            for e in rd.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                if let Some(rest) = name.strip_prefix(".codex-").or_else(|| name.strip_prefix(".codex_")) {
                    codex_found.push(ClaudeAccount { label: format!("codex-{rest}"), dir: e.path() });
                }
            }
        }
        for a in codex_found {
            let usable = a.dir.join("sessions").is_dir() || a.dir.join("auth.json").is_file();
            let c = canon(&a.dir);
            if !usable || known.contains(&c) || self.codex_accounts.iter().any(|x| canon(&x.dir) == c) {
                continue;
            }
            added.push(a.label.clone());
            self.codex_accounts.push(a);
        }
        for a in discover_claude_accounts() {
            if known.contains(&canon(&a.dir)) {
                continue;
            }
            let mut label = a.label.clone();
            let mut n = 2;
            while self.claude_accounts.iter().any(|x| x.label == label) {
                label = format!("{}-{n}", a.label);
                n += 1;
            }
            added.push(label.clone());
            self.claude_accounts.push(ClaudeAccount { label, dir: a.dir });
        }
        added
    }

    /// Configured Codex accounts (the default folder when none are set).
    pub fn codex_list(&self) -> Vec<ClaudeAccount> {
        if self.codex_accounts.is_empty() {
            vec![ClaudeAccount { label: "codex".into(), dir: self.codex_home() }]
        } else {
            self.codex_accounts.clone()
        }
    }

    pub fn codex_home(&self) -> PathBuf {
        self.codex_home
            .clone()
            .or_else(|| std::env::var_os("CODEX_HOME").map(PathBuf::from))
            .unwrap_or_else(|| paths::home().join(".codex"))
    }

    pub fn copilot_home(&self) -> PathBuf {
        self.copilot_home
            .clone()
            .unwrap_or_else(|| paths::home().join(".copilot"))
    }

    pub fn opencode_db(&self) -> PathBuf {
        self.opencode_db.clone().unwrap_or_else(|| {
            let xdg = std::env::var_os("XDG_DATA_HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| paths::home().join(".local/share"));
            xdg.join("opencode/opencode.db")
        })
    }
}

fn sanitize(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' })
        .collect()
}

/// Finds Claude Code config dirs: ~/.claude, $CLAUDE_CONFIG_DIR, and ccam profiles.
pub fn discover_claude_accounts() -> Vec<ClaudeAccount> {
    let home = paths::home();
    let mut out: Vec<ClaudeAccount> = Vec::new();
    let mut push = |label: String, dir: PathBuf| {
        if dir.join("projects").is_dir() && !out.iter().any(|a| a.dir == dir) {
            out.push(ClaudeAccount { label, dir });
        }
    };
    push("main".into(), home.join(".claude"));
    // Other `~/.claude-*` style config dirs (common for second accounts).
    if let Ok(rd) = std::fs::read_dir(&home) {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if let Some(rest) = name.strip_prefix(".claude-").or_else(|| name.strip_prefix(".claude_")) {
                push(rest.to_string(), e.path());
            }
        }
    }
    push("main".into(), home.join(".config/claude"));
    // ccam (multi-account manager) profiles, named after the profile.
    for base in [
        home.join(".local/share/ccam/profiles"),
        home.join(".ccam/profiles"),
    ] {
        if let Ok(rd) = std::fs::read_dir(&base) {
            for e in rd.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                push(name, e.path());
            }
        }
    }
    if let Some(d) = std::env::var_os("CLAUDE_CONFIG_DIR") {
        let d = PathBuf::from(d);
        let name = d.file_name().map(|n| n.to_string_lossy().trim_start_matches('.').to_string());
        push(name.unwrap_or_else(|| "custom".into()), d);
    }
    out
}
