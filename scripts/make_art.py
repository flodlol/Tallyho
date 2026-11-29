"""Generates Tallyho's logo and widget artwork (crisp pixel art, centered).

    python scripts/make_art.py

Writes app/icon.svg + app/icon-1024.png (feed to `npx tauri icon`), docs/logo.png,
and the Windows widget package assets (icons + one preview per widget type).
"""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
HEIGHTS = [1, 2, 3, 2, 4, 5]          # the six-column meter
GROUND, INK, EMPTY = "#141414", "#ecece8", "#26282b"
TOOLS = {"claude": "#e07a52", "codex": "#4a95ea", "opencode": "#1db39c", "copilot": "#a07ef0", "gemini": "#e2659c"}


def logo(size, bg=True, empty=True, margin=0.16):
    """Six columns × six rows of square cells, centered on a square canvas."""
    img = Image.new("RGBA", (size, size), GROUND if bg else (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    inner = size * (1 - 2 * margin)
    pitch = inner / 6
    cell = pitch * 0.78
    off = (size - (5 * pitch + cell)) / 2          # exact centering
    for c, h in enumerate(HEIGHTS):
        for r in range(6):
            x = off + c * pitch
            y = off + (5 - r) * pitch
            if r < h:
                d.rectangle([round(x), round(y), round(x + cell) - 1, round(y + cell) - 1], fill=INK)
            elif empty:
                d.rectangle([round(x), round(y), round(x + cell) - 1, round(y + cell) - 1], fill=EMPTY)
    return img


def svg(size=1024, margin=0.16):
    inner = size * (1 - 2 * margin)
    pitch = inner / 6
    cell = pitch * 0.78
    off = (size - (5 * pitch + cell)) / 2
    out = [f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {size} {size}">', f'<rect width="{size}" height="{size}" fill="{GROUND}"/>']
    for c, h in enumerate(HEIGHTS):
        for r in range(6):
            fill = INK if r < h else EMPTY
            out.append(f'<rect x="{off + c * pitch:.1f}" y="{off + (5 - r) * pitch:.1f}" width="{cell:.1f}" height="{cell:.1f}" fill="{fill}"/>')
    out.append("</svg>")
    return "\n".join(out)


def font(size, mono=False):
    if mono:
        p = ROOT / "app/ui/fonts/DepartureMono-Regular.otf"
        if p.exists():
            return ImageFont.truetype(str(p), size)
    for f in ["C:/Windows/Fonts/segoeui.ttf", "/System/Library/Fonts/SFNS.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]:
        if Path(f).exists():
            return ImageFont.truetype(f, size)
    return ImageFont.load_default()


def meter(d, x, y, pct, color, cells=20, cell=10, gap=4):
    filled = round(pct / 100 * cells)
    for i in range(cells):
        d.rectangle([x + i * (cell + gap), y, x + i * (cell + gap) + cell - 1, y + cell - 1], fill=color if i < filled else EMPTY)


def preview(kind, w=600, h=608):
    """Widget picker preview (2x of the board's medium widget)."""
    img = Image.new("RGB", (w, h), "#202020")
    d = ImageDraw.Draw(img)
    sub, big, mono = font(26), font(84), font(22, mono=True)
    p = 40
    if kind == "Overview":
        d.text((p, p), "Tokens this month", fill="#9a9d9f", font=sub)
        d.text((p, p + 34), "6.96B", fill="white", font=big)
        d.text((w - p, p + 90), "$2,172.20", fill="#9a9d9f", font=sub, anchor="rs")
        vals = [3, 5, 4, 2, 6, 8, 5, 7, 9, 6, 4, 8, 10, 7]
        for i, v in enumerate(vals):
            for r in range(10):
                col = TOOLS["claude"] if r < v else (EMPTY if r == 0 else None)
                if col:
                    x, y = p + i * 37, 330 - r * 18
                    d.rectangle([x, y, x + 14, y + 14], fill=col)
                    d.rectangle([x + 17, y, x + 31, y + 14], fill=col)
        rows = [("Claude main · 5-hour", 75, "claude", "resets in 1h 38m"), ("Codex · Weekly", 100, "codex", "resets in 2h 21m")]
        for i, (name, pct, tool, foot) in enumerate(rows):
            y = 380 + i * 105
            d.text((p, y), name, fill="white", font=sub)
            d.text((w - p, y), "full" if pct >= 100 else f"{pct}%", fill="#ef5a5a" if pct >= 90 else "white", font=sub, anchor="ra")
            meter(d, p, y + 42, pct, TOOLS[tool], cells=25, cell=14, gap=7)
            d.text((p, y + 64), foot, fill="#9a9d9f", font=font(22))
    elif kind == "Resets":
        d.text((p, p), "Next reset", fill="#9a9d9f", font=sub)
        d.text((p, p + 34), "1h 15m", fill="white", font=big)
        groups = [("Claude main", [("5-hour", 72, "1h 50m"), ("Weekly", 10, "6d 8h")], "claude"),
                  ("Claude second", [("5-hour", 29, "3h 30m"), ("Weekly", 51, "5d 2h")], "claude"),
                  ("Codex", [("Weekly", 100, "1h 15m")], "codex")]
        y = 180
        for name, wins, tool in groups:
            d.line([p, y - 12, w - p, y - 12], fill="#333")
            d.text((p, y), name, fill="white", font=sub)
            y += 42
            for label, pct, when in wins:
                d.text((p, y), label, fill="#9a9d9f", font=font(22))
                meter(d, p + 110, y + 6, pct, TOOLS[tool], cells=18, cell=12, gap=5)
                d.text((w - p, y), when, fill="#9a9d9f", font=font(22), anchor="ra")
                y += 38
            y += 18
    elif kind == "NextReset":
        d.text((p, p), "Next reset", fill="#9a9d9f", font=sub)
        d.text((p, p + 40), "1h 15m", fill="white", font=font(120))
        d.text((p, 250), "Codex · Weekly", fill="white", font=sub)
        meter(d, p, 300, 100, TOOLS["codex"], cells=25, cell=14, gap=7)
        d.text((p, 335), "100% used · Sun 18:44", fill="#9a9d9f", font=font(22))
        d.line([p, 400, w - p, 400], fill="#333")
        for i, (n, t) in enumerate([("Claude main · 5-hour", "1h 50m"), ("Claude second · 5-hour", "3h 30m")]):
            d.text((p, 420 + i * 44), n, fill="white", font=font(24))
            d.text((w - p, 420 + i * 44), t, fill="white", font=font(24), anchor="ra")
    else:  # Today
        d.text((p, p), "Tokens today", fill="#9a9d9f", font=sub)
        d.text((p, p + 34), "212.4M", fill="white", font=big)
        d.text((w - p, p + 90), "$74.10", fill="#9a9d9f", font=sub, anchor="rs")
        split = [("claude", 21), ("codex", 7), ("gemini", 2)]
        x = p
        for tool, n in split:
            for _ in range(n):
                d.rectangle([x, 200, x + 12, 212], fill=TOOLS[tool]); x += 17
        for i, (tool, label, val) in enumerate([("claude", "Claude", "151.2M  71%"), ("codex", "Codex", "48.9M  23%"), ("gemini", "Gemini", "12.3M  6%")]):
            y = 250 + i * 48
            d.rectangle([p, y + 8, p + 14, y + 22], fill=TOOLS[tool])
            d.text((p + 30, y), label, fill="white", font=sub)
            d.text((w - p, y), val, fill="#9a9d9f", font=sub, anchor="ra")
    return img


def main():
    (ROOT / "app/icon.svg").write_text(svg(), encoding="utf-8")
    logo(1024).save(ROOT / "app/icon-1024.png")
    (ROOT / "docs").mkdir(exist_ok=True)
    logo(512).save(ROOT / "docs/logo.png")
    assets = ROOT / "widgets/windows/TallyhoWidgets/Assets"
    assets.mkdir(parents=True, exist_ok=True)
    for name, size in [("StoreLogo.png", 50), ("Square44x44Logo.png", 44), ("Square150x150Logo.png", 150), ("ProviderIcon.png", 64)]:
        logo(size * 4).resize((size, size), Image.LANCZOS).save(assets / name)
    for kind in ["Overview", "Resets", "NextReset", "Today"]:
        preview(kind).save(assets / f"Screenshot{kind}.png")
    old = assets / "Screenshot.png"
    if old.exists():
        old.unlink()
    print("art written")


if __name__ == "__main__":
    main()
