using System.IO.Compression;

namespace TallyhoWidgets;

/// Draws Tallyho's pixel graphics (meters, cell charts) as tiny PNGs and
/// returns them as data URIs for Adaptive Card Image elements.
static class Pixel
{
    // Tool hues (the app's dark-theme steps; they read on light boards too).
    public static readonly Dictionary<string, uint> Tools = new()
    {
        ["codex"] = 0x4A95EA, ["claude"] = 0xE07A52, ["opencode"] = 0x1DB39C,
        ["copilot"] = 0xA07EF0, ["gemini"] = 0xE2659C,
    };
    public const uint Other = 0x8A8D91;
    public const uint Critical = 0xEF5A5A;
    const uint Empty = 0x8080807F; // translucent gray: works on light and dark boards

    public static uint Tool(string p) => Tools.TryGetValue(p, out var c) ? c : Other;

    /// A meter: `cells` squares, the first `pct`% filled.
    public static string Meter(double pct, uint color, int cells = 25, int size = 6, int gap = 2)
    {
        int filled = (int)Math.Round(Math.Clamp(pct, 0, 100) / 100 * cells);
        var img = new Canvas(cells * (size + gap) - gap, size);
        for (int i = 0; i < cells; i++)
            img.Rect(i * (size + gap), 0, size, size, i < filled ? Opaque(color) : Empty);
        return img.ToDataUri();
    }

    /// Daily totals as columns of stacked cells, like the dashboard.
    public static string Columns(IReadOnlyList<long> values, uint color, int rows = 10, int size = 5, int gap = 1, int across = 2)
    {
        long max = Math.Max(1, values.DefaultIfEmpty(0).Max());
        int colW = across * (size + gap);
        var img = new Canvas(values.Count * (colW + gap * 2) - gap * 2, rows * (size + gap) - gap);
        for (int i = 0; i < values.Count; i++)
        {
            int n = values[i] <= 0 ? 0 : Math.Max(1, (int)Math.Round((double)values[i] / max * rows));
            for (int r = 0; r < rows; r++)
                for (int c = 0; c < across; c++)
                    img.Rect(i * (colW + gap * 2) + c * (size + gap), (rows - 1 - r) * (size + gap), size, size,
                        r < n ? Opaque(i == values.Count - 1 ? color : Dim(color)) : (r == 0 ? Empty : 0));
        }
        return img.ToDataUri();
    }

    /// One row of cells split between parts, e.g. today's tokens by tool.
    public static string Split(IReadOnlyList<(long Value, uint Color)> parts, int cells = 40, int size = 6, int gap = 2)
    {
        long total = Math.Max(1, parts.Sum(p => p.Value));
        var counts = parts.Select(p => (int)Math.Floor((double)p.Value / total * cells)).ToArray();
        int left = cells - counts.Sum();
        foreach (var i in parts.Select((p, i) => (rem: (double)p.Value / total * cells % 1, i)).OrderByDescending(x => x.rem).Select(x => x.i))
            if (left-- > 0) counts[i]++;
        var img = new Canvas(cells * (size + gap) - gap, size);
        int k = 0;
        for (int p = 0; p < parts.Count; p++)
            for (int j = 0; j < counts[p] && k < cells; j++, k++)
                img.Rect(k * (size + gap), 0, size, size, Opaque(parts[p].Color));
        for (; k < cells; k++) img.Rect(k * (size + gap), 0, size, size, Empty);
        return img.ToDataUri();
    }

    /// A single square swatch for legends.
    public static string Swatch(uint color, int size = 8)
    {
        var img = new Canvas(size, size);
        img.Rect(0, 0, size, size, Opaque(color));
        return img.ToDataUri();
    }

    static uint Opaque(uint rgb) => (rgb << 8) | 0xFF;
    static uint Dim(uint rgb)
    {
        uint r = (rgb >> 16) & 0xFF, g = (rgb >> 8) & 0xFF, b = rgb & 0xFF;
        return ((r * 6 / 10) << 16) | ((g * 6 / 10) << 8) | (b * 6 / 10);
    }

    /// RGBA canvas with a minimal PNG encoder (zlib via System.IO.Compression).
    sealed class Canvas(int w, int h)
    {
        readonly byte[] px = new byte[w * h * 4];

        public void Rect(int x, int y, int rw, int rh, uint rgba)
        {
            if (rgba == 0) return;
            for (int j = y; j < y + rh && j < h; j++)
                for (int i = x; i < x + rw && i < w; i++)
                {
                    int o = (j * w + i) * 4;
                    px[o] = (byte)(rgba >> 24); px[o + 1] = (byte)(rgba >> 16); px[o + 2] = (byte)(rgba >> 8); px[o + 3] = (byte)rgba;
                }
        }

        public string ToDataUri()
        {
            using var raw = new MemoryStream();
            for (int y = 0; y < h; y++) { raw.WriteByte(0); raw.Write(px, y * w * 4, w * 4); }
            using var z = new MemoryStream();
            using (var zs = new ZLibStream(z, CompressionLevel.Optimal, leaveOpen: true)) raw.WriteTo(zs);

            using var png = new MemoryStream();
            png.Write([0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]);
            var ihdr = new byte[13];
            BE(ihdr, 0, (uint)w); BE(ihdr, 4, (uint)h); ihdr[8] = 8; ihdr[9] = 6; // 8-bit RGBA
            Chunk(png, "IHDR", ihdr);
            Chunk(png, "IDAT", z.ToArray());
            Chunk(png, "IEND", []);
            return "data:image/png;base64," + Convert.ToBase64String(png.ToArray());
        }

        static void Chunk(Stream s, string type, byte[] data)
        {
            var len = new byte[4]; BE(len, 0, (uint)data.Length); s.Write(len);
            var td = new byte[4 + data.Length];
            for (int i = 0; i < 4; i++) td[i] = (byte)type[i];
            data.CopyTo(td, 4);
            s.Write(td);
            var crc = new byte[4]; BE(crc, 0, Crc(td)); s.Write(crc);
        }

        static void BE(byte[] b, int o, uint v) { b[o] = (byte)(v >> 24); b[o + 1] = (byte)(v >> 16); b[o + 2] = (byte)(v >> 8); b[o + 3] = (byte)v; }

        static readonly uint[] Table = Enumerable.Range(0, 256).Select(n =>
        {
            uint c = (uint)n;
            for (int k = 0; k < 8; k++) c = (c & 1) != 0 ? 0xEDB88320 ^ (c >> 1) : c >> 1;
            return c;
        }).ToArray();

        static uint Crc(byte[] d)
        {
            uint c = 0xFFFFFFFF;
            foreach (var b in d) c = Table[(c ^ b) & 0xFF] ^ (c >> 8);
            return c ^ 0xFFFFFFFF;
        }
    }
}
