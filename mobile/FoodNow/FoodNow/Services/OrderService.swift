import Foundation
import SwiftData

enum OrderServiceError: Error, Equatable, LocalizedError, CustomLocalizedStringResourceConvertible {
    case noOrders
    case noMatchingOrder(dishName: String)
    case dishNotFound

    var localizedStringResource: LocalizedStringResource {
        switch self {
        case .noOrders: "You haven't ordered anything from FoodNow yet."
        case .noMatchingOrder(let dishName): "I couldn't find a past FoodNow order with \(dishName)."
        case .dishNotFound: "That dish isn't on the FoodNow menu."
        }
    }

    var errorDescription: String? { String(localized: localizedStringResource) }
}

/// The one place that reads and changes orders. The SwiftUI screens and the App Intents both
/// call this, so an order placed by Siri is identical to one placed by tapping.
@MainActor
final class OrderService {
    static let shared: OrderService = {
        let service = OrderService()
        IntentLog.record("App process started", ProcessInfo.processInfo.arguments.dropFirst().joined(separator: " "))
        // Keep Spotlight / Siri's view of dishes and orders current after every change.
        service.onChange = { Task { await SiriIndex.refresh() } }
        return service
    }()

    let container: ModelContainer
    private let now: () -> Date
    /// Called after orders or dishes change.
    var onChange: () -> Void = {}

    var context: ModelContext { container.mainContext }

    /// - Parameters:
    ///   - inMemory: use a throwaway store (unit tests).
    ///   - now: clock, injectable for tests.
    init(inMemory: Bool = false, now: @escaping () -> Date = { .now }) {
        let configuration = ModelConfiguration("FoodNow", isStoredInMemoryOnly: inMemory)
        do {
            container = try ModelContainer(for: Dish.self, Order.self, configurations: configuration)
        } catch {
            fatalError("Could not create the FoodNow store: \(error)")
        }
        self.now = now
        // Seed here rather than in the App so the data also exists when Siri launches
        // the app in the background just to run an intent.
        if ProcessInfo.processInfo.arguments.contains("-resetDemoData") && !inMemory {
            resetDemoData()
        } else {
            seedIfNeeded()
        }
    }

    // MARK: - Seeding

    func seedIfNeeded() {
        let count = (try? context.fetchCount(FetchDescriptor<Dish>())) ?? 0
        guard count == 0 else { return }
        insertSeedData()
    }

    /// Deletes everything and reloads the mock menu and order history. Used by the debug menu,
    /// the hidden reset intent and tests.
    func resetDemoData() {
        try? context.delete(model: Order.self)
        try? context.delete(model: Dish.self)
        insertSeedData()
    }

    private func insertSeedData() {
        for (index, seed) in SeedData.dishes.enumerated() {
            context.insert(Dish(id: seed.id, name: seed.name, price: seed.price, category: seed.category,
                                symbol: seed.symbol, keywords: seed.keywords, sortIndex: index))
        }
        let prices = Dictionary(uniqueKeysWithValues: SeedData.dishes.map { ($0.id, $0) })
        for seed in SeedData.pastOrders {
            let lines = seed.items.compactMap { item -> OrderLine? in
                guard let dish = prices[item.dishID] else { return nil }
                return OrderLine(dishID: dish.id, name: dish.name, price: dish.price, quantity: item.quantity)
            }
            let placedAt = now().addingTimeInterval(-seed.daysAgo * 86_400)
            context.insert(Order(lines: lines, placedAt: placedAt, etaMinutes: seed.etaMinutes))
        }
        save()
    }

    // MARK: - Dishes

    func allDishes() -> [Dish] {
        let descriptor = FetchDescriptor<Dish>(sortBy: [SortDescriptor(\.sortIndex)])
        return (try? context.fetch(descriptor)) ?? []
    }

