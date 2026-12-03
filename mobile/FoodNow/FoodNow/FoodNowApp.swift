import SwiftUI
import SwiftData
import AppIntents

@main
struct FoodNowApp: App {
    @State private var appState = AppState.shared
    private let service = OrderService.shared

    var body: some Scene {
        WindowGroup {
            RootView()
                .environment(appState)
                .task { await SiriIndex.refresh() }
        }
        .modelContainer(service.container)
    }
}

/// UI state that App Intents can drive (for example, SearchDishesIntent opening a filtered menu).
@Observable
final class AppState {
    static let shared = AppState()

    enum Tab: Hashable { case menu, orders, status }

    var selectedTab: Tab = .menu
    var menuSearch = ""

    func showMenu(searching query: String) {
        menuSearch = query
        selectedTab = .menu
    }

    /// Where Siri's in-app search lands. On device, Siri sends questions it can't match to an
    /// App Shortcut phrase here (e.g. "Where's my FoodNow order?" arrived as a search for "order"),
    /// so a term about orders opens Status or Orders instead of an empty menu search.
    func showSearchResults(for term: String, service: OrderService = .shared) {
        let words = Set(OrderService.searchTerms(in: term))
        // Reorder requests Siri didn't match to Reorder Food ("re-order last order", seen in the
        // Siri log). Search can't ask for confirmation, so it never orders by itself: it shows
        // the matching past orders (each with a Reorder button), or the order history.
        if !words.isDisjoint(with: Self.reorderWords) {
            let food = words.subtracting(Self.reorderWords).subtracting(Self.orderWords).subtracting(Self.historyWords)
            if food.isEmpty || service.searchDishes(food.sorted().joined(separator: " ")).isEmpty {
                menuSearch = ""
                selectedTab = .orders
            } else {
                showMenu(searching: OrderService.searchTerms(in: term).filter(food.contains).joined(separator: " "))
            }
            return
        }
        if service.searchDishes(term).isEmpty || words.isSubset(of: Self.orderWords.union(Self.historyWords)) {
            if !words.isDisjoint(with: Self.historyWords) {
                menuSearch = ""
                selectedTab = .orders
                return
            }
            if !words.isDisjoint(with: Self.orderWords) {
                menuSearch = ""
                selectedTab = .status
                return
            }
        }
        showMenu(searching: term)
    }

    private static let orderWords: Set<String> = ["order", "orders", "status", "track", "tracking", "delivery", "eta", "where", "arriving", "arrive", "way"]
    private static let historyWords: Set<String> = ["history", "past", "previous", "old"]
    /// "re-order" splits into "re" + "order".
    private static let reorderWords: Set<String> = ["reorder", "re", "again", "last", "same", "repeat"]
}

extension Int {
    /// Whole-rupee price, e.g. "₹420".
    var rupees: String { "₹\(formatted())" }
}
