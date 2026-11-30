"use client";

import { useEffect, useState } from "react";
import type { Release } from "@/lib/release";
import { Flap } from "./Flap";
import { useInView } from "./motion";

/** The download board. The row for the visitor's system is listed first. */
export function Boarding({ release }: { release: Release }) {
  const [ref, seen] = useInView<HTMLDivElement>();
  const [mac, setMac] = useState(false);
  useEffect(() => setMac(/Mac/i.test(navigator.userAgent)), []);

  const win = { dest: "Windows", detail: "10 / 11 · x64", file: "setup.exe", href: release.windows };
  const arm = { dest: "macOS", detail: "Apple Silicon", file: "aarch64.dmg", href: release.macArm };
  const intel = { dest: "macOS", detail: "Intel", file: "x64.dmg", href: release.macIntel };
  const rows = mac ? [arm, intel, win] : [win, arm, intel];

  return (
    <div className="board boarding lcd" ref={ref}>
      <div className="board-head">
        <span className="px amber">Now boarding</span>
        <span className="px dim">{release.version ? `Tallyho ${release.version}` : "Latest release"}</span>
        <span className="px dim">free · MIT</span>
      </div>
      {rows.map((r, i) => (
        <a className="brow go" href={r.href} key={r.file}>
          <i className="lamp" />
          <Flap text={r.dest} width={7} play={seen} delay={i * 3} />
          <span className="detail">{r.detail}</span>
          <span className="px dim file">{r.file}</span>
          <Flap text="Download" width={8} play={seen} delay={i * 3 + 4} className="cta-flap" />
        </a>
      ))}
    </div>
  );
}
