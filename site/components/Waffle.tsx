const SHARE = [
  { tool: "claude", name: "Claude Code", pct: 46 },
  { tool: "codex", name: "Codex", pct: 27 },
  { tool: "opencode", name: "opencode", pct: 12 },
  { tool: "copilot", name: "Copilot", pct: 9 },
  { tool: "gemini", name: "Gemini", pct: 6 },
];

/** "Where it went": the app's 10×10 waffle, one cell per percent. */
export function Waffle() {
  const cells = SHARE.flatMap((s) => Array.from({ length: s.pct }, () => s.tool));
  return (
    <div className="waffle">
      <div className="waffle-grid" role="img" aria-label="Share of tokens per tool">
        {cells.map((t, i) => <i key={i} style={{ background: `var(--c-${t})` }} />)}
      </div>
      <ul>
        {SHARE.map((s) => (
          <li key={s.tool}>
            <i className="dot" style={{ background: `var(--c-${s.tool})` }} />
            <span>{s.name}</span>
            <b className="px">{s.pct}%</b>
          </li>
        ))}
      </ul>
    </div>
  );
}
