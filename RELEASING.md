# Releasing Tallyho

Releases are built, signed and published by `.github/workflows/release.yml`.
No credential ever lives in the repository, in logs, caches or artifacts.

## Cutting a release

1. On a branch, bump the version in `Cargo.toml` (workspace), `app/src-tauri/tauri.conf.json`,
   `app/package.json` (+ `npm install --package-lock-only --ignore-scripts` in `app/`) and
   `widgets/windows/TallyhoWidgets/Package.appxmanifest`; add a `CHANGELOG.md` entry.
2. Open a pull request. CI (`test`) must pass before it can merge into `main`.
3. After merging, tag the merge commit on `main` and push the tag (only admins can create `v*` tags):
   ```sh
   git checkout main && git pull
   git tag -a v0.x.y -m "Tallyho 0.x.y" && git push origin v0.x.y
   ```
4. The workflow then:
   - **verify**: refuses to continue unless the tag's commit is on `main`, CI passed on that
     exact commit, and the app version equals the tag;
   - creates one **draft** release;
   - pauses the signing jobs until you **approve** the `release` (Windows) and
     `macos-release` (macOS) deployments in the Actions run;
   - builds, signs and (on macOS) notarizes and staples; builds the macOS widget into the app;
   - **verifies** each Mac build (signatures incl. the widget, stapled ticket, Gatekeeper
     "Notarized Developer ID", widget sandbox + App Group entitlements, updater signatures).
     A failed check fails the job and the release stays a draft.
5. Check the draft, then publish it as the latest release. The update feed
   (`releases/latest/download/latest.json`) only switches to the new version once it is published.

## Where the credentials live

| Secret | Environment | Purpose |
|--------|-------------|---------|
| `TAURI_SIGNING_PRIVATE_KEY` | `release` and `macos-release` | Signs update bundles. The app only installs updates signed by this key (public key in `tauri.conf.json`). It has no password. |
| `APPLE_TEAM_ID`, `APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`, `APPLE_ID`, `APPLE_PASSWORD` | `macos-release` only | Developer ID signing and notarization. |

A job can use only one environment, so the updater key is stored in both. There are no
repository-level secrets.

**Never regenerate the updater key.** Installed copies trust only its public key; a new key
would strand every existing install. Keep an offline backup of the private key file.

## Repository protections (Settings)

- **Environments** `release` and `macos-release`: you as required reviewer; deployments limited
  to tags matching `v*`.
- **Rulesets**: `Release tags` (`v*`: restrict creation/update/deletion, admin bypass);
  `Main protection` (`main`: no deletion or force-push, required status check `test`).
- **Actions**: only GitHub-owned actions plus `dtolnay/rust-toolchain`, `swatinem/rust-cache`,
  `tauri-apps/tauri-action`; full-length SHA pinning required; default token read-only;
  approval required for fork pull request workflows.

## Workflow rules

- Triggers: CI on pushes to `main` and pull requests (read-only, no secrets); Release on `v*`
  tags only. No `pull_request_target`, `workflow_run` or manual triggers.
- Every action is pinned to a commit SHA; Dependabot proposes updates as reviewed pull requests.
- Per-job least-privilege `GITHUB_TOKEN`; checkouts don't persist credentials.
- Signing jobs use no build caches and install npm packages from the lockfile without scripts.
- The macOS signing script never echoes commands, deletes the decoded certificate right after
  import, and the temporary keychain is removed in an `always()` step.

## macOS widget signing

The widget (`app.tallyho.widget`) is embedded in `Tallyho.app/Contents/PlugIns` and shares data
with the app through the App Group `<TEAMID>.tallyho`. Team ID-prefixed App Groups work with
Developer ID signing without registered bundle IDs or provisioning profiles.
