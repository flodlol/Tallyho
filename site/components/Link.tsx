"use client";

import { Flap } from "./Flap";
import { useInView } from "./motion";

function Machine({ name, tools, total }: { name: string; tools: [string, number][]; total: string }) {
  return (
    <div className="machine lcd">
      <div className="panel-head px">
        <span>{name}</span>
        <span className="dim">tallyho</span>
      </div>
      <div className="machine-total px">{total}</div>
      <div className="machine-bar" aria-hidden="true">
        {tools.flatMap(([t, n]) => Array.from({ length: n }, (_, i) => <i key={t + i} style={{ background: `var(--c-${t})` }} />))}
      </div>
    </div>
  );
}

/** Two computers, one code, one shared tally. */
export function LinkDevices() {
  const [ref, seen] = useInView<HTMLDivElement>();
  return (
    <div className="link" ref={ref}>
      <Machine name="Desktop · Windows" total="1.9B" tools={[["claude", 9], ["codex", 5], ["copilot", 2]]} />
      <div className="link-mid">
        <span className="px dim">same code on both</span>
        <Flap text="418 207" width={7} play={seen} delay={2} />
        <div className="wire" aria-hidden="true">
          {Array.from({ length: 14 }, (_, i) => <i key={i} style={{ animationDelay: `${i * 90}ms` }} />)}
        </div>
        <span className="px dim">Wi-Fi · encrypted</span>
      </div>
      <Machine name="MacBook · macOS" total="0.9B" tools={[["claude", 4], ["opencode", 3], ["gemini", 1]]} />
    </div>
  );
}
