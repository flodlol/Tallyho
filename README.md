# Tallyho

A small, pixel-clean desktop app that keeps a running tally of every token you spend
across **Claude Code** (any number of accounts), **Codex**, **Gemini (Antigravity)**,
**GitHub Copilot** and **opencode**, and tells you exactly when your limits come back.

Windows and macOS. Tray / menu-bar item, dashboard window, and widgets for the
Windows 11 Widget Board and macOS.

[Download the latest release](https://github.com/flodlol/tallyho/releases/latest)

## What it does

- **Everything local.** Usage is read from the tools' own logs on your computer.
  The first run imports all history still on disk and keeps it, so it survives after the
  tools clean up their logs (Claude keeps ~30 days). Nothing is uploaded.
- **Resets first.** Live 5-hour, weekly and premium-request windows per account, a
  "next reset" countdown, and notifications when a limit hits 90% or comes back.
- **Sessions.** Every conversation with its first prompt as title, project, git branch,
  token mix, calls over time, per-model breakdown, and output speed.
- **Projects and models.** Usage grouped by GitHub `owner/repo` and by model, valued at
  public API prices.
- **Activity.** A year of daily usage, a week × hour grid, streaks.
- **All your devices.** Pick the same synced folder (OneDrive, iCloud Drive, Dropbox,
  Syncthing) on each computer to see per-device and combined totals.
- **Finds your accounts.** Claude config folders (including ccam profiles and
  `~/.claude-*`), Codex, Copilot CLI, opencode and Antigravity are detected on first run.

## Where the numbers come from

| Tool | Usage | Limits |
|---|---|---|
| Claude Code | `~/.claude/projects/**/*.jsonl` (+ other config dirs), `stats-cache.json` | Anthropic OAuth usage endpoint |
| Codex | `~/.codex/sessions/**`, `archived_sessions/*.jsonl.zst` | ChatGPT `wham/usage` (+ rate limits in its logs) |
| Gemini (Antigravity) | `~/.gemini/antigravity*/conversations/*.db` | – |
| Copilot CLI | `~/.copilot/session-store.db` | GitHub `copilot_internal/user` (token from `gh auth token`) |
| opencode | `~/.local/share/opencode/opencode.db` | opencode Go limit messages in its logs |

Limits use the logins the tools already saved. Tallyho only reads them and never
refreshes them, so it can't log a tool out. API values use the LiteLLM price list and are
not what your plan costs. Generation speed for Claude and Codex is estimated from log
timestamps.

## Install

- **Windows:** run the `.exe` installer from the release.
- **macOS:** open the `.dmg` and drag Tallyho to Applications. The build isn't notarized
  yet: right-click → Open the first time.

### Windows 11 widget

Needs Developer Mode (Settings → System → For developers). From a clone with the .NET 8 SDK:

```powershell
widgets\windows\install-widget.ps1          # build + register
widgets\windows\install-widget.ps1 -Uninstall
```

Then open the Widget Board (Win+W) → **+** → Tallyho → "Token usage".
If it doesn't show up, restart the board: `Get-Process WidgetBoard,WidgetService | Stop-Process`.

### macOS widget

Needs Xcode 15+:

```sh
brew install xcodegen
cd widgets/macos && xcodegen && open TallyhoWidget.xcodeproj
```

Set your team on both targets, keep the App Group `group.app.tallyho`, run the host app
once, then add "Token usage" from the widget gallery.

## Build from source

```sh
cargo build --release -p tallyho   # the app
cargo build --release -p tally     # CLI: tally summary | limits | sessions | projects | models | prices
cd app && npm install && npx tauri build   # installers
```

Requires Rust stable (and the MSVC build tools on Windows).

## Layout

```
crates/core      collectors, SQLite store, pricing, limits, sync, notifications, snapshot
crates/cli       `tally` command-line companion
app/             Tauri shell (src-tauri) + framework-free UI (ui/)
widgets/windows  Widget Board provider (C#, Windows App SDK)
widgets/macos    WidgetKit extension (SwiftUI, XcodeGen)
DESIGN.md        the visual system ("Meter")
```

## Credits

- [ccusage](https://github.com/ryoppippi/ccusage) (MIT): log formats, dedupe approach and
  the Antigravity protobuf field map.
- [proxypal](https://github.com/heyhuynhgiabuu/proxypal) (MIT): usage-endpoint details.
- [LiteLLM](https://github.com/BerriAI/litellm): model prices.
- [Departure Mono](https://github.com/rektdeckard/departure-mono) (MIT): the pixel typeface.

## License

MIT
