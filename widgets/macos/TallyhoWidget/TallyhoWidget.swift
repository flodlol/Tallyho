import SwiftUI
import WidgetKit

// MARK: - Snapshot (written by the Tallyho app every minute to the
// App Group container: ~/Library/Group Containers/group.app.tallyho/snapshot.json)

struct PeriodTotal: Codable { let tokens: Int64; let cost: Double }
struct SnapLimit: Codable, Identifiable {
    let id: String
    let provider: String
    let account: String
    let label: String
    let used_percent: Double
    let resets_at: Int64?
    let visible: Bool
    let error: String?
}
struct Renewal: Codable { let name: String; let date: String; let days: Int64 }
struct Snapshot: Codable {
    let generated_at: Int64
    let today: PeriodTotal
    let week: PeriodTotal
    let month: PeriodTotal
    let all_time: PeriodTotal
    let headline_period: String
    let headline: PeriodTotal
    let spark14: [Int64]
    let limits: [SnapLimit]
    let renewals: [Renewal]
}

enum Store {
    /// Set at build time (Info.plist TallyhoAppGroup = "<TEAMID>.tallyho" on release builds).
    static let group = (Bundle.main.object(forInfoDictionaryKey: "TallyhoAppGroup") as? String)
        .flatMap { $0.isEmpty || $0.hasPrefix("$(") ? nil : $0 } ?? "group.app.tallyho"
    static func load() -> Snapshot? {
        guard let dir = FileManager.default.containerURL(forSecurityApplicationGroupIdentifier: group),
              let data = try? Data(contentsOf: dir.appendingPathComponent("snapshot.json")) else { return nil }
        return try? JSONDecoder().decode(Snapshot.self, from: data)
    }
}

// MARK: - Timeline

struct Entry: TimelineEntry {
    let date: Date
    let snap: Snapshot?
}

struct Provider: TimelineProvider {
    func placeholder(in context: Context) -> Entry { Entry(date: .now, snap: nil) }
    func getSnapshot(in context: Context, completion: @escaping (Entry) -> Void) {
        completion(Entry(date: .now, snap: Store.load()))
    }
    func getTimeline(in context: Context, completion: @escaping (Timeline<Entry>) -> Void) {
        // WidgetKit budgets refreshes; every 5 minutes is honoured in practice.
        // Reset countdowns use Text(date, style: .relative) and tick on their own.
        let entry = Entry(date: .now, snap: Store.load())
        completion(Timeline(entries: [entry], policy: .after(.now.addingTimeInterval(300))))
    }
}

// MARK: - Formatting

func tok(_ n: Int64) -> String {
    let v = Double(n)
    switch v {
    case 1e9...: return String(format: "%.2fB", v / 1e9)
    case 1e6...: return String(format: "%.1fM", v / 1e6)
    case 1e3...: return String(format: "%.0fK", v / 1e3)
    default: return "\(n)"
    }
}
func usd(_ v: Double) -> String { String(format: "$%.2f", v) }
let names = ["claude": "Claude", "codex": "Codex", "copilot": "Copilot", "opencode": "opencode", "gemini": "Gemini"]
let providerColors: [String: Color] = [
    "codex": Color(red: 0.20, green: 0.55, blue: 0.93), "claude": Color(red: 0.91, green: 0.40, blue: 0.14),
    "opencode": Color(red: 0.0, green: 0.66, blue: 0.53), "copilot": Color(red: 0.82, green: 0.56, blue: 0.02),
    "gemini": Color(red: 0.89, green: 0.30, blue: 0.55),
]
func periodLabel(_ p: String) -> String {
    ["week": "this week", "month": "this month", "all": "all time"][p] ?? "today"
}

// MARK: - Views

struct LimitRow: View {
    let l: SnapLimit
    var compact = false
    var body: some View {
        let pct = min(max(l.used_percent, 0), 100)
        let tint: Color = pct >= 90 ? .red : pct >= 70 ? .orange : (providerColors[l.provider] ?? .accentColor)
        VStack(alignment: .leading, spacing: 2) {
            HStack {
                Text(compact ? "\(names[l.provider] ?? l.provider) \(l.label)" : "\(names[l.provider] ?? l.provider) \(l.account) · \(l.label)")
                    .font(.caption).lineLimit(1)
                Spacer(minLength: 4)
                Text("\(Int(pct.rounded()))%").font(.caption.bold()).monospacedDigit()
            }
            ProgressView(value: pct, total: 100).tint(tint).controlSize(.small)
            if let r = l.resets_at, Double(r) / 1000 > Date.now.timeIntervalSince1970 {
                (Text("resets in ") + Text(Date(timeIntervalSince1970: Double(r) / 1000), style: .relative))
                    .font(.caption2).foregroundStyle(.secondary).lineLimit(1)
            }
        }
    }
}

