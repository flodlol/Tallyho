# Contributing to Tallyho

Bug reports, new tools and code are all welcome.

## Getting set up

You need Rust stable (plus the MSVC build tools on Windows) and Node 22.

```bash
git clone https://github.com/flodlol/tallyho.git && cd tallyho
cargo run -p tallyho                  # run the app
cargo test -p tallyho-core -p tally   # run the tests
```

The UI in `app/ui` is plain HTML, CSS and JavaScript: no framework and no build step. Restart the app to see changes.

## Where things live

| Path | What |
|------|------|
| `crates/core/src/collectors/` | One collector per tool, reading its local logs |
| `crates/core/src/limits.rs` | Live limits and reset times |
| `crates/core/src/pricing.rs` | API value from the LiteLLM price list |
| `crates/core/src/lan.rs`, `sync.rs` | Linking devices |
| `app/ui/` | The dashboard |
| `widgets/` | Windows and macOS widgets |

## Adding a tool

1. Add a collector in `crates/core/src/collectors/` that reads the tool's local data **incrementally** (byte offsets or row cursors) and returns `Event`s with stable ids, so re-reading never double-counts.
2. Register it in `collectors/mod.rs` and give it a color in `app/ui/styles.css` and `DESIGN.md`.
3. Add a test with a small, anonymized fixture.
4. Never send usage anywhere, and never refresh or write a tool's login.

## Pull requests

- Branch from `main`. Keep each pull request to one change.
- `cargo test -p tallyho-core -p tally` and `node --check app/ui/app.js` must pass; CI runs both, plus a macOS build.
- For UI changes, add a before/after screenshot (light and dark if you can) and follow [`DESIGN.md`](DESIGN.md).
- Add a line to the top of `CHANGELOG.md` for anything a user would notice.

## Reporting bugs

Open an [issue](https://github.com/flodlol/tallyho/issues/new/choose) with your OS, the Tallyho version (About page) and what you expected. Please leave out tokens, prompts and other private log content.

Security issue? Don't open a public issue; use [private vulnerability reporting](https://github.com/flodlol/tallyho/security/advisories/new) instead.

## Code of conduct

Be kind and constructive. Harassment of any kind isn't tolerated.
