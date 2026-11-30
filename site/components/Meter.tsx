/** The app's limit meter: 25 square cells, filled in the tool's color. */
export function Meter({ pct, color }: { pct: number; color: string }) {
  const filled = Math.round(pct / 4);
  const fill = pct >= 90 ? "var(--critical)" : color;
  return (
    <div className="meter" role="img" aria-label={`${pct}% used`}>
      {Array.from({ length: 25 }, (_, i) => (
        <i key={i} style={i < filled ? { background: fill } : undefined} />
      ))}
    </div>
  );
}
