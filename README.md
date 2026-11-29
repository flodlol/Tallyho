<div align="center">
  <img src="docs/logo.png" alt="Tallyho logo" width="120">
  <h1>Tallyho</h1>
  <p>A small, local-first desktop app that keeps a running tally of every token you spend<br> across Claude Code, Codex, Gemini, Copilot and opencode, and tells you when your limits come back.</p>

[![Download](https://img.shields.io/github/v/release/flodlol/tallyho?style=flat-square&label=Download&color=brightgreen)](https://github.com/flodlol/tallyho/releases/latest) [![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg?style=flat-square)](LICENSE) [![Tauri](https://img.shields.io/badge/Tauri-2-24C8DB?style=flat-square&logo=tauri)](https://tauri.app/) [![Windows | macOS](https://img.shields.io/badge/Windows%20%7C%20macOS-desktop-blue?style=flat-square)](#install) [![100% Local](https://img.shields.io/badge/100%25-Local-red?style=flat-square)](#privacy)

</div>

---

## What is this?

If you pay for several AI coding subscriptions (two Claude accounts, Codex, Gemini, Copilot, opencode...) you end up juggling them: which one still has room, when does the 5-hour window come back, how much did this week actually burn? Tallyho answers that at a glance, from your tray or menu bar, with a dashboard behind it for the details.

<br>

<div align="center">
  <img src="docs/screenshot.png" alt="Tallyho overview" width="820">
</div>

<br>

---

## Why This Exists

I kept switching between accounts and tools without knowing where I stood:

- **The CLIs?** Each one shows its own numbers, somewhere different, for one account at a time.
- **Usage pages?** A browser tab per provider, none of them showing history or tokens per project.
- **Existing trackers?** Most cover one tool, or upload your data to a server.

I wanted one place that reads what is already on my computer, remembers it, and tells me when a limit resets. So I built it.

No accounts. No uploads. No tracking.

---

## Features

- **Resets first** — Live 5-hour, weekly and premium-request windows per account, with a "next reset" countdown
- **Notifications** — When a limit hits 90%, when it is full, and when a limit you used comes back
- **Full history** — The first run imports everything still on disk and keeps it after the tools clean up their logs
- **Sessions** — Every conversation with its first prompt, project, git branch, token mix, calls over time and output speed
- **Projects and models** — Usage grouped by GitHub `owner/repo` and by model, valued at public API prices
- **Activity** — A year of daily usage, a week × hour grid, streaks, and where your tokens went
- **Multiple accounts** — Claude (incl. ccam profiles) and Codex accounts are found automatically
- **All your devices** — Link your computers over Wi-Fi once (compare a 6-digit code); they share usage whenever they are on the same network
- **Widgets** — Windows 11 Widget Board and macOS desktop widgets, plus a tray / menu-bar total
- **Updates itself** — Signed updates from GitHub releases, installed with one click
- **Add past usage** — Type in usage Tallyho can't see, like from before you installed it
- **Light and dark** — Follows your system

---

## Install

Grab the latest build from [Releases](https://github.com/flodlol/tallyho/releases/latest):

- **Windows** — run `Tallyho_x.y.z_x64-setup.exe`
- **macOS** — open the `.dmg` for your Mac (Apple Silicon: `aarch64`, Intel: `x64`). The app isn't notarized yet: right-click → Open the first time.

### Windows 11 widget

Needs Developer Mode (Settings → System → For developers). From a clone with the .NET 8 SDK:

```powershell
widgets\windows\install-widget.ps1          # build + register
widgets\windows\install-widget.ps1 -Uninstall
```

Then open the Widget Board (Win+W) → **+** → Tallyho → "Token usage".

### macOS widget

Signed releases include the widget: right-click the desktop → **Edit Widgets** → Tallyho. Tallyho lives in the menu bar and, if you like, the Dock (Settings → This device).

Releases are built, signed and notarized by GitHub Actions from reviewed `main` commits; see [RELEASING.md](RELEASING.md) for the process and how the signing credentials are protected.

--------|-----------|
| `APPLE_TEAM_ID` | Your 10-character Team ID |
| `APPLE_CERTIFICATE` | Your **Developer ID Application** certificate exported as `.p12`, base64-encoded |
| `APPLE_CERTIFICATE_PASSWORD` | The password you gave the `.p12` |
| `APPLE_SIGNING_IDENTITY` | e.g. `Developer ID Application: Your Name (TEAMID)` |
| `APPLE_ID` | Your Apple ID email (for notarization) |
| `APPLE_PASSWORD` | An app-specific password from account.apple.com |

---

## Build it yourself

```bash
# Clone the repo
git clone https://github.com/flodlol/tallyho.git
cd tallyho

# Run the app
cargo run -p tallyho

# Or the command-line companion
cargo run -p tally -- summary      # also: limits | sessions | projects | models | prices
```

Installers: `cd app && npm install && npx tauri build` (Rust stable; MSVC build tools on Windows).

---

## How It Works

Tallyho is a **Tauri 2** app: a Rust core and a framework-free HTML/CSS/JS interface (no chart library; every chart is drawn as pixel cells).

### Architecture

```
crates/core      --> collectors, SQLite store, pricing, limits, sync, notifications
crates/cli       --> `tally` command-line companion
app/src-tauri    --> tray / menu bar, window, updater
app/ui           --> the dashboard
widgets/windows  --> Widget Board provider (C#, Windows App SDK)
widgets/macos    --> WidgetKit extension (SwiftUI)
```

### Where the numbers come from

| Tool | Usage | Limits |
|------|-------|--------|
| Claude Code | `~/.claude/projects/**/*.jsonl` (+ other config folders), `stats-cache.json` | Anthropic OAuth usage endpoint |
| Codex | `~/.codex/sessions/**`, archived sessions | ChatGPT usage endpoint (+ rate limits in its logs) |
| Gemini (Antigravity) | `~/.gemini/antigravity*/conversations/*.db` | — |
| Copilot CLI | `~/.copilot/session-store.db` | GitHub Copilot quota endpoint (token from `gh auth token`) |
| opencode | `~/.local/share/opencode/opencode.db` | opencode Go limit messages in its logs |

Logs are read incrementally (byte offsets for JSONL, row cursors for SQLite), deduplicated, and stored in a local SQLite database. Limits use the logins the tools already saved; Tallyho only reads them and never refreshes them, so it can't log a tool out.

### Costs

"API value" uses the public [LiteLLM](https://github.com/BerriAI/litellm) price list. It shows what your usage would cost at list prices, not what your plan costs. Each call is valued at the price of its own day and keeps that value, so later price changes never rewrite history. Click any amount to blur them all, e.g. when sharing your screen.

---

## Privacy

**Your usage never leaves your computer.**

- No accounts, no analytics, no telemetry
- The only network calls are the providers' own usage endpoints (with your existing logins), the price list, and the update check
- Devices link directly over your local network: linking is a key exchange confirmed with a code on both screens, and every sync is signed and encrypted with that key. A shared folder you already sync is the alternative.

---

## Contributing

Contributions are welcome! Bug reports, ideas for more tools to support, design feedback and pull requests all help.

1. Fork the repo
2. Create a branch (`git checkout -b my-feature`)
3. Make your changes (`cargo test -p tallyho-core` should pass)
4. Commit and push
5. Open a pull request

---

## License

MIT — do whatever you want with it.

---

## Acknowledgments

- [ccusage](https://github.com/ryoppippi/ccusage) for log formats and the Antigravity format notes
- [proxypal](https://github.com/heyhuynhgiabuu/proxypal) for usage-endpoint details
- [LiteLLM](https://github.com/BerriAI/litellm) for model prices
- [Departure Mono](https://github.com/rektdeckard/departure-mono) for the pixel typeface

---

<div align="center">
  Made by <a href="https://flodol.dev">flodol.dev</a><br/>
  If you find this useful, a star on GitHub would be nice. ⭐<br/>
  Thanks for checking it out! ❤️
</div>
