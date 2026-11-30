/*
THESIS: Tallyho is the arrivals board for your AI limits. Refuses the hero + screenshot + feature-card grid.
OWN-WORLD: Station board. Page ground follows the system theme; every board is a dark LED/split-flap
  panel in both themes. Departure Mono at 11/22/44/66 only, square tiles with a flap seam, tool hues as
  lamps, one amber for board chrome. Background: a dot-matrix field whose cells light up as tokens tick.
STORY: see the juggling solved on one board → how logs become cells → devices link → the year →
  where it went → "Now boarding" downloads.
FIRST VIEWPORT: 66px pixel headline left, pitch + download right, the full-width arrivals board below
  with flipping characters and live countdowns.
FORM: departure board (#5 of 6, random pick; the seed script printed nothing here). Staging: arrivals → boarding.
*/
import { Board } from "@/components/Board";
import { Boarding } from "@/components/Boarding";
import { CellField } from "@/components/CellField";
import { History } from "@/components/History";
import { LinkDevices } from "@/components/Link";
import { Pipeline } from "@/components/Pipeline";
import { Split } from "@/components/Split";
import { latestRelease } from "@/lib/release";

const GITHUB = "https://github.com/flodlol/tallyho";

const TICKER = [
  "Notifies you at 90% and when a limit comes back",
  "Sessions with prompt, branch and tokens per second",
  "Widgets for Windows 11 and macOS",
  "Updates itself",
  "No account · no telemetry",
  "Free and open source",
];

export default async function Home() {
  const release = await latestRelease();

  return (
    <>
      <CellField />

      <header className="top wrap">
        <a className="brand" href="#">
          <img src="/logo.png" alt="" width={22} height={22} />
          <span className="px">Tallyho</span>
        </a>
        <nav>
          <a href="#how">How it works</a>
          <a href={GITHUB}>GitHub</a>
          <a className="btn" href="#download">Download</a>
        </nav>
      </header>

      <main>
        <section className="hero wrap">
          <div className="hero-copy">
            <h1>Know when your AI limits come back.</h1>
            <div className="hero-side">
              <p>
                Tallyho tracks tokens, limits and reset times for Claude Code, Codex, Gemini, Copilot
                and opencode. Every account, every computer, on one board. Nothing leaves your machine.
              </p>
              <div className="actions">
                <a className="btn primary" href="#download">Download</a>
                <a className="btn" href={GITHUB}>View on GitHub</a>
              </div>
            </div>
          </div>
          <Board />
          <p className="caption px dim">Example board. Tallyho fills it with your own accounts.</p>
        </section>

        <div className="ticker lcd" aria-label="More features">
          <div className="ticker-track">
            {[0, 1].map((k) => (
              <span key={k} aria-hidden={k === 1}>
                {TICKER.map((t) => <span className="px" key={t}>{t}<i /></span>)}
              </span>
            ))}
          </div>
        </div>

        <section className="chapter wrap" id="how">
          <div className="chapter-head">
            <h2>It reads the logs you already have.</h2>
            <p>
              Every one of these tools writes its usage to your disk. Tallyho reads those files, only
              the new part each time, and counts every call once. No API keys, no proxy in between.
              It keeps the history even after the tools delete their old logs.
            </p>
          </div>
          <Pipeline />
        </section>

        <section className="chapter wrap duo">
          <div className="chapter-text">
            <h2>Every account. Every computer.</h2>
            <p>
              Two Claude logins, a work Codex, the Mac on the couch: Tallyho finds the accounts on its
              own. Link your computers once over Wi-Fi by checking the same six digits on both screens,
              and they share usage and limits directly. No server, encrypted end to end.
            </p>
          </div>
          <LinkDevices />
        </section>

        <section className="chapter wrap duo flip">
          <History />
          <div className="chapter-text">
            <h2>The whole year, kept.</h2>
            <p>
              The first run imports everything still on disk. From then on, nothing gets lost: every
              day, every session, how fast it ran.
            </p>
          </div>
        </section>

        <section className="chapter wrap">
          <div className="chapter-head">
            <h2>See where it went.</h2>
            <p>
              Split by tool, account, model and GitHub project, with what it would have cost at API
              prices. Click any amount in the app to blur them all when you share your screen.
            </p>
          </div>
          <Split />
        </section>

        <section className="finale wrap" id="download">
          <h2>Free for Windows and macOS.</h2>
          <p className="dim">Signed, notarized on Mac, and it updates itself.</p>
          <Boarding release={release} />
        </section>
      </main>

      <footer className="wrap">
        <span>
          Made by <a href="https://flodol.dev">flodol.dev</a>
        </span>
        <span>
          <a href={GITHUB}>GitHub</a> · <a href={`${GITHUB}/blob/main/CHANGELOG.md`}>Changelog</a> ·{" "}
          <a href={`${GITHUB}/blob/main/LICENSE`}>MIT</a>
        </span>
      </footer>
    </>
  );
}
