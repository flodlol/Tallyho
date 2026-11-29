using System.Globalization;
using System.Text.Json.Nodes;

namespace TallyhoWidgets;

/// Builds Adaptive Card 1.5 JSON for the three widget sizes.
static class Card
{
    static readonly Dictionary<string, string> Names = new()
    {
        ["claude"] = "Claude", ["codex"] = "Codex", ["copilot"] = "Copilot",
        ["opencode"] = "opencode", ["gemini"] = "Gemini",
    };

    public static JsonObject Build(JsonNode? s, string size)
    {
        var body = new JsonArray();
        if (s is null)
        {
            body.Add(Text("Tallyho", "Bolder", "Medium"));
            body.Add(Text("Start the Tallyho app to see your usage here.", wrap: true, subtle: true));
            return Wrap(body);
        }

        long gen = s["generated_at"]?.GetValue<long>() ?? 0;
        bool stale = DateTimeOffset.UtcNow.ToUnixTimeMilliseconds() - gen > 10 * 60_000;
        string period = s["headline_period"]?.GetValue<string>() ?? "today";
        var headline = s["headline"];
        string periodLabel = period switch { "week" => "this week", "month" => "this month", "all" => "all time", _ => "today" };

        // Header: big number + cost
        body.Add(new JsonObject
        {
            ["type"] = "ColumnSet",
            ["columns"] = new JsonArray
            {
                Column("stretch", new JsonArray
                {
                    Text($"Tokens {periodLabel}", subtle: true, size: "Small"),
                    Text(Tok(headline?["tokens"]), "Bolder", size == "small" ? "Large" : "ExtraLarge", spacing: "None"),
                }),
                Column("auto", new JsonArray
                {
                    Text("API value", subtle: true, size: "Small", align: "Right"),
                    Text(Usd(headline?["cost"]), "Bolder", "Medium", align: "Right", spacing: "None"),
                }, vAlign: "Bottom"),
            },
        });

        if (size == "large")
        {
            var cols = new JsonArray();
            foreach (var (k, label) in new[] { ("today", "Today"), ("week", "Week"), ("month", "Month"), ("all_time", "All time") })
                cols.Add(Column("stretch", new JsonArray
                {
                    Text(label, subtle: true, size: "Small"),
                    Text(Tok(s[k]?["tokens"]), "Bolder", spacing: "None"),
                }));
            body.Add(new JsonObject { ["type"] = "ColumnSet", ["columns"] = cols, ["spacing"] = "Medium", ["separator"] = true });
        }

        var limits = (s["limits"] as JsonArray ?? new JsonArray())
            .Where(l => l?["visible"]?.GetValue<bool>() == true).ToList();
        int maxLimits = size switch { "small" => 1, "medium" => 3, _ => 6 };
        bool first = true;
        foreach (var l in limits.Take(maxLimits))
        {
            body.Add(LimitRow(l!, size, first));
            first = false;
        }
        if (limits.Count == 0 && size != "small")
            body.Add(Text("No limits yet. They appear after the app's first refresh.", subtle: true, size: "Small", wrap: true));

        if (size == "large")
        {
            var ren = s["renewals"] as JsonArray;
            if (ren is { Count: > 0 })
            {
                var parts = ren.Take(3).Select(r => $"{r!["name"]} in {r["days"]}d");
                body.Add(Text("Renews: " + string.Join(" · ", parts), subtle: true, size: "Small", wrap: true, spacing: "Medium"));
            }
        }

        string updated = DateTimeOffset.FromUnixTimeMilliseconds(gen).ToLocalTime().ToString("HH:mm", CultureInfo.InvariantCulture);
        if (size != "small" || stale)
            body.Add(Text(stale ? $"⚠ Not updated since {updated}. Is the app running?" : $"Updated {updated}",
                subtle: true, size: "Small", spacing: "Small", wrap: true));

        return Wrap(body, size != "small");
    }

