"use client";

import { useState } from "react";

const TOTAL = 2_814_309_552;

/** The app's big readout. Click it to switch between the full and the short number, like in Tallyho. */
export function Odometer() {
  const [short, setShort] = useState(false);
  return (
    <div>
      <button className="odo" onClick={() => setShort(!short)} title="Click to switch">
        {short ? "2.8B" : TOTAL.toLocaleString("en-US")}
      </button>
      <div className="muted small">tokens this year · click the number</div>
    </div>
  );
}
