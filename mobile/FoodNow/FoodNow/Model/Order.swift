import Foundation
import SwiftData

/// One line of an order. Name and price are copied in so old orders stay correct if the menu changes.
nonisolated struct OrderLine: Codable, Hashable, Sendable {
    var dishID: String
    var name: String
    var price: Int
    var quantity: Int

    var subtotal: Int { price * quantity }
}

nonisolated enum OrderStatus: String, Codable, CaseIterable, Sendable {
    case placed
    case preparing
    case outForDelivery
    case delivered

    var title: String {
        switch self {
        case .placed: "Placed"
        case .preparing: "Preparing"
        case .outForDelivery: "Out for delivery"
        case .delivered: "Delivered"
        }
    }

    /// Fits under a step icon, including in Siri's card, which uses larger text than the app.
    var shortTitle: String {
        switch self {
        case .placed: "Placed"
        case .preparing: "Cooking"
        case .outForDelivery: "On the way"
        case .delivered: "Delivered"
        }
    }

    var symbol: String {
        switch self {
        case .placed: "checkmark.circle"
        case .preparing: "frying.pan"
        case .outForDelivery: "scooter"
        case .delivered: "house.fill"
        }
    }
}

@Model
final class Order {
    @Attribute(.unique) var id: UUID
    var lines: [OrderLine]
    var placedAt: Date
    /// Promised delivery time in (simulated) minutes.
    var etaMinutes: Int

    init(id: UUID = UUID(), lines: [OrderLine], placedAt: Date, etaMinutes: Int) {
        self.id = id
        self.lines = lines
        self.placedAt = placedAt
        self.etaMinutes = etaMinutes
    }

    var total: Int { lines.reduce(0) { $0 + $1.subtotal } }
    var dishIDs: [String] { lines.map(\.dishID) }
    var dishNames: [String] { lines.map(\.name) }

    /// "Chicken Biryani and Raita" style summary for dialogs.
    var summary: String {
        let names = lines.map { $0.quantity > 1 ? "\($0.quantity)× \($0.name)" : $0.name }
        return names.formatted(.list(type: .and))
    }

    func status(at now: Date = .now) -> OrderStatus { DeliveryClock.status(placedAt: placedAt, etaMinutes: etaMinutes, now: now) }
    func minutesRemaining(at now: Date = .now) -> Int { DeliveryClock.minutesRemaining(placedAt: placedAt, etaMinutes: etaMinutes, now: now) }
}

/// Status is derived from elapsed time rather than stored, so it is correct even when Siri
/// reads it with the app closed. The clock runs faster than real time so a demo order
/// reaches "Delivered" in a few minutes instead of half an hour.
nonisolated enum DeliveryClock {
    /// Simulated minutes that pass per real minute.
    static let speed: Double = 6

    static func simulatedMinutesElapsed(since placedAt: Date, now: Date) -> Double {
        max(0, now.timeIntervalSince(placedAt)) / 60 * speed
    }

    static func status(placedAt: Date, etaMinutes: Int, now: Date) -> OrderStatus {
        let progress = simulatedMinutesElapsed(since: placedAt, now: now) / Double(max(etaMinutes, 1))
        switch progress {
        case ..<0.08: return .placed
        case ..<0.55: return .preparing
        case ..<1.0: return .outForDelivery
        default: return .delivered
        }
    }

    static func minutesRemaining(placedAt: Date, etaMinutes: Int, now: Date) -> Int {
        let remaining = Double(etaMinutes) - simulatedMinutesElapsed(since: placedAt, now: now)
        return max(0, Int(remaining.rounded(.up)))
    }

    /// Real time it takes for an order to be delivered.
    static func realDuration(etaMinutes: Int) -> TimeInterval {
        Double(etaMinutes) * 60 / speed
    }
}
