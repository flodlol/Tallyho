// The Tallyho mark from the README (scripts/make_art.py): a 6×6 grid of cells, lit as a rising tally.
const LIT = [
  [0, 0, 0, 0, 0, 0],
  [0, 0, 0, 0, 0, 1],
  [0, 0, 0, 0, 1, 1],
  [0, 0, 1, 0, 1, 1],
  [0, 1, 1, 1, 1, 1],
  [1, 1, 1, 1, 1, 1],
];

export function Logo({ size = 32, tile = true }: { size?: number; tile?: boolean }) {
  return (
    <svg className={`logo${tile ? " tile" : ""}`} width={size} height={size} viewBox="0 0 64 64" aria-hidden="true">
      {tile && <rect width="64" height="64" className="logo-bg" />}
      {LIT.flatMap((row, y) =>
        row.map((on, x) => (
          <rect key={`${x}${y}`} x={10 + x * 7.5} y={10 + y * 7.5} width="6" height="6" className={on ? "logo-on" : "logo-off"} />
        )),
      )}
    </svg>
  );
}
