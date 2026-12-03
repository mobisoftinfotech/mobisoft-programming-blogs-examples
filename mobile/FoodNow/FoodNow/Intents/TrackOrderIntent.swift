import AppIntents
import SwiftUI

/// "Where's my FoodNow order?"
struct TrackOrderIntent: AppIntent {
    static let title: LocalizedStringResource = "Track Order"
    static let description = IntentDescription(
        "Tells you the status and estimated arrival time of your current FoodNow food delivery.",
        categoryName: "Ordering",
        searchKeywords: ["track", "where is my order", "status", "ETA", "on the way", "delivery"]
    )
    static let supportedModes: IntentModes = .background

    static var parameterSummary: some ParameterSummary {
        Summary("Track my current order")
    }

    @MainActor
    func perform() async throws -> some IntentResult & ReturnsValue<OrderEntity?> & ProvidesDialog & ShowsSnippetView {
        IntentLog.record("Track Order", OrderService.shared.activeOrder().map { "active: \($0.summary)" } ?? "no active order")
        guard let active = OrderService.shared.activeOrder() else {
            return .result(
                value: nil,
                dialog: "You don't have an active FoodNow order right now.",
                view: AnyView(NoActiveOrderSnippetView())
            )
        }
        let order = OrderEntity(active)
        let dialog: IntentDialog = switch order.status {
        case .placed: "Your \(order.summary) order has been placed and should arrive in \(order.etaMinutes) minutes."
        case .preparing: "Preparing, arriving in \(order.etaMinutes) minutes."
        case .outForDelivery: "Your order is out for delivery and should arrive in \(order.etaMinutes) minutes."
        case .delivered: "Your order has been delivered."
        }
        return .result(value: order, dialog: dialog, view: AnyView(order.snippet(.tracking)))
    }
}
