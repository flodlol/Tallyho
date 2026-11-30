/*
THESIS: An exploded view of the real Tallyho: the live app window, with its parts pulled out,
  magnified and explained, collaged with the objects it puts on your desktop.
OWN-WORLD: the app's Meter grammar (plain ground, ink, 1px rules, square cells, Departure Mono on
  its 11px grid) plus technical-drawing devices: dashed leader lines ending in a cell, tally-mark
  callouts. Every app surface on the page is the real UI running on demo data.
STORY: what it is → the parts that matter (tally, next reset, meters, cells) → on your desktop →
  where the numbers come from → sessions → the year → download.
FIRST VIEWPORT: logo + tabs; 66px headline and pitch; the exploded view below.
*/
import { Crop } from "@/components/Crop";
import { Logo } from "@/components/Logo";
import { MacWidget, Notification, Widget } from "@/components/Objects";
import { Place, Stage } from "@/components/Stage";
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

function Callout({ n, title, children }: { n: number; title: string; children: React.ReactNode }) {
  return (
    <div className="callout">
      <div className="callout-k"><Tally n={n} /><span className="px">{title}</span></div>
      <p>{children}</p>
    </div>
  );
}

function Head({ n, title, note }: { n: number; title: string; note?: string }) {
  return (
    <div className="head">
      <Tally n={n} />
      <h2 className="px">{title}</h2>
      {note && <span className="note">{note}</span>}
    </div>
  );
}

/** Dashed leader from (x1,y1) to a cell marker at (x2,y2), in stage units. */
function Leaders({ lines, w, h }: { lines: [number, number, number, number][]; w: number; h: number }) {
  return (
    <svg className="leaders" width={w} height={h} viewBox={`0 0 ${w} ${h}`} aria-hidden="true">
      {lines.map(([x1, y1, x2, y2], i) => (
        <g key={i}>
          <line x1={x1} y1={y1} x2={x2} y2={y2} />
          <rect x={x2 - 4} y={y2 - 4} width="8" height="8" />
        </g>
      ))}
    </svg>
  );
}

