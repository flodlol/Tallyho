"use client";

import { useEffect, useState } from "react";
import type { Release } from "@/lib/release";

/** Download buttons; the one for the visitor's system comes first. */
export function Download({ release, compact = false }: { release: Release; compact?: boolean }) {
  const [mac, setMac] = useState(false);
  useEffect(() => setMac(/Mac/i.test(navigator.userAgent)), []);

  const win = { label: "Download for Windows", href: release.windows };
  const arm = { label: "Download for Mac", note: "Apple Silicon", href: release.macArm };
  const intel = { label: "Intel Mac", href: release.macIntel };
  const order = mac ? [arm, win] : [win, arm];

  return (
    <div className="dl">
      <a className="btn primary" href={order[0].href}>{order[0].label}</a>
      {!compact && <a className="btn" href={order[1].href}>{order[1].label}</a>}
      <span className="muted small">
        {release.version ? `v${release.version} · ` : ""}
        {mac ? <a href={intel.href}>Intel Mac</a> : <a href={arm.href}>macOS</a>} · free and open source
      </span>
    </div>
  );
}
