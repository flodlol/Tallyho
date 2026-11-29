using System.Globalization;
using System.Text.Json.Nodes;

namespace TallyhoWidgets;

/// Adaptive Card 1.5 layouts for each widget type and size. Pixel graphics
/// (meters, cell charts) are PNG data URIs drawn by <see cref="Pixel"/>.
static class Card
{
    public const string Usage = "Tallyho_Overview", Resets = "Tallyho_Resets", Next = "Tallyho_NextReset", Today = "Tallyho_Today";

    static readonly Dictionary<string, string> Names = new()
    {
        ["claude"] = "Claude", ["codex"] = "Codex", ["copilot"] = "Copilot", ["opencode"] = "opencode", ["gemini"] = "Gemini",
    };
    static readonly string[] Order = ["claude", "codex", "gemini", "copilot", "opencode"];
    static readonly Dictionary<string, int> WinOrder = new() { ["5h"] = 0, ["daily"] = 1, ["weekly"] = 2, ["weekly-opus"] = 3, ["weekly-sonnet"] = 4, ["monthly"] = 5, ["premium"] = 6 };

    public static JsonObject Build(JsonNode? s, string kind, string size)
    {
        if (s is null)
            return Wrap([Text("Tallyho", weight: "Bolder"), Text("Open Tallyho once to start tracking.", subtle: true, size: "Small", wrap: true)]);
        var body = kind switch
        {
            Resets => ResetsCard(s, size),
            Next => NextCard(s, size),
            Today => TodayCard(s, size),
            _ => UsageCard(s, size),
        };
        if (Stale(s)) body.Add(Text("Not updated recently. Is Tallyho running?", subtle: true, size: "Small", wrap: true, spacing: "Small"));
        return Wrap(body);
    }

    // ------------------------------------------------------------------ Token usage
    static JsonArray UsageCard(JsonNode s, string size)
    {
        var head = s["headline"];
        string period = s["headline_period"]?.GetValue<string>() switch { "week" => "this week", "month" => "this month", "all" => "all time", _ => "today" };
        var spark = (s["spark14"] as JsonArray ?? []).Select(v => v?.GetValue<long>() ?? 0).ToList();
        var body = new JsonArray
        {
            Text($"Tokens {period}", subtle: true, size: "Small"),
            Row(
                Col("stretch", Text(Tok(head?["tokens"]), weight: "Bolder", size: size == "small" ? "Large" : "ExtraLarge", spacing: "None")),
                Col("auto", Text(Usd(head?["cost"]), subtle: true, size: "Small", align: "Right"), vAlign: "Bottom")),
        };
        if (spark.Count > 0)
            body.Add(Img(Pixel.Columns(spark, Pixel.Tool(TopTool(s)), rows: size == "large" ? 10 : 7, size: 10, gap: 3, across: size == "small" ? 1 : 2), "Last 14 days", spacing: "Medium"));
        if (size == "small")
        {
            var top = Limits(s).FirstOrDefault(l => l["visible"]?.GetValue<bool>() == true);
            if (top != null) body.Add(LimitRow(top, compact: true));
            return body;
        }
        if (size == "large")
        {
            body.Add(Row(
                Stat("Today", Tok(s["today"]?["tokens"])), Stat("Week", Tok(s["week"]?["tokens"])),
                Stat("Month", Tok(s["month"]?["tokens"])), Stat("All time", Tok(s["all_time"]?["tokens"]))).Space("Medium"));
        }
        var lims = Limits(s).Where(l => l["visible"]?.GetValue<bool>() == true).Take(size == "large" ? 5 : 2).ToList();
        bool first = true;
        foreach (var l in lims) { body.Add(LimitRow(l, compact: false).Space(first ? "Medium" : "Small", first)); first = false; }
        if (size == "large" && s["renewals"] is JsonArray r && r.Count > 0)
            body.Add(Text("Renews: " + string.Join(" · ", r.Take(3).Select(x => $"{x!["name"]} in {x["days"]}d")), subtle: true, size: "Small", wrap: true, spacing: "Medium"));
        return body;
    }

