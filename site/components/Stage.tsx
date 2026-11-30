"use client";

import { useEffect, useRef, useState } from "react";

/**
 * A fixed-size composition (design units) scaled to fit its column. Children are placed with
 * <Place>. Under `stackBelow` px the composition is dropped and children simply stack.
 */
export function Stage({
  width,
  height,
  stackBelow = 760,
  children,
  className = "",
}: {
  width: number;
  height: number;
  stackBelow?: number;
  children: React.ReactNode;
  className?: string;
}) {
  const ref = useRef<HTMLDivElement>(null);
  const [cw, setCw] = useState(width);

  useEffect(() => {
    const el = ref.current!;
    const ro = new ResizeObserver(([e]) => setCw(e.contentRect.width));
    ro.observe(el);
    return () => ro.disconnect();
  }, []);

  const stacked = cw < stackBelow;
  const s = Math.min(1, cw / width);
  return (
    <div ref={ref} className={`stage ${stacked ? "stacked" : ""} ${className}`} style={stacked ? undefined : { height: height * s }}>
      <div className="stage-in" style={stacked ? undefined : { width, height, transform: `scale(${s})` }}>
        {children}
      </div>
    </div>
  );
}

export function Place({ x, y, w, z, children, className = "" }: { x: number; y: number; w?: number; z?: number; children: React.ReactNode; className?: string }) {
  return (
    <div className={`place ${className}`} style={{ left: x, top: y, width: w, zIndex: z }}>
      {children}
    </div>
  );
}
