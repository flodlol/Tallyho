import { Download } from "@/components/Download";
import { Heatmap } from "@/components/Heatmap";
import { Limits } from "@/components/Limits";
import { Odometer } from "@/components/Odometer";
import { Waffle } from "@/components/Waffle";
import { latestRelease } from "@/lib/release";

const GITHUB = "https://github.com/flodlol/tallyho";
const TOOLS = ["claude", "codex", "gemini", "copilot", "opencode"];

const MORE = [
  ["Sessions", "Every conversation with its prompt, repo, branch, token mix and output speed."],
  ["Projects", "Usage per GitHub repo and per model, valued at public API prices."],
  ["All your computers", "Link them over Wi-Fi with a 6-digit code. No server, encrypted."],
  ["Notifications", "At 90%, when a limit is full, and the moment it comes back."],
  ["Widgets", "On the Windows 11 Widget Board and the macOS desktop."],
  ["Private", "Reads the logs already on your disk. No account, no telemetry."],
];

export default async function Home() {
  const release = await latestRelease();

  return (
    <>
      <header className="top wrap">
        <a className="brand" href="#">
          <img src="/logo.png" alt="" width={24} height={24} />
          <span className="px">Tallyho</span>
        </a>
        <nav>
          <a href="#features">Features</a>
          <a href={GITHUB}>GitHub</a>
          <a className="btn" href="#download">Download</a>
        </nav>
      </header>

      <main>
        <section className="hero wrap">
          <h1>Know where you stand with your AI tools.</h1>
          <p className="lead">
            Tallyho tracks token usage, limits and reset times for Claude Code, Codex, Gemini,
            Copilot and opencode. Across all your accounts and computers, and it never leaves your
            machine.
          </p>
          <Download release={release} />
          <div className="tools px">
            {TOOLS.map((t) => (
              <span key={t}>
                <i className="dot" style={{ background: `var(--c-${t})` }} />
                {t}
              </span>
            ))}
          </div>
        </section>

        <section className="row wrap" id="features">
          <div className="copy">
            <h2 className="px">Resets first</h2>
            <p>
              Every 5-hour, weekly and premium-request window, for every account, sorted by what
              comes back first. Anything nearly full turns red.
            </p>
          </div>
          <div className="panel">
            <Limits />
          </div>
        </section>

        <section className="row wrap">
          <div className="copy">
            <h2 className="px">The whole history</h2>
            <p>
              The first run reads everything still on disk, and keeps it after the tools clean up
              their logs. A year at a glance.
            </p>
          </div>
          <div className="panel">
            <Odometer />
            <Heatmap />
          </div>
        </section>

        <section className="row wrap">
          <div className="copy">
            <h2 className="px">Where it went</h2>
            <p>Split by tool, account, model or project, so you know which subscription earns its keep.</p>
          </div>
          <div className="panel">
            <Waffle />
          </div>
        </section>

        <section className="wrap">
          <dl className="more">
            {MORE.map(([t, d]) => (
              <div key={t}>
                <dt className="px">{t}</dt>
                <dd>{d}</dd>
              </div>
            ))}
          </dl>
        </section>

        <section className="cta wrap" id="download">
          <h2>Free for Windows and macOS.</h2>
          <p className="muted">Open source, MIT licensed. It updates itself.</p>
          <Download release={release} />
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
