import AppIntents
import CoreSpotlight
import CoreTransferable

/// A dish Siri can refer to by name ("biryani", "paneer tikka").
struct DishEntity: AppEntity, IndexedEntity, Transferable {
    static let typeDisplayRepresentation = TypeDisplayRepresentation(
        name: "Dish",
        numericFormat: "\(placeholder: .int) dishes",
        synonyms: ["Food", "Menu Item", "Meal"]
    )
    static let defaultQuery = DishQuery()

    let id: String

    @Property(title: "Name")
    var name: String

    @Property(title: "Price (₹)")
    var price: Int

    @Property(title: "Category")
    var category: String

    let symbol: String
    let keywords: [String]
    /// Generic words this dish "owns" for Siri (see OrderService.spokenAliases).
    let aliases: [String]

    init(id: String, name: String, price: Int, category: String, symbol: String, keywords: [String] = [], aliases: [String] = []) {
        self.id = id
        self.symbol = symbol
        self.keywords = keywords
        self.aliases = aliases
        self.name = name
        self.price = price
        self.category = category
    }

    @MainActor
    init(_ dish: Dish, aliases: [String] = []) {
        self.init(id: dish.id, name: dish.name, price: dish.price, category: dish.category,
                  symbol: dish.symbol, keywords: dish.keywords, aliases: aliases)
    }

    /// Builds entities with their spoken aliases filled in.
    @MainActor
    static func make(_ dishes: [Dish]) -> [DishEntity] {
        let aliases = OrderService.shared.spokenAliases()
        return dishes.map { DishEntity($0, aliases: aliases[$0.id] ?? []) }
    }

    var displayRepresentation: DisplayRepresentation {
        DisplayRepresentation(
            title: "\(name)",
            subtitle: "\(category) · ₹\(price)",
            image: .init(systemName: symbol),
            synonyms: aliases.map { "\($0)" }
        )
    }

    var attributeSet: CSSearchableItemAttributeSet {
        let attributes = defaultAttributeSet
        attributes.contentDescription = "\(category) on the FoodNow menu, ₹\(price)"
        attributes.keywords = keywords + [category, "FoodNow", "food", "dish", "menu"]
        return attributes
    }

    /// Plain-text form used when Apple Intelligence or another app needs the dish as text.
    static var transferRepresentation: some TransferRepresentation {
        ProxyRepresentation(exporting: \.plainText)
    }

    var plainText: String { "\(name) (\(category)) – ₹\(price) on FoodNow" }
}

struct DishQuery: EntityStringQuery {
    @MainActor
    func entities(for identifiers: [DishEntity.ID]) async throws -> [DishEntity] {
        DishEntity.make(OrderService.shared.dishes(ids: identifiers))
    }

    /// Name search. Dishes you've ordered recently rank first, so "biryani" means the biryani you order.
    @MainActor
    func entities(matching string: String) async throws -> [DishEntity] {
        DishEntity.make(OrderService.shared.searchDishes(string))
    }

    @MainActor
    func suggestedEntities() async throws -> [DishEntity] {
        DishEntity.make(OrderService.shared.allDishes())
    }
}

/// Keeps the system's copy of FoodNow data current: Spotlight's semantic index (which Siri
/// reads for personal context like "my last biryani order") and the App Shortcut dish names.
enum SiriIndex {
    static func refresh() async {
        let service = OrderService.shared
        let index = CSSearchableIndex.default()
        let dishes = DishEntity.make(service.allDishes())
        let orders = service.orders().map { OrderEntity($0) }
        do {
            try await index.deleteAppEntities(ofType: OrderEntity.self)
            try await index.indexAppEntities(dishes)
            try await index.indexAppEntities(orders)
            IntentLog.record("Spotlight index", "indexed \(dishes.count) dishes, \(orders.count) orders")
        } catch {
            IntentLog.record("Spotlight index", "FAILED: \(error.localizedDescription)")
        }
        FoodNowShortcuts.updateAppShortcutParameters()
    }
}