export default async function Home() {
  const release = await latestRelease();
  const version = release.version ? `v${release.version}` : "latest";

  return (
    <>
      <header className="top">
        <a className="brand" href="#">
          <Logo size={36} />
          <span className="px">Tallyho</span>
        </a>
        <nav className="tabs px" aria-label="Links">
          <a href="#parts">How it works</a>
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
                Tallyho is a small desktop app that counts every token Claude Code, Codex, Gemini,
                Copilot and opencode spend, across your accounts and computers, and tells you when
                each limit resets. It reads the logs already on your disk. Nothing leaves your machine.
              </p>
              <div className="actions">
                <a className="btn primary" href="#download">Download {version}</a>
                <a className="btn" href={GITHUB}>Source on GitHub</a>
              </div>
            </div>
          </div>
        </section>

        <section className="exploded" id="parts">
          <Stage width={1240} height={860}>
            <Leaders w={1240} h={860} lines={[[420, 86, 477, 241], [960, 140, 868, 272], [940, 660, 868, 345], [421, 560, 563, 412]]} />
            <Place x={270} y={190} w={700} className="win">
              <div className="win-tag px"><Logo size={11} tile={false} /> Tallyho · the app window</div>
              <Crop page="overview" zoom={0.5} label="The Tallyho app window, running on demo data" />
            </Place>
            <Place x={0} y={40} w={420} className="part">
              <Crop page="overview" x={205} y={58} w={420} h={90} label="The token tally" />
            </Place>
            <Place x={0} y={146} w={250}>
              <Callout n={1} title="The tally">Every token in the period you pick. Click it for the short form, 5.3B.</Callout>
            </Place>
            <Place x={846} y={6} w={390} className="part bare">
              <Crop page="overview" x={1004} y={103} w={390} h={128} label="The next reset" />
            </Place>
            <Place x={990} y={154} w={250}>
              <Callout n={2} title="Next reset">Which limit comes back first, and when. Also in the tray and the widgets.</Callout>
            </Place>
            <Place x={840} y={660} w={400} className="part">
              <Crop page="overview" x={997} y={242} w={400} h={135} label="Limit meters for one account" />
            </Place>
            <Place x={596} y={668} w={230}>
              <Callout n={3} title="Meters">Each account&apos;s windows, 4% per cell. Amber when it&apos;s about to reset, red when full.</Callout>
            </Place>
            <Place x={0} y={540} w={421} className="part">
              <Crop page="overview" x={205} y={258} w={765} h={375} zoom={0.55} label="Usage per day in cells" />
            </Place>
            <Place x={0} y={762} w={420}>
              <Callout n={4} title="Cells">Usage per hour, day, week or month, split by tool, account, device, model or project.</Callout>
            </Place>
          </Stage>
          <p className="note demo-note">Everything above is the real app running on made-up data. The big window is clickable.</p>
        </section>

        <section className="chapter">
          <Head n={5} title="On your desktop" note="without opening anything" />
          <Stage width={1240} height={500}>
            <Place x={0} y={20} w={300} z={2}><Widget /></Place>
            <Place x={0} y={420} w={300}>
              <p className="cap px">Windows 11 Widget Board · four kinds, three sizes</p>
            </Place>
            <Place x={360} y={150} w={170} z={3}><MacWidget /></Place>
            <Place x={360} y={340} w={200}>
              <p className="cap px">macOS desktop widget</p>
            </Place>
            <Place x={600} y={30} w={340} z={3}><Notification /></Place>
            <Place x={600} y={130} w={300}>
              <p className="cap px">A heads-up at 90%, and when a limit is back</p>
            </Place>
            <Place x={640} y={240} w={560}>
              <div className="copy">
                <h3>A glance is enough.</h3>
                <p>
                  The widgets, the tray or menu bar item and the notifications all read the same tally
                  as the app, so you rarely need to open the window at all.
                </p>
              </div>
            </Place>
          </Stage>
        </section>

        <section className="chapter">
          <Head n={6} title="Where the numbers come from" note="read-only, incremental, deduplicated" />
          <table className="ledger">
            <thead className="px">
              <tr><th>Tool</th><th>Reads</th><th>Limits</th></tr>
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
            No API keys and no proxy. Tallyho reads only the new part of each log, counts every call
            once, and keeps the history after the tools delete their old files.
          </p>
        </section>

        <section className="chapter">
          <Head n={7} title="Sessions" note="every conversation, itemized" />
          <Stage width={1240} height={640}>
            <Place x={0} y={70} w={418} className="part">
              <Crop page="sessions" x={197} y={200} w={418} h={430} label="The session list" />
            </Place>
            <Place x={450} y={0} w={775} z={2} className="part">
              <Crop page="sessions" x={625} y={60} w={775} h={165} label="One session's totals" />
            </Place>
            <Place x={440} y={250} w={800} z={3} className="part">
              <Crop page="sessions" x={625} y={335} w={775} h={190} zoom={1.03} label="Calls over time" />
            </Place>
            <Place x={460} y={470} w={360}>
              <Callout n={8} title="Per session">The first prompt, project and branch, the token mix, every call, and how fast it generated.</Callout>
            </Place>
          </Stage>
        </section>

        <section className="chapter">
          <Head n={9} title="A year, kept" note="even after the tools delete their logs" />
          <Stage width={1240} height={600}>
            <Place x={0} y={0} w={1071} className="part">
              <Crop page="activity" x={205} y={150} w={1190} h={240} zoom={0.9} label="Last 12 months" />
            </Place>
            <Place x={420} y={250} w={780} z={2} className="part">
              <Crop page="activity" x={205} y={420} w={780} h={225} label="Where it went" />
            </Place>
            <Place x={0} y={290} w={380}>
              <Callout n={10} title="History">The first run imports everything still on disk. Link your computers once over Wi-Fi, same six digits on both screens, and they share it all directly, encrypted.</Callout>
            </Place>
          </Stage>
        </section>

        <section className="chapter" id="download">
          <Head n={11} title="Download" note={`${version} · free · MIT · updates itself`} />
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
        <span className="brand-foot"><Logo size={16} /> Made by <a href="https://flodol.dev">flodol.dev</a></span>
        <span><a href={GITHUB}>GitHub</a> · <a href={`${GITHUB}/blob/main/CHANGELOG.md`}>Changelog</a> · <a href={`${GITHUB}/blob/main/LICENSE`}>MIT</a></span>
      </footer>
    </>
  );
}
