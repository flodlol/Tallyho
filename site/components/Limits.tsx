"use client";

import { useEffect, useState } from "react";
import { Meter } from "./Meter";

type Limit = { tool: string; account: string; window: string; pct: number; resetsIn: number };

// Example data, shaped like the app's Resets list. resetsIn is in minutes.
const LIMITS: Limit[] = [
  { tool: "claude", account: "Claude · work", window: "5-hour", pct: 92, resetsIn: 23 },
  { tool: "claude", account: "Claude · personal", window: "5-hour", pct: 41, resetsIn: 187 },
  { tool: "codex", account: "Codex", window: "Weekly", pct: 67, resetsIn: 2 * 1440 + 310 },
  { tool: "copilot", account: "Copilot", window: "Premium requests", pct: 18, resetsIn: 11 * 1440 },
];

function left(ms: number) {
  const m = Math.max(0, Math.floor(ms / 60000));
  const d = Math.floor(m / 1440), h = Math.floor((m % 1440) / 60), mm = m % 60;
  if (d) return `${d}d ${h}h`;
  if (h) return `${h}h ${String(mm).padStart(2, "0")}m`;
  return `${mm}m ${String(Math.floor((ms / 1000) % 60)).padStart(2, "0")}s`;
}

export function Limits() {
  const [start] = useState(() => Date.now());
  const [now, setNow] = useState<number | null>(null);
  useEffect(() => {
    setNow(Date.now());
    const t = setInterval(() => setNow(Date.now()), 1000);
    return () => clearInterval(t);
  }, []);

  return (
    <ul className="limits">
      {LIMITS.map((l) => {
        const soon = l.resetsIn < 60;
        return (
          <li key={l.account + l.window}>
            <div className="lim-top">
              <span className="lim-name">
                <i className="dot" style={{ background: `var(--c-${l.tool})` }} />
                {l.account}
                <span className="muted">{l.window}</span>
              </span>
              <span className="px">{l.pct}%</span>
            </div>
            <Meter pct={l.pct} color={`var(--c-${l.tool})`} />
            <div className={`px reset${soon ? " soon" : ""}`}>
              resets in {now === null ? "…" : left(start + l.resetsIn * 60000 - now)}
            </div>
          </li>
        );
      })}
    </ul>
  );
}
