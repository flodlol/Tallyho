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

## Website (site/): "Arrivals"
The marketing page extends Meter into a station concourse. The page ground follows the system theme; every data display is a dark LED board in both themes (like the tooltip): `#0c0d0e` panel, `#1b1c1f` tiles with a 1px seam, warm `#efece2` LED ink, amber `#f0b429` for board chrome only, dark tool hues as lamps. Text on boards is split-flap tiles in Departure Mono (22px, 11px under 680px) that riffle and settle; changed characters flip (110ms, 3 steps). The background is a fixed dot-matrix of 4px cells on a 16px pitch whose cells light in tool hues and fade. Motion is stepped, never smooth easing on data; everything renders final without JavaScript and holds still under reduced motion. Boards may carry an offset soft shadow (they are physical objects); nothing else does. All example data is labelled as an example.
