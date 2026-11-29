<div align="center">

<img src="docs/logo.png" alt="Tallyho" width="112">

# Tallyho

Token usage, limits and reset times for Claude Code, Codex, Gemini, Copilot and opencode.<br>
All your accounts and computers in one place. Everything stays on your machine.

[![Latest release](https://img.shields.io/github/v/release/flodlol/tallyho?style=flat-square&label=release&color=2f7fd8)](https://github.com/flodlol/tallyho/releases/latest)
[![CI](https://img.shields.io/github/actions/workflow/status/flodlol/tallyho/ci.yml?branch=main&style=flat-square&label=CI)](https://github.com/flodlol/tallyho/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-8a5cd6?style=flat-square)](LICENSE)


[**Download**](https://github.com/flodlol/tallyho/releases/latest) · [Features](#features) · [How it works](#how-it-works) · [Contributing](#contributing) · [Changelog](CHANGELOG.md)

<br>

<img src="docs/screenshot.png" alt="Tallyho dashboard" width="860">

</div>

<br>

## Why

I pay for two Claude accounts, Codex, Copilot and a few others, and kept losing track of them. Which account still has room? When does the 5-hour window come back? What did this week cost, and on which project? Every tool shows its own numbers somewhere else, one account at a time.

Tallyho reads the logs those tools already write to your disk, keeps the history, and puts it all in one window.

## Features

- **Limits and resets.** 5-hour, weekly and premium-request windows for every account, sorted by what comes back first.
- **Notifications** at 90%, when a limit is full, and when one you used resets.
- **Sessions.** Each conversation with its first prompt, repo, branch, token mix and output speed.
- **Projects and models.** Usage grouped by GitHub repo and by model.
- **API value.** What your usage would cost at list prices, using the price of the day it happened. Click any amount to blur them all.
- **Full history.** The first run imports everything still on disk and keeps it after the tools delete old logs.
- **Multiple computers.** Link them over Wi-Fi with a 6-digit code. Usage and limits sync directly between them, encrypted, no server.
- **Widgets** for the Windows 11 Widget Board and macOS, and an optional tray / menu bar item.
- **Updates itself.** macOS builds are signed and notarized.

### Supported tools

| Tool | Usage | Limits & resets | Multiple accounts |
|------|:-----:|:---------------:|:-----------------:|
| Claude Code (incl. ccam profiles) | ✅ | ✅ | ✅ |
| Codex | ✅ | ✅ | ✅ |
| GitHub Copilot CLI | ✅ | ✅ |: |
| opencode | ✅ | ✅ |: |
| Gemini (Antigravity) | ✅ |: |: |

Using something else? [Open an issue](https://github.com/flodlol/tallyho/issues/new/choose), or add it yourself (see [Contributing](#contributing)).

## Install

| Platform | Download |
|----------|----------|
| **Windows 10/11** | [`Tallyho_x.y.z_x64-setup.exe`](https://github.com/flodlol/tallyho/releases/latest) |
| **macOS, Apple Silicon** | [`Tallyho_x.y.z_aarch64.dmg`](https://github.com/flodlol/tallyho/releases/latest) |
| **macOS, Intel** | [`Tallyho_x.y.z_x64.dmg`](https://github.com/flodlol/tallyho/releases/latest) |

It finds your accounts on first launch.

<details>
<summary><b>Widgets</b></summary>

<br>

**macOS:** included. Right-click the desktop → **Edit Widgets** → Tallyho. Choose between Dock and menu bar under Settings → This device.

**Windows 11:** needs Developer Mode (Settings → System → For developers) and the .NET 8 SDK:

```powershell
widgets\windows\install-widget.ps1            # build + register
widgets\windows\install-widget.ps1 -Uninstall
```

Then open the Widget Board (<kbd>Win</kbd>+<kbd>W</kbd>) → **+** → Tallyho.

</details>

## How it works

Tallyho is a [Tauri 2](https://tauri.app) app: a Rust core and a plain HTML/CSS/JS interface. No frontend framework or chart library; the charts are drawn by hand.

```
crates/core       collectors, SQLite store, pricing, limits, device sync, notifications
crates/cli        `tally`, the command-line companion
app/src-tauri     window, tray / menu bar, updater
app/ui            the dashboard
widgets/windows   Widget Board provider (C#, Windows App SDK)
widgets/macos     WidgetKit extension (SwiftUI)
```

<details>
<summary><b>Where the numbers come from</b></summary>

<br>

| Tool | Usage | Limits |
|------|-------|--------|
| Claude Code | `~/.claude/projects/**/*.jsonl` (+ other config folders), `stats-cache.json` | Anthropic OAuth usage endpoint |
| Codex | `~/.codex/sessions/**`, archived sessions | ChatGPT usage endpoint, rate limits in its logs |
| Gemini (Antigravity) | `~/.gemini/antigravity*/conversations/*.db` |: |
| Copilot CLI | `~/.copilot/session-store.db` | GitHub Copilot quota endpoint (`gh auth token`) |
| opencode | `~/.local/share/opencode/opencode.db` | limit messages in its logs |

Logs are read incrementally (byte offsets for JSONL, row cursors for SQLite), deduplicated and stored in a local SQLite database. Limits use the logins the tools already saved. Tallyho only reads them and never refreshes them, so it can't log a tool out.

</details>

<details>
<summary><b>Costs</b></summary>

<br>

"API value" uses the public [LiteLLM](https://github.com/BerriAI/litellm) price list: what your usage would cost at list prices, not what your plan costs. Each call keeps the price of its own day.

</details>

## Privacy

Your usage stays on your computers. No accounts, analytics or telemetry.


Tallyho only talks to the providers' own usage endpoints (with your existing logins), the price list, the update check, and GitHub for the star count on the About page.
Linked devices talk directly over your local network. Pairing is a key exchange confirmed by matching codes on both screens; every sync is signed and encrypted.

## Build from source

Requires Rust stable (plus the MSVC build tools on Windows) and Node 22.

```bash
git clone https://github.com/flodlol/tallyho.git && cd tallyho

cargo run -p tallyho                 # the app
cargo run -p tally -- summary        # the CLI: summary | limits | sessions | projects | models | prices
cargo test -p tallyho-core -p tally  # tests

cd app && npm ci && npx tauri build  # installers
```

## Contributing

Pull requests are welcome. Things that would help most:

- Support for more tools (a collector in `crates/core/src/collectors/`)
- Linux packaging. The core runs there already; the app is untested.
- Bug reports, especially numbers that don't match what a tool shows

See [CONTRIBUTING.md](CONTRIBUTING.md) to get started.

<a href="https://github.com/flodlol/tallyho/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=flodlol/tallyho" alt="Contributors">
</a>

## Acknowledgments

- [ccusage](https://github.com/ryoppippi/ccusage): log formats and the Antigravity notes
- [proxypal](https://github.com/heyhuynhgiabuu/proxypal): usage endpoint details
- [LiteLLM](https://github.com/BerriAI/litellm): model prices
- [Departure Mono](https://github.com/rektdeckard/departure-mono): the typeface

<br>

<div align="center">

Made by [flodol.dev](https://flodol.dev) · [MIT License](LICENSE)



</div>