    // ------------------------------------------------------------------ Resets
    static JsonArray ResetsCard(JsonNode s, string size)
    {
        var body = new JsonArray();
        var next = NextUp(s);
        if (next != null)
        {
            body.Add(Text("Next reset", subtle: true, size: "Small"));
            body.Add(Row(
                Col("auto", Text(Countdown(next), weight: "Bolder", size: "ExtraLarge", spacing: "None")),
                Col("stretch", Text($"{Who(next)} · {next["label"]}", subtle: true, size: "Small", align: "Right", wrap: true), vAlign: "Center")));
        }
        else body.Add(Text("No limits in use right now", subtle: true, size: "Small"));
        if (size == "small") return body;

        // Grouped per account, Claude accounts together, then Codex, …
        var groups = Limits(s).GroupBy(l => (P: l["provider"]!.GetValue<string>(), A: l["account"]!.GetValue<string>()))
            .OrderBy(g => Array.IndexOf(Order, g.Key.P) is var i && i < 0 ? 99 : i).ThenBy(g => g.Key.A).ToList();
        int shown = 0, budget = size == "large" ? 12 : 4;
        foreach (var g in groups)
        {
            if (shown >= budget) break;
            var name = g.Key.A == g.Key.P ? Names.GetValueOrDefault(g.Key.P, g.Key.P) : $"{Names.GetValueOrDefault(g.Key.P, g.Key.P)} {g.Key.A}";
            var items = new JsonArray { Text(name, weight: "Bolder", size: "Small") };
            foreach (var l in g.OrderBy(l => WinOrder.GetValueOrDefault(l["key"]?.GetValue<string>() ?? "", 9)))
            {
                if (shown++ >= budget) break;
                items.Add(WindowRow(l));
            }
            body.Add(new JsonObject { ["type"] = "Container", ["spacing"] = "Medium", ["separator"] = true, ["items"] = items });
        }
        return body;
    }

    // ------------------------------------------------------------------ Next reset (focused)
    static JsonArray NextCard(JsonNode s, string size)
    {
        var up = Limits(s).Where(l => Live(l) && Pct(l) > 0).OrderBy(l => l["resets_at"]!.GetValue<long>()).Take(size == "small" ? 1 : 3).ToList();
        if (up.Count == 0) return [Text("Next reset", subtle: true, size: "Small"), Text("Nothing waiting", weight: "Bolder", size: "Large"), Text("No limit you use is counting down.", subtle: true, size: "Small", wrap: true)];
        var n = up[0];
        var body = new JsonArray
        {
            Text("Next reset", subtle: true, size: "Small"),
            Text(Countdown(n), weight: "Bolder", size: "ExtraLarge", spacing: "None"),
            Text($"{Who(n)} · {n["label"]}", size: "Small", wrap: true, spacing: "Small"),
            Img(Pixel.Meter(Pct(n), Pixel.Tool(n["provider"]!.GetValue<string>()), cells: size == "small" ? 14 : 20), "used", spacing: "Small"),
            Text($"{Pct(n):0}% used · {Local(n["resets_at"]!.GetValue<long>())}", subtle: true, size: "Small", spacing: "Small"),
        };
        foreach (var l in up.Skip(1))
            body.Add(Row(
                Col("stretch", Text($"{Who(l)} · {l["label"]}", size: "Small")),
                Col("auto", Text(Countdown(l), weight: "Bolder", size: "Small"))).Space("Small", sep: l == up[1]));
        return body;
    }

