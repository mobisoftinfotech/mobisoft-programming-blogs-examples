import AppIntents
import SwiftUI

/// "What did I order last from FoodNow?" / "Find my biryani orders on FoodNow."
/// Lets Siri look up order history directly; the returned orders can be passed to
/// ReorderLastOrderIntent's `order` parameter.
struct FindOrdersIntent: AppIntent {
    static let title: LocalizedStringResource = "Find Past Orders"
    static let description = IntentDescription(
        "Looks up your FoodNow order history, newest first, optionally only orders that included a specific dish such as biryani. Use this to find a previous order before reordering it.",
        categoryName: "Ordering",
        searchKeywords: ["order history", "past orders", "previous order", "last order", "what did I order", "find order"]
    )
    static let supportedModes: IntentModes = .background

    @Parameter(title: "Dish", description: "Only orders that included this dish.")
    var dish: DishEntity?

    static var parameterSummary: some ParameterSummary {
        Summary("Find past orders with \(\.$dish)")
    }

    init() {}

    init(dish: DishEntity?) {
        self.dish = dish
    }

    @MainActor
    func perform() async throws -> some IntentResult & ReturnsValue<[OrderEntity]> & ProvidesDialog {
        IntentLog.record("Find Past Orders", "dish: \(dish?.name ?? "none")")
        let ids: Set<String> = dish.map { [$0.id] } ?? []
        let orders = OrderService.shared.orders(containingAnyOf: ids).prefix(10).map { OrderEntity($0) }

        guard let latest = orders.first else {
            let dialog: IntentDialog = dish.map { "You haven't ordered \($0.name) from FoodNow yet." }
                ?? "You haven't ordered anything from FoodNow yet."
            return .result(value: [], dialog: dialog)
        }
        let when = latest.placedAt.formatted(.relative(presentation: .named))
        return .result(
            value: Array(orders),
            dialog: "Your last \(dish?.name ?? "FoodNow") order was \(latest.summary), ₹\(latest.total), \(when)."
        )
    }
}
