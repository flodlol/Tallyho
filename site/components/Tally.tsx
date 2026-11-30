/** Pixel tally marks: bars in groups of five, every fifth struck through. Tallyho's own ornament. */
export function Tally({ n }: { n: number }) {
  const groups = Array.from({ length: Math.ceil(n / 5) }, (_, g) => Math.min(5, n - g * 5));
  const w = groups.length * 30 - 6;
  return (
    <svg className="tally" width={w} height="16" viewBox={`0 0 ${w} 16`} aria-hidden="true">
      {groups.map((c, g) => (
        <g key={g} transform={`translate(${g * 30} 0)`}>
          {Array.from({ length: Math.min(c, 4) }, (_, i) => <rect key={i} x={2 + i * 5} y={1} width={2} height={14} />)}
          {c === 5 && Array.from({ length: 7 }, (_, i) => <rect key={`s${i}`} x={i * 3 + 1} y={13 - i * 2} width={3} height={2} />)}
        </g>
      ))}
    </svg>
  );
}