    // ------------------------------------------------------------------ Today by tool
    static JsonArray TodayCard(JsonNode s, string size)
    {
        var tools = (s["today_by_provider"] as JsonArray ?? []).Select(t => (P: t!["provider"]!.GetValue<string>(), T: t["tokens"]!.GetValue<long>()))
            .Where(t => t.T > 0).OrderByDescending(t => t.T).ToList();
        long total = tools.Sum(t => t.T);
        var body = new JsonArray
        {
            Text("Tokens today", subtle: true, size: "Small"),
            Row(
                Col("stretch", Text(Tok(s["today"]?["tokens"]), weight: "Bolder", size: size == "small" ? "Large" : "ExtraLarge", spacing: "None")),
                Col("auto", Text(Usd(s["today"]?["cost"]), subtle: true, size: "Small", align: "Right"), vAlign: "Bottom")),
        };
        if (total == 0) { body.Add(Text("Nothing yet today.", subtle: true, size: "Small")); return body; }
        body.Add(Img(Pixel.Split(tools.Select(t => (t.T, Pixel.Tool(t.P))).ToList(), cells: size == "small" ? 14 : 20), "share by tool", spacing: "Medium"));
        foreach (var t in tools.Take(size == "small" ? 2 : 5))
            body.Add(Row(
                Col("auto", Img(Pixel.Swatch(Pixel.Tool(t.P), 10), Names.GetValueOrDefault(t.P, t.P), stretch: false), vAlign: "Center"),
                Col("stretch", Text(Names.GetValueOrDefault(t.P, t.P), size: "Small")),
                Col("auto", Text($"{Tok(t.T)}  {100.0 * t.T / total:0}%", size: "Small", subtle: true))).Space("Small"));
        return body;
    }

    // ------------------------------------------------------------------ rows
    static JsonObject LimitRow(JsonNode l, bool compact)
    {
        double pct = Pct(l);
        var items = new JsonArray
        {
            Row(Col("stretch", Text(compact ? $"{Names.GetValueOrDefault(Prov(l), Prov(l))} {l["label"]}" : $"{Who(l)} · {l["label"]}", size: "Small")),
                Col("auto", Text(pct >= 100 ? "full" : $"{pct:0}%", weight: "Bolder", size: "Small", color: pct >= 90 ? "Attention" : null))),
            Img(Pixel.Meter(pct, Pixel.Tool(Prov(l)), cells: compact ? 14 : 20), "used", spacing: "Small"),
        };
        if (Live(l) && pct > 0) items.Add(Text($"resets in {Countdown(l)}", subtle: true, size: "Small", spacing: "None"));
        return new JsonObject { ["type"] = "Container", ["spacing"] = "Small", ["items"] = items };
    }

    static JsonObject WindowRow(JsonNode l)
    {
        double pct = Pct(l);
        string when = pct == 0 ? "unused" : Live(l) ? Countdown(l) : "–";
        return Row(
            Col("50px", Text(l["label"]!.GetValue<string>().Replace(" requests", ""), size: "Small", subtle: true), vAlign: "Center"),
            Col("stretch", Img(Pixel.Meter(pct, Pixel.Tool(Prov(l)), cells: 12), "used"), vAlign: "Center"),
            Col("40px", Text(pct >= 100 ? "full" : $"{pct:0}%", size: "Small", weight: "Bolder", align: "Right", color: pct >= 90 ? "Attention" : null), vAlign: "Center"),
            Col("60px", Text(when, size: "Small", subtle: true, align: "Right"), vAlign: "Center")).Space("Small");
    }

    // ------------------------------------------------------------------ data helpers
    static IEnumerable<JsonNode> Limits(JsonNode s) =>
        (s["limits"] as JsonArray ?? []).Where(l => l != null && l["label"]?.GetValue<string>() != "status").Select(l => l!);
    static JsonNode? NextUp(JsonNode s) => Limits(s).Where(l => Live(l) && Pct(l) > 0).OrderBy(l => l["resets_at"]!.GetValue<long>()).FirstOrDefault();
    static string TopTool(JsonNode s) =>
        (s["today_by_provider"] as JsonArray ?? []).OrderByDescending(t => t?["tokens"]?.GetValue<long>() ?? 0)
            .Select(t => t?["provider"]?.GetValue<string>()).FirstOrDefault() ?? "claude";
    static string Prov(JsonNode l) => l["provider"]?.GetValue<string>() ?? "";
    static double Pct(JsonNode l) => Math.Clamp(l["used_percent"]?.GetValue<double>() ?? 0, 0, 100);
    static long Now => DateTimeOffset.UtcNow.ToUnixTimeMilliseconds();
    static bool Live(JsonNode l) => l["resets_at"] is JsonValue v && v.GetValue<long>() > Now;
    static bool Stale(JsonNode s) => Now - (s["generated_at"]?.GetValue<long>() ?? 0) > 10 * 60_000;
    static string Who(JsonNode l)
    {
        string p = Prov(l), a = l["account"]?.GetValue<string>() ?? "";
        return a == p || a == "" ? Names.GetValueOrDefault(p, p) : $"{Names.GetValueOrDefault(p, p)} {a}";
    }
    static string Countdown(JsonNode l)
    {
        long s = Math.Max(0, (l["resets_at"]!.GetValue<long>() - Now) / 1000);
        long d = s / 86400, h = s % 86400 / 3600, m = s % 3600 / 60;
        return d > 0 ? $"{d}d {h}h" : h > 0 ? $"{h}h {m:00}m" : $"{m}m";
    }
    static string Local(long ms) => DateTimeOffset.FromUnixTimeMilliseconds(ms).ToLocalTime().ToString("ddd HH:mm", CultureInfo.InvariantCulture);