    static JsonObject LimitRow(JsonNode l, string size, bool first)
    {
        double pct = Math.Clamp(l["used_percent"]?.GetValue<double>() ?? 0, 0, 100);
        string provider = l["provider"]?.GetValue<string>() ?? "";
        string name = $"{(Names.TryGetValue(provider, out var n) ? n : provider)} {l["account"]} · {l["label"]}";
        if (size == "small") name = $"{(Names.TryGetValue(provider, out var sn) ? sn : provider)} {l["label"]}";
        string resets = l["resets_in"]?.GetValue<string>() is { } r ? $"resets in {r}" : "";
        string style = pct >= 90 ? "attention" : pct >= 70 ? "warning" : "accent";

        var items = new JsonArray
        {
            new JsonObject
            {
                ["type"] = "ColumnSet",
                ["columns"] = new JsonArray
                {
                    Column("stretch", new JsonArray { Text(name, size: "Small", wrap: false) }),
                    Column("auto", new JsonArray { Text($"{pct:0}%", "Bolder", "Small") }),
                },
            },
            Bar(pct, style),
        };
        if (resets != "") items.Add(Text(resets, subtle: true, size: "Small", spacing: "None"));
        return new JsonObject
        {
            ["type"] = "Container",
            ["spacing"] = first ? "Medium" : "Small",
            ["separator"] = first,
            ["items"] = items,
        };
    }

    /// Progress bar: two weighted columns, filled part styled by severity.
    static JsonObject Bar(double pct, string style)
    {
        int used = (int)Math.Round(pct), free = 100 - used;
        var cols = new JsonArray();
        if (used > 0)
            cols.Add(new JsonObject { ["type"] = "Column", ["width"] = used, ["style"] = style, ["minHeight"] = "5px", ["items"] = new JsonArray() });
        if (free > 0)
            cols.Add(new JsonObject { ["type"] = "Column", ["width"] = free, ["style"] = "emphasis", ["minHeight"] = "5px", ["items"] = new JsonArray() });
        return new JsonObject { ["type"] = "ColumnSet", ["spacing"] = "Small", ["columns"] = cols };
    }

    static JsonObject Wrap(JsonArray body, bool refresh = false)
    {
        var card = new JsonObject
        {
            ["type"] = "AdaptiveCard",
            ["$schema"] = "http://adaptivecards.io/schemas/adaptive-card.json",
            ["version"] = "1.5",
            ["body"] = body,
        };
        if (refresh)
            card["actions"] = new JsonArray { new JsonObject { ["type"] = "Action.Execute", ["title"] = "Refresh", ["verb"] = "refresh" } };
        return card;
    }

    static JsonObject Column(string width, JsonArray items, string? vAlign = null)
    {
        var c = new JsonObject { ["type"] = "Column", ["width"] = width, ["items"] = items };
        if (vAlign != null) c["verticalContentAlignment"] = vAlign;
        return c;
    }

    static JsonObject Text(string text, string? weight = null, string? size = null, bool wrap = false,
        bool subtle = false, string? spacing = null, string? align = null)
    {
        var t = new JsonObject { ["type"] = "TextBlock", ["text"] = text, ["wrap"] = wrap };
        if (weight != null) t["weight"] = weight;
        if (size != null) t["size"] = size;
        if (subtle) t["isSubtle"] = true;
        if (spacing != null) t["spacing"] = spacing;
        if (align != null) t["horizontalAlignment"] = align;
        return t;
    }

    static string Tok(JsonNode? n)
    {
        double v = n?.GetValue<double>() ?? 0;
        return v switch
        {
            >= 1e9 => (v / 1e9).ToString("0.00", CultureInfo.InvariantCulture) + "B",
            >= 1e6 => (v / 1e6).ToString("0.0", CultureInfo.InvariantCulture) + "M",
            >= 1e3 => (v / 1e3).ToString("0", CultureInfo.InvariantCulture) + "K",
            _ => v.ToString("0", CultureInfo.InvariantCulture),
        };
    }

    static string Usd(JsonNode? n) => "$" + (n?.GetValue<double>() ?? 0).ToString("#,0.00", CultureInfo.InvariantCulture);
}
