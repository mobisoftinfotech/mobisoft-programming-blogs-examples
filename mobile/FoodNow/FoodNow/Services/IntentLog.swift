import Foundation
import os

/// Records every App Intent run (which intent, with what values, and the outcome) so you can
/// see what Siri actually did. Shown under Status → Demo → Siri log. Debugging aid only.
@MainActor
enum IntentLog {
    struct Entry: Codable, Identifiable, Hashable {
        var id = UUID()
        var date: Date
        var intent: String
        var details: String
    }

    private static let key = "intentLog"
    private static let logger = Logger(subsystem: "com.mobisoft.foodnow", category: "intents")

    static func record(_ intent: String, _ details: String) {
        logger.notice("\(intent, privacy: .public): \(details, privacy: .public)")
        var all = entries()
        all.insert(Entry(date: .now, intent: intent, details: details), at: 0)
        if let data = try? JSONEncoder().encode(Array(all.prefix(50))) {
            UserDefaults.standard.set(data, forKey: key)
        }
    }

    static func entries() -> [Entry] {
        guard let data = UserDefaults.standard.data(forKey: key) else { return [] }
        return (try? JSONDecoder().decode([Entry].self, from: data)) ?? []
    }

    static func clear() {
        UserDefaults.standard.removeObject(forKey: key)
    }
}