    // ------------------------------------------------------------------ card primitives
    static JsonObject Wrap(JsonArray body) => new()
    {
        ["type"] = "AdaptiveCard",
        ["$schema"] = "http://adaptivecards.io/schemas/adaptive-card.json",
        ["version"] = "1.5",
        ["body"] = body,
        // Tapping the widget opens Tallyho.
        ["selectAction"] = new JsonObject { ["type"] = "Action.Execute", ["verb"] = "open" },
    };

    static JsonObject Row(params JsonObject[] cols) => new() { ["type"] = "ColumnSet", ["columns"] = new JsonArray(cols) };

    static JsonObject Col(string width, JsonObject item, string? vAlign = null)
    {
        var c = new JsonObject { ["type"] = "Column", ["width"] = width, ["items"] = new JsonArray(item) };
        if (vAlign != null) c["verticalContentAlignment"] = vAlign;
        return c;
    }

    static JsonObject Stat(string label, string value) =>
        new() { ["type"] = "Column", ["width"] = "stretch", ["items"] = new JsonArray(Text(label, subtle: true, size: "Small"), Text(value, weight: "Bolder", spacing: "None")) };

    // Pixel graphics are drawn large and stretched to the widget's width, so they
    // keep their proportions on every board size instead of rendering tiny.
    static JsonObject Img(string url, string alt, string? spacing = null, bool stretch = true)
    {
        var i = new JsonObject { ["type"] = "Image", ["url"] = url, ["altText"] = alt, ["size"] = stretch ? "Stretch" : "Auto" };
        if (spacing != null) i["spacing"] = spacing;
        return i;
    }

    static JsonObject Text(string text, string? weight = null, string? size = null, bool wrap = false,
        bool subtle = false, string? spacing = null, string? align = null, string? color = null)
    {
        var t = new JsonObject { ["type"] = "TextBlock", ["text"] = text, ["wrap"] = wrap };
        if (weight != null) t["weight"] = weight;
        if (size != null) t["size"] = size;
        if (subtle) t["isSubtle"] = true;
        if (spacing != null) t["spacing"] = spacing;
        if (align != null) t["horizontalAlignment"] = align;
        if (color != null) t["color"] = color;
        return t;
    }

    static JsonObject Space(this JsonObject o, string spacing, bool sep = false)
    {
        o["spacing"] = spacing;
        if (sep) o["separator"] = true;
        return o;
    }

    static string Tok(JsonNode? n) => Tok(n?.GetValue<double>() ?? 0);
    static string Tok(double v) => v switch
    {
        >= 1e9 => (v / 1e9).ToString("0.00", CultureInfo.InvariantCulture) + "B",
        >= 1e6 => (v / 1e6).ToString("0.0", CultureInfo.InvariantCulture) + "M",
        >= 1e3 => (v / 1e3).ToString("0", CultureInfo.InvariantCulture) + "K",
        _ => v.ToString("0", CultureInfo.InvariantCulture),
    };
    static string Usd(JsonNode? n) => "$" + (n?.GetValue<double>() ?? 0).ToString("#,0.00", CultureInfo.InvariantCulture);
}
