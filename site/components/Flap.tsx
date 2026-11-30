"use client";

import { useEffect, useRef, useState } from "react";
import { reducedMotion } from "./motion";

const GLYPHS = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";

export function fit(text: string, width: number, right = false) {
  const s = text.toUpperCase();
  return right ? s.padStart(width).slice(-width) : s.padEnd(width).slice(0, width);
}

/**
 * A row of split-flap tiles. The final text is rendered first (works without
 * JavaScript); when `play` turns on, the tiles riffle through letters and
 * settle, and later changes flip only the characters that changed.
 */
export function Flap({
  text,
  width,
  right = false,
  delay = 0,
  play = true,
  className = "",
}: {
  text: string;
  width: number;
  right?: boolean;
  delay?: number;
  play?: boolean;
  className?: string;
}) {
  const target = fit(text, width, right);
  const [shown, setShown] = useState(target);
  const shownRef = useRef(target);
  const played = useRef(false);

  useEffect(() => {
    if (!play) return;
    const first = !played.current;
    played.current = true;
    if (reducedMotion()) {
      shownRef.current = target;
      setShown(target);
      return;
    }
    const left = Array.from(target, (ch, i) =>
      first
        ? ch === " " ? 0 : 3 + delay + (i % 5) + Math.floor(Math.random() * 6)
        : ch !== shownRef.current[i] ? 2 : 0,
    );
    if (!left.some(Boolean)) return;
    const timer = window.setInterval(() => {
      let busy = false;
      let out = "";
      for (let i = 0; i < width; i++) {
        const n = left[i];
        if (n > 0) {
          left[i] = n - 1;
          busy = true;
          out += n === 1 ? target[i] : GLYPHS[Math.floor(Math.random() * GLYPHS.length)];
        } else out += target[i];
      }
      shownRef.current = out;
      setShown(out);
      if (!busy) window.clearInterval(timer);
    }, 55);
    return () => window.clearInterval(timer);
  }, [target, play, delay, width]);

  return (
    <span className={`flap ${className}`}>
      <span className="sr">{text}</span>
      {Array.from(shown, (c, i) => (
        <b key={`${i}:${c}`} aria-hidden="true">
          {c === " " ? " " : c}
        </b>
      ))}
    </span>
  );
}
