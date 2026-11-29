<div align="center">
  <img src="docs/logo.png" alt="Tallyho Logo" width="160">
  <h1>Tallyho</h1>
  <p>A small, local-first desktop app that tracks every token you spend across Claude Code, Codex, Gemini, Copilot and opencode.<br> All your accounts and computers in one place, and it tells you when your limits come back.</p>

[![Download](https://img.shields.io/github/v/release/flodlol/tallyho?style=flat-square&label=Download&color=brightgreen)](https://github.com/flodlol/tallyho/releases/latest) [![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg?style=flat-square)](LICENSE) [![Tauri](https://img.shields.io/badge/Tauri-2-24C8DB?style=flat-square&logo=tauri)](https://tauri.app/) [![Windows | macOS](https://img.shields.io/badge/Windows%20%7C%20macOS-desktop-blue?style=flat-square)](#getting-started) [![No Tracking](https://img.shields.io/badge/No-Tracking-red?style=flat-square)](#privacy)

</div>

---

## What is this?

If you pay for a few AI coding subscriptions, you end up juggling them. Which account still has room? When does the 5-hour window come back? How much did this week actually burn, and on which project?

Tallyho reads the logs those tools already write to your computer, keeps the history, and shows it all in one window, plus a widget and an optional tray or menu bar item.

<br>

<div align="center">
  <img src="docs/screenshot.png" alt="Tallyho overview" width="820">
</div>

<br>

---

## Why This Exists

I kept switching between accounts and tools without knowing where I stood:

- **The CLIs?** Each one shows its own numbers, somewhere different, for one account at a time.
- **Usage pages?** A browser tab per provider, none of them showing history or usage per project.
- **Existing trackers?** Most cover one tool, or upload your data to a server.

I wanted one place that reads what's already on my computer, remembers it, and tells me when a limit resets. So I built it.

No accounts. No uploads. No tracking.

---

## Features

- **Limits and resets** — 5-hour, weekly and premium-request windows for every account, sorted by what comes back first
- **Notifications** — At 90%, when a limit is full, and when one you used resets
- **Full history** — The first run imports everything still on disk and keeps it after the tools delete old logs
- **Sessions** — Each conversation with its first prompt, project, branch, token mix and output speed
- **Projects and models** — Usage grouped by GitHub repo and by model
- **API value** — What your usage would cost at list prices, using the price of the day it happened. Click any amount to blur them all
- **Multiple accounts** — Claude (incl. ccam profiles) and Codex accounts are found automatically
- **All your devices** — Link computers over Wi-Fi with a 6-digit code; usage and limits sync directly between them, encrypted
- **Widgets** — Windows 11 Widget Board and macOS desktop widgets
- **Updates itself** — Signed updates with one click; macOS builds are notarized by Apple
- **Light and dark** — Follows your system

### Supported tools

| Tool | Usage | Limits & resets | Multiple accounts |
|------|:-----:|:---------------:|:-----------------:|
| Claude Code | ✅ | ✅ | ✅ |
| Codex | ✅ | ✅ | ✅ |
| GitHub Copilot CLI | ✅ | ✅ | — |
| opencode | ✅ | ✅ | — |
| Gemini (Antigravity) | ✅ | — | — |

---

## Getting Started

### Download

Grab the latest build from [Releases](https://github.com/flodlol/tallyho/releases/latest):

- **Windows** — `Tallyho_x.y.z_x64-setup.exe`
- **macOS** — the `.dmg` for your Mac (Apple Silicon: `aarch64`, Intel: `x64`)

Tallyho finds your accounts on first launch.

### Widgets

**macOS:** right-click the desktop → **Edit Widgets** → Tallyho. Choose between the Dock and the menu bar under Settings → This device.

**Windows 11:** needs Developer Mode (Settings → System → For developers) and the .NET 8 SDK:

```powershell
widgets\windows\install-widget.ps1          # build + register
widgets\windows\install-widget.ps1 -Uninstall
```

Then open the Widget Board (Win+W) → **+** → Tallyho.

### Run it locally

```bash
# Clone the repo
git clone https://github.com/flodlol/tallyho.git
cd tallyho

# Start the app
cargo run -p tallyho

# Or the command-line companion
cargo run -p tally -- summary      # also: limits | sessions | projects | models | prices
```

### Build for production

```bash
cd app
npm ci
npx tauri build
```

Needs Rust stable and Node 22 (plus the MSVC build tools on Windows).

---

## How It Works

Tallyho is a Rust core with a plain HTML/CSS/JS interface, wrapped in Tauri. No frontend framework and no chart library; every chart is drawn by hand in pixel cells.

### Architecture

```
crates/core      --> collectors, SQLite store, pricing, limits, device sync, notifications
crates/cli       --> `tally` command-line companion
app/src-tauri    --> window, tray / menu bar, updater
app/ui           --> the dashboard
widgets/windows  --> Widget Board provider (C#, Windows App SDK)
widgets/macos    --> WidgetKit extension (SwiftUI)
```

### Where the numbers come from

| Tool | Usage | Limits |
|------|-------|--------|
| Claude Code | `~/.claude/projects/**/*.jsonl` (+ other config folders), `stats-cache.json` | Anthropic OAuth usage endpoint |
| Codex | `~/.codex/sessions/**`, archived sessions | ChatGPT usage endpoint, rate limits in its logs |
| Gemini (Antigravity) | `~/.gemini/antigravity*/conversations/*.db` | — |
| Copilot CLI | `~/.copilot/session-store.db` | GitHub Copilot quota endpoint (`gh auth token`) |
| opencode | `~/.local/share/opencode/opencode.db` | Limit messages in its logs |

Logs are read incrementally (byte offsets for JSONL, row cursors for SQLite), deduplicated, and stored in a local SQLite database. Limits use the logins the tools already saved. Tallyho only reads them and never refreshes them, so it can't log a tool out.

### Costs

"API value" uses the public [LiteLLM](https://github.com/BerriAI/litellm) price list. It shows what your usage would cost at list prices, not what your plan costs. Each call keeps the price of its own day, so later price changes never rewrite history.

### Linking devices

Computers running Tallyho find each other on your local network. Linking is a key exchange you confirm by checking the same 6-digit code on both screens; after that, every sync is signed and encrypted with that key. A shared folder you already sync is the alternative.

---

## Tech Stack

| Category | Technology |
|----------|------------|
| App | Tauri 2 |
| Core | Rust, SQLite (rusqlite) |
| UI | HTML, CSS, JavaScript (no framework) |
| Font | Departure Mono |
| Windows widget | C#, Windows App SDK, Adaptive Cards |
| macOS widget | Swift, WidgetKit |

---

## Privacy

This is a big one. **Your usage never leaves your computers.**

- No accounts
- No analytics or telemetry
- No server in between your devices

The only network calls are the providers' own usage endpoints (with your existing logins), the price list, the update check, and GitHub for the star count on the About page.

---

## Contributing

Contributions are welcome and appreciated! Whether it's fixing a typo, supporting a new tool, or just reporting a bug. All help is valued.

### Ways to contribute

- **Bug reports** — Numbers don't match what a tool shows? Open an issue
- **New tools** — Add a collector in `crates/core/src/collectors/`
- **Linux** — The core runs there already; the app needs packaging and testing
- **Design feedback** — Suggestions for better UX are great too

### To submit a PR

1. Fork the repo
2. Create a branch (`git checkout -b my-feature`)
3. Make your changes
4. Run `cargo test -p tallyho-core -p tally` to check for issues
5. Commit and push
6. Open a pull request

See [CONTRIBUTING.md](CONTRIBUTING.md) for more. No contribution is too small. Even fixing a single typo helps.

---

## License

MIT — do whatever you want with it.

---

## Acknowledgments

- [ccusage](https://github.com/ryoppippi/ccusage) for log formats and the Antigravity notes
- [proxypal](https://github.com/heyhuynhgiabuu/proxypal) for usage-endpoint details
- [LiteLLM](https://github.com/BerriAI/litellm) for model prices
- [Departure Mono](https://github.com/rektdeckard/departure-mono) for the pixel typeface
- Everyone who's given feedback or contributed

---

<div align="center">
  Made by <a href="https://flodol.dev">flodol.dev</a><br/>
  If you find this useful, a star on GitHub would be nice. ⭐ <br/>
  Thanks for checking it out! ❤️
  <br/>
  <a href="https://github.com/sponsors/flodlol">Sponsor this project</a>
</div>
