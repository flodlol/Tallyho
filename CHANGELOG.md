# Changelog

## 0.1.3

- Windows widgets, redone: four types (Token usage, Limits and resets, Next reset, Today) in small, medium and large, with pixel meters and charts in each tool's color. Tapping a widget opens Tallyho.
- Includes everything from 0.1.2 (self-update, About credits and star button, tidier sessions list), whose release build didn't attach its installers.
- Release workflow: the release id now comes straight from the create call.

## 0.1.2

- Tallyho now updates itself: signed builds from GitHub releases, with an "Update to x.y.z" button in the top bar and on the About page.
- About: links to the projects Tallyho builds on, "Made by flodol.dev", and a Star on GitHub button with the live star count.
- Sessions: cleaner list with search on its own row, filters and sort below it, and a clearer selected session.
- README with a screenshot and install guide.

## 0.1.1

- Overview: resets now run the full height of the window; the year grid spans its column.
- Sessions: wider list; the list and the details scroll on their own.
- Activity: everything full width, plus "Where it went": pixel waffle charts for tools, accounts, models and projects.
- Accounts: an "Add an account" guide for every tool, multiple Codex accounts (`CODEX_HOME`), and "Change folder" for Copilot and opencode.
- Settings use the full width; About is centered.
- Fixed: charts drawn at a stale size cut off small bars; the window can be dragged from any empty part of the top bar.

## 0.1.0

First release.

- Tracks Claude Code (multiple accounts, incl. ccam profiles), Codex, Gemini via Antigravity, Copilot CLI and opencode from local logs, with full history backfill.
- Live limits and reset times for Claude, Codex and Copilot; notifications at 90%, when full, and when a used limit resets.
- Dashboard: overview, resets, sessions (titles, branches, token mix, calls over time), projects, models, activity, accounts, settings, about.
- Multi-device totals through a synced folder.
- Tray / menu-bar item; Windows 11 Widget Board and macOS WidgetKit widgets.
