import AppIntents
import SwiftUI

/// "Reorder my last paneer from FoodNow." Reorders the newest past order that included the food
/// or dish the user named, or a specific past order (for example one returned by FindOrdersIntent).
///
/// It never guesses: if Siri reaches it without a food, dish or order, it asks which dish instead
/// of falling back to the most recent order. That fallback is what turned "Reorder my last paneer"
/// into Chicken Biryani when Siri dropped the word "paneer". "Same as last time" is
/// RepeatLastOrderIntent, a separate action with its own phrases.
struct ReorderLastOrderIntent: AppIntent {
    static let title: LocalizedStringResource = "Reorder Food"
    static let description = IntentDescription(
        "Places a real FoodNow order. Use for \"order paneer again\" or \"reorder my last biryani\": orders again the most recent past order that included the food or dish the user named. Always pass the food or dish the user said. Asks for confirmation, then tells you the total and delivery time.",
        categoryName: "Ordering",
        searchKeywords: ["reorder", "order again", "repeat order", "food", "delivery"]
    )
    static let supportedModes: IntentModes = .background

    @Parameter(
        title: "Dish",
        description: "Reorder the most recent order that included this dish.",
        requestValueDialog: "Which dish would you like to reorder?"
    )
    var dish: DishEntity?

    @Parameter(
        title: "Food",
        description: "A kind of food, such as paneer or biryani. Reorders the most recent order that included any dish of that kind."
    )
    var food: FoodKind?

    @Parameter(
        title: "Past Order",
        description: "A specific past order to place again. Takes priority over Dish and Food."
    )
    var order: OrderEntity?

    static var parameterSummary: some ParameterSummary {
        When(\.$order, .hasAnyValue) {
            Summary("Reorder \(\.$order)")
        } otherwise: {
            Summary("Reorder last order with \(\.$dish)") {
                \.$food
                \.$order
            }
        }
    }

    init() {}

    init(dish: DishEntity? = nil, food: FoodKind? = nil, order: OrderEntity? = nil) {
        self.dish = dish
        self.food = food
        self.order = order
    }

    @MainActor
    func perform() async throws -> some IntentResult & ReturnsValue<OrderEntity> & ProvidesDialog & ShowsSnippetView {
        let service = OrderService.shared
        IntentLog.record("Reorder", "dish: \(dish?.name ?? "none"), food: \(food?.rawValue ?? "none"), order: \(order?.summary ?? "none")")

        let chosen: Order?
        let missing: OrderServiceError
        if let order {
            chosen = service.order(id: order.id)
            missing = .noOrders
        } else if let dish {
            chosen = service.lastOrder(containing: dish.id)
            missing = .noMatchingOrder(dishName: dish.name)
        } else if let food {
            chosen = service.searchOrders(food.rawValue).first
            missing = .noMatchingOrder(dishName: food.rawValue)
        } else {
            // Siri didn't pass what the user asked for. Ask, rather than order something else.
            IntentLog.record("Reorder", "no dish given, asking which dish")
            throw $dish.needsValueError("Which dish would you like to reorder?")
        }
        guard let previous = chosen else {
            IntentLog.record("Reorder", "failed: \(missing.errorDescription ?? "")")
            throw missing
        }
        let placed = try await confirmAndReorder(previous)
        return .result(value: placed, dialog: placed.placedDialog, view: placed.snippet(.placed))
    }
}

/// "Get me the same thing as last time from FoodNow." Places the most recent order again.
/// Kept apart from ReorderLastOrderIntent, and its phrases worded differently from
/// "Reorder my last <food>", so a food request can never land here.
struct RepeatLastOrderIntent: AppIntent {
    static let title: LocalizedStringResource = "Repeat Last Order"
    static let description = IntentDescription(
        "Places a real FoodNow order that repeats the user's most recent order exactly. Use only for \"the same as last time\" or \"repeat my last order\" when the user names no food or dish; if they name one, use Reorder Food instead. Asks for confirmation first.",
        categoryName: "Ordering",
        searchKeywords: ["same as last time", "repeat last order", "usual"]
    )
    static let supportedModes: IntentModes = .background

    init() {}

    @MainActor
    func perform() async throws -> some IntentResult & ReturnsValue<OrderEntity> & ProvidesDialog & ShowsSnippetView {
        IntentLog.record("Repeat Last Order", "")
        guard let previous = OrderService.shared.lastOrder() else {
            IntentLog.record("Repeat Last Order", "failed: no orders")
            throw OrderServiceError.noOrders
        }
        let placed = try await confirmAndReorder(previous)
        return .result(value: placed, dialog: placed.placedDialog, view: placed.snippet(.placed))
    }
}

extension AppIntent {
    /// Shows what will be ordered and the total, waits for the user to confirm, then places it.
    @MainActor
    func confirmAndReorder(_ previous: Order) async throws -> OrderEntity {
        let dishNames = previous.dishNames
        let total = previous.total
        try await requestConfirmation(
            actionName: .order,
            dialog: "Order \(previous.summary) again for ₹\(total)?"
        ) { @Sendable in
            OrderSnippetView(kind: .confirm, dishNames: dishNames, total: total)
        }
        let placed = OrderEntity(OrderService.shared.reorder(previous))
        IntentLog.record("Reorder", "placed \(placed.summary), ₹\(placed.total)")
        return placed
    }
}

private extension OrderEntity {
    var placedDialog: IntentDialog {
        "Ordered \(summary), ₹\(total), arriving in \(etaMinutes) min."
    }
}