struct Spark: View {
    let values: [Int64]
    var body: some View {
        GeometryReader { g in
            let maxV = max(values.max() ?? 1, 1)
            HStack(alignment: .bottom, spacing: 2) {
                ForEach(values.indices, id: \.self) { i in
                    RoundedRectangle(cornerRadius: 1.5)
                        .fill(i == values.count - 1 ? Color.accentColor : Color.accentColor.opacity(0.45))
                        .frame(height: max(2, g.size.height * CGFloat(values[i]) / CGFloat(maxV)))
                }
            }
        }
    }
}

struct WidgetView: View {
    @Environment(\.widgetFamily) var family
    let entry: Entry

    var body: some View {
        if let s = entry.snap {
            let limits = s.limits.filter { $0.visible }
            switch family {
            case .systemSmall:
                VStack(alignment: .leading, spacing: 4) {
                    Text("Tokens \(periodLabel(s.headline_period))").font(.caption2).foregroundStyle(.secondary)
                    Text(tok(s.headline.tokens)).font(.title.bold()).monospacedDigit().minimumScaleFactor(0.6)
                    Text(usd(s.headline.cost)).font(.caption).foregroundStyle(.secondary)
                    Spacer(minLength: 2)
                    if let l = limits.first { LimitRow(l: l, compact: true) }
                }
            case .systemMedium:
                HStack(alignment: .top, spacing: 14) {
                    VStack(alignment: .leading, spacing: 4) {
                        Text("Tokens \(periodLabel(s.headline_period))").font(.caption2).foregroundStyle(.secondary)
                        Text(tok(s.headline.tokens)).font(.title.bold()).monospacedDigit().minimumScaleFactor(0.6)
                        Text("\(usd(s.headline.cost)) API value").font(.caption).foregroundStyle(.secondary)
                        Spark(values: s.spark14).frame(height: 30)
                    }
                    .frame(maxWidth: 130)
                    VStack(alignment: .leading, spacing: 6) {
                        ForEach(limits.prefix(3)) { LimitRow(l: $0, compact: true) }
                        if limits.isEmpty { Text("No limits yet").font(.caption).foregroundStyle(.secondary) }
                    }
                }
            default:
                VStack(alignment: .leading, spacing: 8) {
                    HStack(alignment: .firstTextBaseline) {
                        VStack(alignment: .leading) {
                            Text("Tokens \(periodLabel(s.headline_period))").font(.caption2).foregroundStyle(.secondary)
                            Text(tok(s.headline.tokens)).font(.largeTitle.bold()).monospacedDigit()
                        }
                        Spacer()
                        Text(usd(s.headline.cost)).font(.title3.bold())
                    }
                    HStack {
                        ForEach([("Today", s.today), ("Week", s.week), ("Month", s.month), ("All", s.all_time)], id: \.0) { item in
                            VStack(alignment: .leading) {
                                Text(item.0).font(.caption2).foregroundStyle(.secondary)
                                Text(tok(item.1.tokens)).font(.callout.bold()).monospacedDigit()
                            }
                            .frame(maxWidth: .infinity, alignment: .leading)
                        }
                    }
                    Spark(values: s.spark14).frame(height: 34)
                    Divider()
                    ForEach(limits.prefix(5)) { LimitRow(l: $0) }
                    Spacer(minLength: 0)
                    if let r = s.renewals.first {
                        Text("\(r.name) renews in \(r.days)d (\(r.date))").font(.caption2).foregroundStyle(.secondary)
                    }
                }
            }
        } else {
            VStack(alignment: .leading, spacing: 6) {
                Text("Tallyho").font(.headline)
                Text("Open the Tallyho app to start tracking.").font(.caption).foregroundStyle(.secondary)
            }
        }
    }
}

@main
struct TallyhoWidget: Widget {
    var body: some WidgetConfiguration {
        StaticConfiguration(kind: "TallyhoWidget", provider: Provider()) { entry in
            WidgetView(entry: entry).containerBackground(.fill.tertiary, for: .widget)
        }
        .configurationDisplayName("Token usage")
        .description("Total tokens, plan limits and when they reset.")
        .supportedFamilies([.systemSmall, .systemMedium, .systemLarge])
    }
}
