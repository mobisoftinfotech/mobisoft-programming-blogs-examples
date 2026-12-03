import AppIntents
import SwiftUI
import CoreSpotlight
import CoreTransferable
import Foundation

extension OrderStatus: AppEnum {
    static let typeDisplayRepresentation: TypeDisplayRepresentation = "Order Status"
    static let caseDisplayRepresentations: [OrderStatus: DisplayRepresentation] = [
        .placed: DisplayRepresentation(title: "Placed", image: .init(systemName: "checkmark.circle")),
        .preparing: DisplayRepresentation(title: "Preparing", image: .init(systemName: "frying.pan")),
        .outForDelivery: DisplayRepresentation(title: "Out for delivery", image: .init(systemName: "scooter")),
        .delivered: DisplayRepresentation(title: "Delivered", image: .init(systemName: "house.fill")),
    ]
}

/// A FoodNow order. A snapshot: status and ETA are computed when the entity is created.
struct OrderEntity: AppEntity, IndexedEntity, Transferable {
    static let typeDisplayRepresentation = TypeDisplayRepresentation(
        name: "Order",
        numericFormat: "\(placeholder: .int) orders",
        synonyms: ["Past Order", "Food Order", "Order History", "Delivery"]
    )
    static let defaultQuery = OrderQuery()

    let id: UUID

    @Property(title: "Dishes")
    var dishNames: [String]

    @Property(title: "Summary")
    var summary: String

    @Property(title: "Total (₹)")
    var total: Int

    @Property(title: "Status")
    var status: OrderStatus

    @Property(title: "Minutes Remaining")
    var etaMinutes: Int

    @Property(title: "Placed At")
    var placedAt: Date

    @MainActor
    init(_ order: Order, now: Date = .now) {
        id = order.id
        keywords = Array(Set(OrderService.shared.dishes(ids: order.dishIDs).flatMap(\.keywords))).sorted()
        dishNames = order.dishNames
        summary = order.summary
        total = order.total
        status = order.status(at: now)
        etaMinutes = order.minutesRemaining(at: now)
        placedAt = order.placedAt
    }

    /// Dish keywords ("biryani", "paneer") so a search for the generic word finds the order.
    let keywords: [String]

    var displayRepresentation: DisplayRepresentation {
        DisplayRepresentation(
            title: "\(summary)",
            subtitle: "₹\(total) · \(status.title) · \(placedAt.formatted(date: .abbreviated, time: .omitted))",
            image: .init(systemName: status.symbol)
        )
    }

    var attributeSet: CSSearchableItemAttributeSet {
        let attributes = defaultAttributeSet
        attributes.contentDescription = "Past FoodNow food order placed \(placedAt.formatted(date: .long, time: .shortened)): \(summary), ₹\(total)."
        attributes.keywords = dishNames + keywords + ["FoodNow", "order", "past order", "order history", "food delivery"]
        attributes.contentCreationDate = placedAt
        return attributes
    }

    static var transferRepresentation: some TransferRepresentation {
        ProxyRepresentation(exporting: \.plainText)
    }

    var plainText: String {
        let eta = status == .delivered ? "delivered" : "\(status.title.lowercased()), arriving in \(etaMinutes) min"
        return "FoodNow order: \(summary) – ₹\(total), \(eta)"
    }

    /// Values for OrderSnippetView.
    func snippet(_ kind: OrderSnippetView.Kind) -> OrderSnippetView {
        OrderSnippetView(kind: kind, dishNames: dishNames, total: total,
                         status: kind == .confirm ? nil : status,
                         minutesRemaining: kind == .confirm ? nil : etaMinutes)
    }
}

struct OrderQuery: EntityStringQuery {
    @MainActor
    func entities(for identifiers: [OrderEntity.ID]) async throws -> [OrderEntity] {
        identifiers.compactMap { OrderService.shared.order(id: $0) }.map { OrderEntity($0) }
    }

    /// "the biryani order" → most recent orders containing a matching dish.
    @MainActor
    func entities(matching string: String) async throws -> [OrderEntity] {
        OrderService.shared.searchOrders(string).map { OrderEntity($0) }
    }

    /// Most recent orders first.
    @MainActor
    func suggestedEntities() async throws -> [OrderEntity] {
        OrderService.shared.orders().prefix(5).map { OrderEntity($0) }
    }
}
