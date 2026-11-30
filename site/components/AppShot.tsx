"use client";

import { useEffect, useRef, useState } from "react";

/**
 * The real Tallyho app (public/app, copied from app/ui) running on demo data,
 * rendered at its true window size and scaled to fit the column. Click around:
 * it is the actual interface.
 */
export function AppShot({
  page = "overview",
  width = 1400,
  height = 860,
  label,
}: {
  page?: string;
  width?: number;
  height?: number;
  label: string;
}) {
  const box = useRef<HTMLDivElement>(null);
  const [scale, setScale] = useState(0);
  // In a phone column the app renders at a narrower window size, so it stays readable.
  const [size, setSize] = useState({ w: width, h: height });

  useEffect(() => {
    const el = box.current!;
    const ro = new ResizeObserver(([e]) => {
      const cw = e.contentRect.width;
      const s = cw < 640 ? { w: 900, h: Math.round(height * 1.25) } : { w: width, h: height };
      setSize(s);
      setScale(cw / s.w);
    });
    ro.observe(el);
    return () => ro.disconnect();
  }, [width, height]);

  return (
    <div className="appshot" ref={box} style={{ aspectRatio: `${size.w} / ${size.h}` }}>
      <iframe
        src={`/app/index.html#${page}`}
        title={label}
        loading="lazy"
        width={size.w}
        height={size.h}
        style={{ transform: `scale(${scale})`, visibility: scale ? "visible" : "hidden" }}
      />
    </div>
  );
}
