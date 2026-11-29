import SwiftUI
import WidgetKit

/// Only exists to carry the widget extension. Launch it once, then add the
/// widget from the desktop / Notification Center widget gallery.
@main
struct HostApp: App {
    init() { WidgetCenter.shared.reloadAllTimelines() }
    var body: some Scene {
        WindowGroup {
            VStack(alignment: .leading, spacing: 8) {
                Text("Tallyho widget installed").font(.headline)
                Text("Right-click the desktop → Edit Widgets → Tallyho.")
                Text("Data comes from the Tallyho menu-bar app.").foregroundStyle(.secondary)
            }
            .padding(24)
        }
    }
}
