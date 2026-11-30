"use client";

import { useEffect, useState } from "react";
import { reducedMotion, useInView } from "./motion";

// Shortened, made-up lines in the shape each tool really writes.
const LINES = [
  { tool: "claude", src: "~/.claude/projects/…/4e1a.jsonl", text: '"usage":{"input_tokens":1204,"output_tokens":388}', tokens: 1592 },
  { tool: "codex", src: "~/.codex/sessions/…/rollout.jsonl", text: '"type":"token_count","total_token_usage":{"input":8811}', tokens: 8811 },
  { tool: "opencode", src: "opencode.db · message", text: "tokens.input 3020 · tokens.output 512", tokens: 3532 },
  { tool: "copilot", src: "session-store.db · row 8812", text: "prompt 2210 · completion 431", tokens: 2641 },
  { tool: "gemini", src: "antigravity · conversation.db", text: "usage { in: 2201, out: 140, cache_read: 960 }", tokens: 3301 },
  { tool: "claude", src: "~/.claude/projects/…/9b20.jsonl", text: '"usage":{"cache_read_input_tokens":40210}', tokens: 40210 },
  { tool: "codex", src: "~/.codex/sessions/…/rollout.jsonl", text: '"last_token_usage":{"output_tokens":1290}', tokens: 1290 },
];

const CAP = 280;
const START = 184_207_331;

type Drop = { id: number; tool: string };

/** Log lines arrive on the left; each becomes cells in the tally on the right. */
export function Pipeline() {
  const [ref, seen] = useInView<HTMLDivElement>();
  const [feed, setFeed] = useState(() => LINES.slice(0, 4).map((l, i) => ({ ...l, id: i })));
  const [cells, setCells] = useState<Drop[]>(() =>
    Array.from({ length: 150 }, (_, i) => ({ id: -i - 1, tool: LINES[(i * 3) % LINES.length].tool })),
  );
  const [total, setTotal] = useState(START);

  useEffect(() => {
    if (!seen || reducedMotion()) return;
    let n = 4;
    let id = 1000;
    const t = window.setInterval(() => {
      const line = { ...LINES[n % LINES.length], id: n };
      n++;
      setFeed((f) => [line, ...f].slice(0, 5));
      const drops = Math.max(1, Math.min(6, Math.round(Math.log2(line.tokens / 400))));
      setCells((c) => {
        const next = [...c, ...Array.from({ length: drops }, () => ({ id: id++, tool: line.tool }))];
        return next.length > CAP ? next.slice(next.length - 150) : next;
      });
      setTotal((v) => v + line.tokens);
    }, 1100);
    return () => window.clearInterval(t);
  }, [seen]);

  return (
    <div className="pipe" ref={ref}>
      <div className="pipe-log lcd">
        <div className="panel-head px">
          <span>Logs on your disk</span>
          <span className="dim">read-only</span>
        </div>
        <ol>
          {feed.map((l) => (
            <li key={l.id} style={{ ["--tool" as string]: `var(--c-${l.tool})` }}>
              <span className="px src"><i className="dot" />{l.src}</span>
              <code>{l.text}</code>
            </li>
          ))}
        </ol>
      </div>

      <div className="pipe-arrow" aria-hidden="true">
        {Array.from({ length: 7 }, (_, i) => <i key={i} style={{ animationDelay: `${i * 110}ms` }} />)}
      </div>

      <div className="pipe-tally lcd">
        <div className="panel-head px">
          <span>Tallied</span>
          <span className="dim">deduplicated</span>
        </div>
        <div className="tally-num px" aria-live="off">{total.toLocaleString("en-US")}</div>
        <div className="tally-grid" aria-hidden="true">
          {cells.map((c) => <i key={c.id} style={{ background: `var(--c-${c.tool})` }} />)}
        </div>
      </div>
    </div>
  );
}
