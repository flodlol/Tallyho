"use client";

import { useEffect, useState } from "react";
import { reducedMotion, useInView } from "./motion";

/** A macOS notification, the way Tallyho sends one at 90%. Slides in once the hero is in view. */
export function Notification() {
  const [ref, seen] = useInView<HTMLDivElement>("0px");
  const [shown, setShown] = useState(true);
  useEffect(() => {
    if (!reducedMotion()) setShown(false);
  }, []);
  useEffect(() => {
    if (!seen || reducedMotion()) return;
    const t = window.setTimeout(() => setShown(true), 1400);
    return () => window.clearTimeout(t);
  }, [seen]);

  return (
    <div className={`note-os${shown ? " in" : ""}`} ref={ref} role="img" aria-label="Notification: Claude main is at 92% of its 5-hour limit">
      <img src="/logo.png" alt="" width={34} height={34} />
      <div>
        <div className="note-top"><b>Tallyho</b><span>now</span></div>
        <div className="note-title">Claude main is at 92%</div>
        <div className="note-body">5-hour limit · resets in 23m at 10:28</div>
      </div>
    </div>
  );
}

const WIDGET_ROWS = [
  { tool: "claude", name: "Claude main", win: "5-hour", pct: 92, when: "23m" },
  { tool: "claude", name: "Claude second", win: "5-hour", pct: 41, when: "3h 06m" },
  { tool: "codex", name: "Codex", win: "Weekly", pct: 100, when: "1h 15m" },
  { tool: "opencode", name: "opencode", win: "5-hour", pct: 57, when: "2h 50m" },
];

/** The Windows 11 Widget Board card ("Limits and resets", medium). */
export function Widget() {
  return (
    <div className="widget" role="img" aria-label="Tallyho widget on the Windows Widget Board">
      <div className="widget-head">
        <img src="/logo.png" alt="" width={16} height={16} />
        <span>Tallyho</span>
        <span className="widget-dots">···</span>
      </div>
      <div className="widget-title px">Limits and resets</div>
      {WIDGET_ROWS.map((r) => (
        <div className="widget-row" key={r.name}>
          <div className="widget-line">
            <span><i className="sq" style={{ background: `var(--c-${r.tool})` }} />{r.name} <em>{r.win}</em></span>
            <b className="px">{r.pct}%</b>
          </div>
          <div className="widget-meter">
            {Array.from({ length: 20 }, (_, i) => (
              <i key={i} style={i < Math.round(r.pct / 5) ? { background: r.pct >= 100 ? "var(--critical)" : `var(--c-${r.tool})` } : undefined} />
            ))}
          </div>
          <div className="widget-when">back in {r.when}</div>
        </div>
      ))}
    </div>
  );
}

/** The small macOS desktop widget: today's tally and the next reset. */
export function MacWidget() {
  return (
    <div className="macw" role="img" aria-label="Tallyho macOS widget: 412M tokens today, next reset in 23 minutes">
      <div className="macw-k px">Today</div>
      <div className="macw-v px">412.6M</div>
      <div className="macw-bar">
        <i style={{ flex: 46, background: "var(--c-claude)" }} />
        <i style={{ flex: 27, background: "var(--c-codex)" }} />
        <i style={{ flex: 12, background: "var(--c-opencode)" }} />
        <i style={{ flex: 9, background: "var(--c-copilot)" }} />
        <i style={{ flex: 6, background: "var(--c-gemini)" }} />
      </div>
      <div className="macw-k px">Next reset</div>
      <div className="macw-n px">23m</div>
      <div className="macw-who"><i className="sq" style={{ background: "var(--c-claude)" }} />Claude main</div>
    </div>
  );
}
