"use client";

import { useEffect, useState } from "react";
import { Flap } from "./Flap";
import { reducedMotion, useReveal } from "./motion";

const TOTAL = 2_814_309_552;
const WEEKS = 53;

// Deterministic example year: quiet start, busier over time, lighter weekends.
const LEVELS = (() => {
  let seed = 11;
  const rnd = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
  return Array.from({ length: WEEKS * 7 }, (_, i) => {
    const week = Math.floor(i / 7), day = i % 7;
    const busy = 0.2 + week / 70 - (day >= 5 ? 0.28 : 0);
    const r = rnd();
    return r > busy + 0.3 ? 0 : Math.min(4, Math.floor((r + busy) * 3.1));
  });
})();

/** The odometer counts up while the year fills in, week by week. */
export function History() {
  const [ref, state, seen] = useReveal<HTMLDivElement>();
  const [shown, setShown] = useState(TOTAL);
  const [short, setShort] = useState(false);

  useEffect(() => {
    if (!seen || reducedMotion()) return;
    const t0 = performance.now();
    let raf = 0;
    const step = (now: number) => {
      const p = Math.min(1, (now - t0) / 2200);
      setShown(Math.round(TOTAL * (1 - Math.pow(1 - p, 4))));
      if (p < 1) raf = requestAnimationFrame(step);
    };
    raf = requestAnimationFrame(step);
    return () => cancelAnimationFrame(raf);
  }, [seen]);

  return (
    <div className="history lcd" ref={ref} data-reveal={state}>
      <button className="odo" onClick={() => setShort(!short)} title="Click to switch, like in the app">
        <Flap text={short ? "2.8B" : shown.toLocaleString("en-US")} width={13} right play={seen} />
      </button>
      <div className="px dim odo-label">tokens in a year · example · click the number</div>
      <div className="heat" aria-label="A year of daily token usage (example)" role="img">
        {LEVELS.map((lv, i) => (
          <i key={i} style={{ ["--lv" as string]: `var(--h${lv})`, ["--w" as string]: Math.floor(i / 7) }} />
        ))}
      </div>
      <div className="heat-key px dim">
        less {[0, 1, 2, 3, 4].map((l) => <i key={l} style={{ background: `var(--h${l})` }} />)} more
      </div>
    </div>
  );
}
