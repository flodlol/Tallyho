"use client";

import { useEffect, useRef } from "react";
import { reducedMotion } from "./motion";

const TOOLS = ["--c-claude", "--c-codex", "--c-opencode", "--c-copilot", "--c-gemini"];
const PITCH = 16;
const SIZE = 4;
const LIFE = 2600;

/**
 * The page background: a dot-matrix of empty cells. Every so often a cell lights
 * up in a tool's color and fades, like tokens being counted somewhere.
 */
export function CellField() {
  const ref = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    const canvas = ref.current!;
    const ctx = canvas.getContext("2d")!;
    let w = 0, h = 0, cols = 0, rows = 0, raf = 0, last = 0;
    let base = "", colors: string[] = [];
    const lit: { x: number; y: number; c: string; t: number }[] = [];
    const still = reducedMotion();

    const read = () => {
      const s = getComputedStyle(document.documentElement);
      base = s.getPropertyValue("--field").trim();
      colors = TOOLS.map((v) => s.getPropertyValue(v).trim());
    };
    const size = () => {
      const dpr = Math.min(window.devicePixelRatio || 1, 2);
      w = window.innerWidth;
      h = window.innerHeight;
      canvas.width = w * dpr;
      canvas.height = h * dpr;
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      cols = Math.ceil(w / PITCH);
      rows = Math.ceil(h / PITCH);
    };
    const draw = (now: number) => {
      ctx.clearRect(0, 0, w, h);
      ctx.fillStyle = base;
      for (let y = 0; y < rows; y++)
        for (let x = 0; x < cols; x++) ctx.fillRect(x * PITCH, y * PITCH, SIZE, SIZE);
      for (let i = lit.length - 1; i >= 0; i--) {
        const p = lit[i];
        const age = (now - p.t) / LIFE;
        if (age >= 1) { lit.splice(i, 1); continue; }
        ctx.globalAlpha = age < 0.08 ? age / 0.08 : 1 - (age - 0.08) / 0.92;
        ctx.fillStyle = p.c;
        ctx.fillRect(p.x * PITCH, p.y * PITCH, SIZE, SIZE);
      }
      ctx.globalAlpha = 1;
    };
    const spawn = (now: number, n: number) => {
      for (let i = 0; i < n; i++)
        lit.push({
          x: Math.floor(Math.random() * cols),
          y: Math.floor(Math.random() * rows),
          c: colors[Math.floor(Math.random() * colors.length)],
          t: now - (still ? LIFE * 0.3 : 0),
        });
    };
    const loop = (now: number) => {
      raf = requestAnimationFrame(loop);
      if (now - last < 66) return; // ~15 fps is plenty for a meter
      last = now;
      if (lit.length < (cols * rows) / 40) spawn(now, 2);
      draw(now);
    };

    read();
    size();
    if (still) {
      spawn(performance.now(), Math.floor((cols * rows) / 60));
      draw(performance.now());
    } else raf = requestAnimationFrame(loop);

    const onResize = () => { size(); if (still) draw(performance.now()); };
    const scheme = window.matchMedia("(prefers-color-scheme: dark)");
    const onScheme = () => { read(); lit.length = 0; if (still) { spawn(performance.now(), 40); draw(performance.now()); } };
    const onVis = () => {
      cancelAnimationFrame(raf);
      if (!document.hidden && !still) raf = requestAnimationFrame(loop);
    };
    window.addEventListener("resize", onResize);
    scheme.addEventListener("change", onScheme);
    document.addEventListener("visibilitychange", onVis);
    return () => {
      cancelAnimationFrame(raf);
      window.removeEventListener("resize", onResize);
      scheme.removeEventListener("change", onScheme);
      document.removeEventListener("visibilitychange", onVis);
    };
  }, []);

  return <canvas ref={ref} className="field" aria-hidden="true" />;
}
