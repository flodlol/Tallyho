"use client";

import { useEffect, useState } from "react";
import { Flap } from "./Flap";

// Example accounts, sorted the way the app sorts them: what comes back first.
const ROWS = [
  { tool: "claude", name: "Claude·work", window: "5 hour", used: 92, back: 22 * 60 + 59 },
  { tool: "opencode", name: "opencode", window: "5 hour", used: 100, back: 72 * 60 + 40 },
  { tool: "claude", name: "Claude·home", window: "5 hour", used: 41, back: 3 * 3600 + 6 * 60 + 11 },
  { tool: "codex", name: "Codex", window: "Weekly", used: 67, back: 2 * 86400 + 5 * 3600 },
  { tool: "copilot", name: "Copilot", window: "Monthly", used: 18, back: 10 * 86400 + 23 * 3600 },
];

const two = (n: number) => String(n).padStart(2, "0");

function backIn(sec: number) {
  if (sec <= 0) return "BACK NOW";
  const d = Math.floor(sec / 86400), h = Math.floor((sec % 86400) / 3600);
  if (d) return `${d}D ${two(h)}H`;
  return `${two(h)}:${two(Math.floor((sec % 3600) / 60))}:${two(sec % 60)}`;
}

function status(used: number, sec: number) {
  if (sec <= 0) return "BACK";
  if (used >= 100) return "FULL";
  if (sec < 3600) return "SOON";
  return "";
}

/** The arrivals board: every limit, when it comes back, how full it is. */
export function Board() {
  const [elapsed, setElapsed] = useState(0);
  const [clock, setClock] = useState("--:--:--");

  useEffect(() => {
    const start = Date.now();
    const tick = () => {
      const d = new Date();
      setClock(`${two(d.getHours())}:${two(d.getMinutes())}:${two(d.getSeconds())}`);
      setElapsed(Math.floor((Date.now() - start) / 1000));
    };
    tick();
    const t = window.setInterval(tick, 1000);
    return () => window.clearInterval(t);
  }, []);

  return (
    <div className="board arrivals lcd" role="table" aria-label="Example: your AI limits and when they come back">
      <div className="board-head">
        <span className="px amber">Tallyho · Arrivals</span>
        <span className="px dim">Your limits</span>
        <Flap text={clock} width={8} className="sm" />
      </div>
      <div className="brow bhead" role="row">
        <span />
        <span className="px" role="columnheader">Account</span>
        <span className="px c-win" role="columnheader">Window</span>
        <span className="px" role="columnheader">Back in</span>
        <span className="px c-meter" role="columnheader">Used</span>
        <span className="px c-pct" role="columnheader" />
        <span className="px c-st" role="columnheader">Status</span>
      </div>
      {ROWS.map((r, i) => {
        const left = r.back - elapsed;
        const used = left <= 0 ? 0 : r.used;
        const st = status(used, left);
        return (
          <div className="brow" role="row" key={r.name} style={{ ["--tool" as string]: `var(--c-${r.tool})` }}>
            <i className="lamp" />
            <Flap text={r.name} width={11} delay={i * 2} />
            <Flap text={r.window} width={7} delay={i * 2 + 3} className="c-win" />
            <Flap text={backIn(left)} width={8} delay={i * 2 + 5} />
            <span className={`bmeter c-meter${used >= 90 ? " hot" : ""}`} aria-hidden="true">
              {Array.from({ length: 10 }, (_, k) => <i key={k} className={k < Math.round(used / 10) ? "on" : ""} />)}
            </span>
            <Flap text={`${used}%`} width={4} right delay={i * 2 + 6} className="c-pct" />
            <Flap text={st} width={4} delay={i * 2 + 8} className={`c-st st-${st.toLowerCase() || "none"}`} />
          </div>
        );
      })}
    </div>
  );
}
