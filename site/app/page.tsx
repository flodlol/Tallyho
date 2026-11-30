/*
THESIS: Show the real Tallyho, not a picture of it: the actual app runs on the page (demo data),
  set among the objects it puts on your desktop. Refuses the hero + feature-card grid.
OWN-WORLD: the app's own Meter grammar at page scale: plain ground, ink, 1px rules, square cells,
  Departure Mono on its 11px grid, sentence case. Section heads are the app's block heads with a
  pixel tally mark; facts sit in the app's readout line and tables; download is the "Next reset" box.
STORY: live app + the 90% notification → resets → it's on your desktop too → where the numbers
  come from → every session → the year → download.
FIRST VIEWPORT: brand + segmented links; 66px headline left, pitch and download right; the readout
  line; the live app window running off the right edge with the notification on its corner.
*/
import { AppShot } from "@/components/AppShot";
import { MacWidget, Notification, Widget } from "@/components/Objects";
import { Tally } from "@/components/Tally";
import { latestRelease } from "@/lib/release";

const GITHUB = "https://github.com/flodlol/tallyho";

const SOURCES = [
  ["claude", "Claude Code", "~/.claude/projects/**/*.jsonl", "5-hour · weekly"],
  ["codex", "Codex", "~/.codex/sessions/**", "5-hour · weekly"],
  ["copilot", "Copilot CLI", "~/.copilot/session-store.db", "Premium requests"],
  ["opencode", "opencode", "~/.local/share/opencode/opencode.db", "5-hour"],
  ["gemini", "Gemini", "~/.gemini/antigravity*/conversations", "Usage only"],
];

function Head({ n, title, note }: { n: number; title: string; note?: string }) {
  return (
    <div className="head">
      <Tally n={n} />
      <h2 className="px">{title}</h2>
      {note && <span className="note">{note}</span>}
    </div>
  );
}

export default async function Home() {
  const release = await latestRelease();
  const version = release.version ? `v${release.version}` : "latest";

  return (
    <>
      <header className="top">
        <a className="brand" href="#">
          <img src="/logo.png" alt="" width={22} height={22} />
          <span className="px">Tallyho</span>
        </a>
        <nav className="tabs px" aria-label="Links">
          <a href="#how">How it works</a>
          <a href={GITHUB}>GitHub</a>
          <a className="on" href="#download">Download</a>
        </nav>
      </header>

      <main>
        <section className="hero">
          <div className="hero-copy">
            <h1>Know when your AI limits come back.</h1>
            <div>
              <p className="lead">
                Tallyho counts every token Claude Code, Codex, Gemini, Copilot and opencode spend,
                across your accounts and computers, and tells you when each limit resets. It reads the
                logs already on your disk; nothing leaves your machine.
              </p>
              <div className="actions">
                <a className="btn primary" href="#download">Download {version}</a>
                <a className="btn" href={GITHUB}>Source on GitHub</a>
              </div>
            </div>
          </div>

          <dl className="figs">
            <div><dt>Tools</dt><dd>5</dd></div>
            <div><dt>Accounts</dt><dd>any</dd></div>
            <div><dt>Computers</dt><dd>any</dd></div>
            <div><dt>Uploaded</dt><dd>0 bytes</dd></div>
            <div><dt>Price</dt><dd>$0</dd></div>
          </dl>

          <div className="hero-stage">
            <div className="window bleed-right">
              <AppShot page="overview" label="The Tallyho app, running on demo data" />
            </div>
            <Notification />
          </div>
          <p className="note under">This is the real app with made-up data. Click around.</p>
        </section>

        <section className="chapter" id="how">
          <Head n={1} title="Resets" note="the part you actually check" />
          <div className="split">
            <div className="copy">
              <h3>Which account still has room, and when the others come back.</h3>
              <p>
                Every 5-hour, weekly and monthly window, per account, with the next one to reset on
                top. Tallyho taps you on the shoulder at 90%, and again when a limit you used is back.
              </p>
            </div>
            <div className="window bleed-right">
              <AppShot page="resets" label="The Resets page, running on demo data" />
            </div>
          </div>
        </section>

        <section className="chapter">
          <Head n={2} title="On your desktop" note="without opening anything" />
          <div className="desk">
            <Widget />
            <MacWidget />
            <div className="copy">
              <h3>A glance is enough.</h3>
              <p>
                Widgets for the Windows 11 Widget Board and the macOS desktop, and an optional tray or
                menu bar item. Four kinds on Windows: token usage, limits and resets, next reset, today.
              </p>
            </div>
          </div>
        </section>

        <section className="chapter">
          <Head n={3} title="Sources" note="read-only, incremental, deduplicated" />
          <table className="ledger">
            <thead className="px">
              <tr><th>Tool</th><th>Reads</th><th>Limits from</th></tr>
            </thead>
            <tbody>
              {SOURCES.map(([t, name, src, lim]) => (
                <tr key={name}>
                  <td><i className="sq" style={{ background: `var(--c-${t})` }} />{name}</td>
                  <td className="px">{src}</td>
                  <td>{lim}</td>
                </tr>
              ))}
            </tbody>
          </table>
          <p className="note">
            No API keys and no proxy: Tallyho reads only the new part of each log, counts every call
            once, and keeps the history after the tools delete their old files.
          </p>
        </section>

        <section className="chapter">
          <Head n={4} title="Sessions" note="every conversation, itemized" />
          <div className="window bleed-left">
            <AppShot page="sessions" label="The Sessions page, running on demo data" />
          </div>
        </section>

        <section className="chapter">
          <Head n={5} title="History" note="a year, kept" />
          <div className="split flip">
            <div className="window bleed-left">
              <AppShot page="activity" label="The Activity page, running on demo data" />
            </div>
            <div className="copy">
              <h3>Every day since you started.</h3>
              <p>
                The first run imports everything still on disk. Link your computers once over Wi-Fi,
                with the same six digits on both screens, and they share usage and limits directly,
                encrypted, with no server in between.
              </p>
            </div>
          </div>
        </section>

        <section className="chapter" id="download">
          <div className="head">
            <Tally n={6} />
            <h2 className="px">Download</h2>
            <span className="note">{version} · free · MIT · updates itself</span>
          </div>
          <div className="downloads">
            <a className="next" href={release.windows}>
              <span className="next-k px">Windows 10 / 11</span>
              <span className="next-v">Download</span>
              <span className="next-who">x64 installer · setup.exe</span>
            </a>
            <a className="next" href={release.macArm}>
              <span className="next-k px">macOS · Apple Silicon</span>
              <span className="next-v">Download</span>
              <span className="next-who">signed and notarized · .dmg</span>
            </a>
            <a className="next" href={release.macIntel}>
              <span className="next-k px">macOS · Intel</span>
              <span className="next-v">Download</span>
              <span className="next-who">signed and notarized · .dmg</span>
            </a>
          </div>
        </section>
      </main>

      <footer>
        <span>Made by <a href="https://flodol.dev">flodol.dev</a></span>
        <span><a href={GITHUB}>GitHub</a> · <a href={`${GITHUB}/blob/main/CHANGELOG.md`}>Changelog</a> · <a href={`${GITHUB}/blob/main/LICENSE`}>MIT</a></span>
      </footer>
    </>
  );
}
