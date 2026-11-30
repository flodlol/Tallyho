/** A year of daily usage in the app's monochrome ramp. Example data, generated deterministically. */
export function Heatmap() {
  let seed = 7;
  const rnd = () => ((seed = (seed * 16807) % 2147483647) / 2147483647);
  const cells = Array.from({ length: 53 * 7 }, (_, i) => {
    const week = Math.floor(i / 7), day = i % 7;
    const busy = 0.35 + week / 80 - (day >= 5 ? 0.3 : 0);
    const r = rnd();
    return r > busy + 0.25 ? 0 : Math.min(4, Math.floor((r + busy) * 3.2));
  });
  return (
    <div>
      <div className="heat" role="img" aria-label="A year of daily token usage">
        {cells.map((lv, i) => <i key={i} style={{ background: `var(--h${lv})` }} />)}
      </div>
      <div className="heat-key px">
        less {[0, 1, 2, 3, 4].map((l) => <i key={l} style={{ background: `var(--h${l})` }} />)} more
      </div>
    </div>
  );
}
