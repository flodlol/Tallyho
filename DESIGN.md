---
name: Tallyho — "Meter"
description: A quiet utility meter for AI token consumption. Pixel numerals, square cells, hairlines.
colors:
  light-ground: "#f7f7f5"
  light-ink: "#141414"
  light-ink-2: "#5c5c59"
  light-rule: "#dcdcd7"
  light-cell-empty: "#e6e6e1"
  dark-ground: "#101112"
  dark-ink: "#e9e9e6"
  dark-ink-2: "#a3a3a0"
  dark-rule: "#27292b"
  dark-cell-empty: "#1f2022"
  codex-light: "#2f7fd8"
  claude-light: "#d9693f"
  opencode-light: "#0f9e8a"
  copilot-light: "#8a5cd6"
  gemini-light: "#d24f8a"
  codex-dark: "#4a95ea"
  claude-dark: "#e07a52"
  opencode-dark: "#1db39c"
  copilot-dark: "#a07ef0"
  gemini-dark: "#e2659c"
  critical: "#d93a3a"
  critical-dark: "#ef5a5a"
  warn: "#e0a100"
  warn-dark: "#f0b429"
  on-critical: "#fff"
  tip-ground: "#18191b"
  tip-ink: "#e9e9e6"
  tip-ink-2: "#a3a3a0"
  tip-rule: "#34363a"
typography:
  pixel:
    fontFamily: "Departure Mono, ui-monospace, monospace"
    fontSize: "11px"
    lineHeight: 1.0
  pixel-readout:
    fontFamily: "Departure Mono"
    fontSize: "44px"
  pixel-figure:
    fontFamily: "Departure Mono"
    fontSize: "22px"
  ui:
    fontFamily: "system-ui, -apple-system, Segoe UI Variable Text, Segoe UI, sans-serif"
    fontSize: "13px"
    lineHeight: 1.45
  ui-small:
    fontFamily: "system-ui, -apple-system, Segoe UI Variable Text, Segoe UI, sans-serif"
    fontSize: "12px"
    lineHeight: 1.45
rounded:
  none: "0px"
spacing:
  cell: "6px"
  unit: "4px"
  gutter: "24px"
---

## Overview
"Meter": the app reads like the display of a utility meter, not a dashboard. One odometer readout at the top, everything quantitative drawn in square cells, everything else ink on a flat ground separated by 1px rules. No cards, no rounded corners, no shadows, no gradients, no glow.

## Colors
Restrained. Neutral ground and ink carry the surface; color appears only as tool identity inside data (cells, dots) and as the single critical red for a limit that is full. Both themes are first-class and follow the OS (`prefers-color-scheme`). Tool hues are validated as a categorical set (adjacent CVD ΔE ≥ 10) in fixed order codex, claude, opencode, copilot, gemini; they never color text. Heatmaps use a monochrome ink ramp (5 steps), not a hue.

## Typography
Departure Mono (MIT, bundled) for numbers, units, labels and section names, only at multiples of 11px so it renders on its pixel grid (11 / 22 / 44). System UI sans for prose, names, table text and controls at 13px. Sentence case everywhere; no letter-spacing tricks.

## Layout
Full-width rows divided by 1px rules, 24px gutters. Order: header bar → readout line → [usage cells | resets] → [year grid | week×hour grid] → ledger. Under 980px the paired rows stack.

## Shapes
Square. 0 radius on every element, including inputs and buttons. Data marks are square cells: chart cells grow from 6px up to 15px so the tallest column fills the height; meter cells are 9px.

## Components
- Tabs/segmented: pixel-font text, active = ink fill with ground-colored text.
- Buttons: 1px ink-2 border, square; primary = ink fill.
- Meter: 25 square cells × 4%; filled cells in the tool hue, empty cells in cell-empty; label column left, percentage or tag right.
- Tooltip: always a dark raised panel (tip-ground, 1px tip-rule border, soft shadow) in both themes.
- Window: frameless; our own pixel min / max / close (close hides to tray). Header is the drag region.
- Icons: drawn as 11×11 pixel bitmaps (refresh, gear), currentColor.
- Resets: "Next reset" countdown box (1px ink border, 44px pixel numerals) above per-account blocks in tool order (Claude accounts, Codex, Copilot, opencode, Gemini). Tags: soon (ink), ≥90% (warn), full (critical). Errors sit in a dashed box and always say how to fix it.

## Do's and Don'ts
- Do quantize charts into whole cells; never smooth bars or lines.
- Do keep secondary stats inline in the readout line, separated by rules.
- Don't add cards, shadows, rounded corners, gradients or glass.
- Don't use the pixel font off its 11px grid or for long prose.
- Don't color text with tool hues; pair a colored square with ink text.

## Website (site/)
The site is Meter at page scale and shows the real app: `site/scripts/copy-app.mjs` copies `app/ui` unchanged into the site, and `site/demo/demo.js` stands in for the backend with made-up data, so every app view on the page is the actual interface (scaled iframes, clickable). Around it, only the app's own grammar: the brand and segmented tabs in the top bar, block heads with a 1px rule, the readout line (`dt`/`dd` figures), the ledger table, and the "Next reset" box for downloads. Headlines are Departure Mono at 66/44/33/22px, sentence case. The section ornament is a pixel tally mark (bars in fives, the fifth struck). The hero is an exploded view: the live app window at half size with its key parts pulled out as magnified live crops (`Crop`: a region of the 1400 × 860 app), joined to where they live by dashed 1px leaders ending in a cell, each with a tally-numbered callout. Later sections collage magnified crops instead of whole windows. The logo is the README's 6×6 cell mark drawn as SVG. Real desktop objects (a macOS notification, the Windows widget, the macOS widget) keep their platforms' own shapes. Compositions are fixed-size stages scaled to the column and become a plain stack under 760px. Plain ground, no background texture, no ticker. Motion: only the notification arriving; the app itself is live.