    func dish(id: String) -> Dish? {
        var descriptor = FetchDescriptor<Dish>(predicate: #Predicate { $0.id == id })
        descriptor.fetchLimit = 1
        return try? context.fetch(descriptor).first
    }

    func dishes(ids: [String]) -> [Dish] {
        allDishes().filter { ids.contains($0.id) }
    }

    /// Free-text search over name, category and keywords. Every meaningful word in the query
    /// must match ("paneer dishes" → all paneer dishes). Results that were ordered most recently
    /// come first, so "biryani" resolves to the biryani you actually order.
    func searchDishes(_ query: String) -> [Dish] {
        let terms = Self.searchTerms(in: query)
        let dishes = allDishes()
        guard !terms.isEmpty else { return dishes }
        let matches = dishes.filter { dish in
            terms.allSatisfy { term in dish.searchableText.contains { $0.localizedStandardContains(term) } }
        }
        let recency = lastOrderedDates()
        return matches.sorted { a, b in
            switch (recency[a.id], recency[b.id]) {
            case let (x?, y?): x > y
            case (_?, nil): true
            case (nil, _?): false
            case (nil, nil): a.sortIndex < b.sortIndex
            }
        }
    }

    private static let stopWords: Set<String> = ["dish", "dishes", "food", "foods", "show", "me", "find", "some", "the", "a", "an", "in", "on", "from", "foodnow", "my", "with", "any", "all"]

    static func searchTerms(in query: String) -> [String] {
        query.lowercased()
            .split(whereSeparator: { !$0.isLetter && !$0.isNumber })
            .map(String.init)
            .filter { !stopWords.contains($0) }
    }

    /// Generic words people say for a dish ("biryani", "paneer"), each given to exactly one dish:
    /// the one ordered most recently, or the first on the menu if none was ordered. Lets Siri turn
    /// "my last biryani" into Chicken Biryani without asking which biryani.
    func spokenAliases() -> [String: [String]] {
        var owner: [String: String] = [:] // keyword → dishID
        // searchDishes ranks recently ordered dishes first, so the first match owns the word.
        let keywords = Set(allDishes().flatMap(\.keywords))
        for keyword in keywords {
            if let dish = searchDishes(keyword).first { owner[keyword] = dish.id }
        }
        return Dictionary(grouping: owner.keys.sorted(), by: { owner[$0]! })
    }

    private func lastOrderedDates() -> [String: Date] {
        var result: [String: Date] = [:]
        for order in orders() {
            for id in order.dishIDs where result[id] == nil { result[id] = order.placedAt }
        }
        return result
    }

    // MARK: - Orders

    /// All orders, newest first.
    func orders() -> [Order] {
        let descriptor = FetchDescriptor<Order>(sortBy: [SortDescriptor(\.placedAt, order: .reverse)])
        return (try? context.fetch(descriptor)) ?? []
    }

    func order(id: UUID) -> Order? {
        var descriptor = FetchDescriptor<Order>(predicate: #Predicate { $0.id == id })
        descriptor.fetchLimit = 1
        return try? context.fetch(descriptor).first
    }

    /// Most recent order, or the most recent one containing `dishID`.
    func lastOrder(containing dishID: String? = nil) -> Order? {
        orders().first { order in dishID.map { order.dishIDs.contains($0) } ?? true }
    }

    /// Past orders containing any dish that matches the search, newest first.
    func searchOrders(_ query: String) -> [Order] {
        guard !Self.searchTerms(in: query).isEmpty else { return [] }
        let dishIDs = Set(searchDishes(query).map(\.id))
        return orders(containingAnyOf: dishIDs)
    }

    /// Orders containing any of the dishes, newest first. Empty set → all orders.
    func orders(containingAnyOf dishIDs: Set<String>) -> [Order] {
        let all = orders()
        guard !dishIDs.isEmpty else { return all }
        return all.filter { !dishIDs.isDisjoint(with: $0.dishIDs) }
    }

    /// The newest order that hasn't been delivered yet.
    func activeOrder() -> Order? {
        let now = now()
        return orders().first { $0.status(at: now) != .delivered }
    }

    /// Finds the last order (optionally containing a dish) and places it again.
    @discardableResult
    func reorderLast(matching dishID: String? = nil) throws -> Order {
        guard let previous = lastOrder(containing: dishID) else {
            if let dishID {
                throw OrderServiceError.noMatchingOrder(dishName: dish(id: dishID)?.name ?? dishID)
            }
            throw OrderServiceError.noOrders
        }
        return reorder(previous)
    }

    /// Places a copy of an existing order.
    @discardableResult
    func reorder(_ previous: Order) -> Order {
        insertOrder(lines: previous.lines, etaMinutes: previous.etaMinutes)
    }

    /// Places a new order for a single dish from the menu.
    @discardableResult
    func placeOrder(dishID: String, quantity: Int = 1) throws -> Order {
        guard let dish = dish(id: dishID) else { throw OrderServiceError.dishNotFound }
        let line = OrderLine(dishID: dish.id, name: dish.name, price: dish.price, quantity: quantity)
        return insertOrder(lines: [line], etaMinutes: 30)
    }

    private func insertOrder(lines: [OrderLine], etaMinutes: Int) -> Order {
        let order = Order(lines: lines, placedAt: now(), etaMinutes: etaMinutes)
        context.insert(order)
        save()
        return order
    }

    /// Debug helper: pushes the active order one stage forward so you don't have to wait.
    func advanceActiveOrder() {
        guard let order = activeOrder() else { return }
        order.placedAt = order.placedAt.addingTimeInterval(-DeliveryClock.realDuration(etaMinutes: order.etaMinutes) * 0.35)
        save()
    }

    private func save() {
        do { try context.save() } catch { assertionFailure("Save failed: \(error)") }
        onChange()
    }
}
