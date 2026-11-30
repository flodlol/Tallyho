"use client";

import { useReveal } from "./motion";

const TOOLS = [
  { tool: "claude", name: "Claude Code", pct: 46 },
  { tool: "codex", name: "Codex", pct: 27 },
  { tool: "opencode", name: "opencode", pct: 12 },
  { tool: "copilot", name: "Copilot", pct: 9 },
  { tool: "gemini", name: "Gemini", pct: 6 },
];

// Example repositories; the app groups by the GitHub owner/repo of each session.
const PROJECTS = [
  { name: "you/web-app", tokens: "1.12B", value: "$2,310", cells: 20, tool: "claude" },
  { name: "you/api", tokens: "642M", value: "$1,204", cells: 12, tool: "codex" },
  { name: "you/dotfiles", tokens: "208M", value: "$388", cells: 4, tool: "opencode" },
  { name: "you/blog", tokens: "96M", value: "$171", cells: 2, tool: "copilot" },
];

export function Split() {
  const [ref, state] = useReveal<HTMLDivElement>();
  const cells = TOOLS.flatMap((t) => Array.from({ length: t.pct }, () => t.tool));
  return (
    <div className="split lcd" ref={ref} data-reveal={state}>
      <div className="waffle">
        <div className="waffle-grid" role="img" aria-label="Share of tokens per tool (example)">
          {cells.map((t, i) => (
            <i key={i} style={{ background: `var(--c-${t})`, ["--i" as string]: i }} />
          ))}
        </div>
        <ul>
          {TOOLS.map((t) => (
            <li key={t.tool}>
              <i className="dot" style={{ background: `var(--c-${t.tool})` }} />
              <span>{t.name}</span>
              <b className="px">{t.pct}%</b>
            </li>
          ))}
        </ul>
      </div>
      <table className="ledger">
        <thead>
          <tr className="px">
            <th>Project</th>
            <th />
            <th>Tokens</th>
            <th>API value</th>
          </tr>
        </thead>
        <tbody>
          {PROJECTS.map((p, r) => (
            <tr key={p.name}>
              <td>{p.name}</td>
              <td className="ledger-cells" aria-hidden="true">
                {Array.from({ length: p.cells }, (_, i) => (
                  <i key={i} style={{ background: `var(--c-${p.tool})`, ["--i" as string]: r * 6 + i }} />
                ))}
              </td>
              <td className="px">{p.tokens}</td>
              <td className="px">{p.value}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
