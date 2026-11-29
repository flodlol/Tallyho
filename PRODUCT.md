# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

(Tauri desktop app for Windows and macOS rendering a local web UI, plus native widgets: Windows 11 Widget Board and macOS WidgetKit, and a tray / menu-bar item.)

## Users
One developer running several AI coding subscriptions at once: two Claude accounts (switched with ccam), Codex, Gemini (Antigravity CLI), GitHub Copilot and opencode. They work across a Windows PC and a Mac and glance at the tracker between sessions to decide which account still has room and when a limit comes back.

## Product Purpose
Show how many tokens are used across every tool, account, device and project, what that usage would cost at API list prices, and when each plan limit resets, without sending any data anywhere except the providers' own usage endpoints.

## Positioning
Reads the CLIs' own local logs (backfilling all history still on disk and keeping it after the CLIs delete theirs), combines devices through a folder the user already syncs, and attributes shared ccam transcripts to the right Claude account.

## Operating Context
- Glanced at from the tray / menu bar and the desktop widget; opened as a window for deeper looks.
- Questions it answers: how much today/this week/month, which limit hits next and when it resets, which project ate the tokens, how fast a session generated (tok/s).

## Capabilities and Constraints
- Sources: Claude Code JSONL, Codex rollout JSONL (+ zstd archives), Copilot `session-store.db`, opencode `opencode.db`, Claude `stats-cache.json` for daily history. Gemini via Antigravity conversation databases (protobuf, field map from ccusage).
- Limits: Claude OAuth usage API, Codex `wham/usage`, Copilot `copilot_internal/user`, opencode Go limit errors from logs. Tokens are read, never refreshed.
- Costs are API-rate values (LiteLLM price list + overrides), not what the user pays.
- Generation speed for Claude and Codex is estimated from log timestamps.
- Must stay lightweight: no web framework, no chart library, bundled assets only (works offline).

## Brand Commitments
- Name: Tallyho.
- User-pinned look: very clean and simple, "a bit pixely"; must not look AI-generated. Follows the system light/dark setting. Tools are identified by brand-ish hues (Claude clay, Codex blue, Copilot violet, opencode teal, Gemini pink).

## Evidence on Hand
Real local usage data only. No testimonials, pricing claims or benchmarks.

## Product Principles
1. Resets first: when a limit comes back matters more than how it got used.
2. Every number is traceable to a local log or a provider endpoint; estimates are labelled.
3. Glanceable in one second from the tray or widget; depth only on demand.
4. Light on the machine: idle cost close to zero.
