import AppIntents
import SwiftUI

/// "Order Paneer Tikka from FoodNow" / "Order paneer from FoodNow". Places a new order for one
/// dish from the menu. Before this existed, Siri had no ordering action to match, so every
/// "Order <something> from FoodNow" went to the search action and just opened the menu.
///
/// Never guesses: a generic food word that fits several dishes ("paneer") makes Siri ask which
/// one, no dish at all makes it ask what to order, and the dish and price are always confirmed.
struct OrderDishIntent: AppIntent {
    static let title: LocalizedStringResource = "Order Food"
    static let description = IntentDescription(
        "Places a real new FoodNow order for one dish from the menu, for example \"order Paneer Tikka from FoodNow\". Always pass the dish or food the user said. If a food word matches several dishes, asks which one. Asks for confirmation, then tells you the total and delivery time. For ordering a past order again, use Reorder Food.",
        categoryName: "Ordering",
        searchKeywords: ["order", "buy", "get", "food", "delivery", "menu"]
    )
    static let supportedModes: IntentModes = .background

    @Parameter(
        title: "Dish",
        description: "The menu dish to order.",
        requestValueDialog: "What would you like to order from FoodNow?"
    )
    var dish: DishEntity?

    @Parameter(
        title: "Food",
        description: "A kind of food, such as paneer or dosa. If several dishes match, asks which one."
    )
    var food: FoodKind?

    @Parameter(title: "Quantity", default: 1, inclusiveRange: (1, 10))
    var quantity: Int

    static var parameterSummary: some ParameterSummary {
        Summary("Order \(\.$quantity) \(\.$dish)") {
            \.$food
        }
    }

    init() {}

    init(dish: DishEntity? = nil, food: FoodKind? = nil, quantity: Int = 1) {
        self.dish = dish
        self.food = food
        self.quantity = quantity
    }

    @MainActor
    func perform() async throws -> some IntentResult & ReturnsValue<OrderEntity> & ProvidesDialog & ShowsSnippetView {
        let service = OrderService.shared
        IntentLog.record("Order", "dish: \(dish?.name ?? "none"), food: \(food?.rawValue ?? "none"), quantity: \(quantity)")

        let chosen: DishEntity
        if let dish {
            chosen = dish
        } else if let food {
            let matches = DishEntity.make(service.searchDishes(food.rawValue))
            switch matches.count {
            case 0:
                IntentLog.record("Order", "failed: no dish for \(food.rawValue)")
                throw OrderServiceError.dishNotFound
            case 1:
                chosen = matches[0]
            default:
                IntentLog.record("Order", "\(matches.count) dishes match \(food.rawValue), asking which")
                chosen = try await $dish.requestDisambiguation(
                    among: matches,
                    dialog: "Which \(food.rawValue) dish would you like?"
                )
            }
        } else {
            // Siri didn't pass a dish. Ask, rather than order something else.
            IntentLog.record("Order", "no dish given, asking which dish")
            throw $dish.needsValueError("What would you like to order from FoodNow?")
        }

        let quantity = quantity
        let names = [quantity > 1 ? "\(quantity) × \(chosen.name)" : chosen.name]
        let total = chosen.price * quantity
        try await requestConfirmation(
            actionName: .order,
            dialog: "Order \(names[0]) for ₹\(total)?"
        ) { @Sendable in
            OrderSnippetView(kind: .confirm, dishNames: names, total: total)
        }

        let placed = OrderEntity(try service.placeOrder(dishID: chosen.id, quantity: quantity))
        IntentLog.record("Order", "placed \(placed.summary), ₹\(placed.total)")
        return .result(
            value: placed,
            dialog: "Ordered \(placed.summary), ₹\(placed.total), arriving in \(placed.etaMinutes) min.",
            view: placed.snippet(.placed)
        )
    }
}
