import AppIntents
import SwiftUI

/// Phrases that work with no setup, and that put the actions in Spotlight and the Shortcuts app.
/// Every phrase must include the app name.
struct FoodNowShortcuts: AppShortcutsProvider {
    static var appShortcuts: [AppShortcut] {
        AppShortcut(
            intent: ReorderLastOrderIntent(),
            phrases: [
                // Generic food words ("biryani"): FoodKind is a fixed list, so these match reliably.
                "Order \(\.$food) again on \(.applicationName)",
                "Order \(\.$food) again from \(.applicationName)",
                "Reorder my last \(\.$food) from \(.applicationName)",
                "Reorder my \(\.$food) from \(.applicationName)",
                "Reorder \(\.$food) from \(.applicationName)",
                // Siri's speech recognition writes the word as "re-order" (seen in the Siri log,
                // build 9), and the "Reorder…" phrases above never matched by voice.
                "Re-order my last \(\.$food) from \(.applicationName)",
                "Re-order my \(\.$food) from \(.applicationName)",
                "Re-order \(\.$food) from \(.applicationName)",
                // Same shape as "Order <food> again on FoodNow", which does work by voice.
                "Order my last \(\.$food) again from \(.applicationName)",
                "Order my last \(\.$food) again on \(.applicationName)",
                // Full dish names ("Chicken Biryani").
                "Reorder my last \(\.$dish) from \(.applicationName)",
                "Order \(\.$dish) again on \(.applicationName)",
                // No "Reorder my last order" / "Reorder from FoodNow" here: Siri matched
                // "Reorder my last paneer from FoodNow" to them, dropped "paneer", and the
                // intent reordered the newest order (Chicken Biryani).
            ],
            shortTitle: "Reorder",
            systemImageName: "arrow.clockwise.circle"
        )
        AppShortcut(
            intent: OrderDishIntent(),
            phrases: [
                // Without these, "Order <something> from FoodNow" had no action to match and
                // Siri sent it to search (menu opened, filtered).
                "Order \(\.$dish) from \(.applicationName)",
                "Order \(\.$dish) on \(.applicationName)",
                "Get me \(\.$dish) from \(.applicationName)",
                "Order \(\.$food) from \(.applicationName)",
                "Order \(\.$food) on \(.applicationName)",
                "Get me \(\.$food) from \(.applicationName)",
                "Order some \(\.$food) from \(.applicationName)",
                "Order food from \(.applicationName)",
                "Order something from \(.applicationName)",
            ],
            shortTitle: "Order Food",
            systemImageName: "takeoutbag.and.cup.and.straw"
        )
        AppShortcut(
            intent: RepeatLastOrderIntent(),
            phrases: [
                // Worded unlike "Reorder my last <food>" so a food request can't fuzzy-match here.
                "Get me the same thing as last time from \(.applicationName)",
                "Same as last time on \(.applicationName)",
                "Repeat my previous \(.applicationName) order",
            ],
            shortTitle: "Same as Last Time",
            systemImageName: "arrow.clockwise.circle"
        )
        AppShortcut(
            intent: TrackOrderIntent(),
            phrases: [
                "Where's my \(.applicationName) order",
                "Where is my \(.applicationName) order",
                "Where is my order on \(.applicationName)",
                "Check my \(.applicationName) order",
                "\(.applicationName) order status",
                "Track my \(.applicationName) order",
                "Is my \(.applicationName) food on the way",
            ],
            shortTitle: "Track Order",
            systemImageName: "scooter"
        )
        AppShortcut(
            intent: FindOrdersIntent(),
            phrases: [
                "Show my past \(.applicationName) orders",
                "What did I order last on \(.applicationName)",
                "Find my \(\.$dish) orders on \(.applicationName)",
                "When did I last order \(\.$dish) from \(.applicationName)",
            ],
            shortTitle: "Past Orders",
            systemImageName: "clock.arrow.circlepath"
        )
        AppShortcut(
            intent: SearchDishesIntent(),
            phrases: [
                "Show the \(.applicationName) menu",
                "Browse the \(.applicationName) menu",
            ],
            shortTitle: "Search Menu",
            systemImageName: "magnifyingglass"
        )
    }

    static let shortcutTileColor: ShortcutTileColor = .orange
}

/// Hidden from Siri and Shortcuts. Used by the intent tests (and handy before a demo take)
/// to put the data back to the seeded starting point.
struct ResetDemoDataIntent: AppIntent {
    static let title: LocalizedStringResource = "Reset FoodNow Demo Data"
    static let isDiscoverable = false
    static let supportedModes: IntentModes = .background

    @MainActor
    func perform() async throws -> some IntentResult {
        IntentLog.record("Reset Demo Data", "")
        OrderService.shared.resetDemoData()
        return .result()
    }
}
