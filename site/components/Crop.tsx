"use client";

import { useEffect, useRef, useState } from "react";

const APP_W = 1400;
const APP_H = 860;

/**
 * A live, magnified slice of the real app (public/app on demo data). `x, y, w, h` are in the
 * app's own 1400 × 860 window; `zoom` is the size it is shown at. In a narrow column it shrinks
 * to fit. `full` shows the whole window.
 */
export function Crop({
  page,
  x = 0,
  y = 0,
  w = APP_W,
  h = APP_H,
  zoom = 1,
  label,
}: {
  page: string;
  x?: number;
  y?: number;
  w?: number;
  h?: number;
  zoom?: number;
  label: string;
}) {
  const box = useRef<HTMLDivElement>(null);
  const [z, setZ] = useState(zoom);

  useEffect(() => {
    const el = box.current?.parentElement;
    if (!el) return;
    const ro = new ResizeObserver(() => setZ(Math.min(zoom, el.clientWidth / w || zoom)));
    ro.observe(el);
    return () => ro.disconnect();
  }, [zoom, w]);

  return (
    <div className="crop" ref={box} style={{ width: w * z, height: h * z }}>
      <iframe
        src={`/app/index.html#${page}`}
        title={label}
        loading="lazy"
        width={APP_W}
        height={APP_H}
        tabIndex={-1}
        style={{ transform: `scale(${z}) translate(${-x}px, ${-y}px)` }}
      />
    </div>
  );
}
