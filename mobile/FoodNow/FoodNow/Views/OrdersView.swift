import SwiftUI
import SwiftData

struct OrdersView: View {
    @Environment(AppState.self) private var appState
    @Query(sort: \Order.placedAt, order: .reverse) private var orders: [Order]

    var body: some View {
        NavigationStack {
            TimelineView(.periodic(from: .now, by: 5)) { context in
                List(orders) { order in
                    OrderRow(order: order, now: context.date) {
                        OrderService.shared.reorder(order)
                        appState.selectedTab = .status
                    }
                }
                .overlay {
                    if orders.isEmpty {
                        ContentUnavailableView("No orders yet", systemImage: "takeoutbag.and.cup.and.straw",
                                               description: Text("Order something from the menu."))
                    }
                }
            }
            .navigationTitle("Orders")
        }
    }
}

private struct OrderRow: View {
    let order: Order
    let now: Date
    let onReorder: () -> Void

    var body: some View {
        let status = order.status(at: now)
        HStack(alignment: .top, spacing: 12) {
            VStack(alignment: .leading, spacing: 4) {
                Text(order.summary).font(.headline)
                Text("\(order.total.rupees) · \(order.placedAt.formatted(.relative(presentation: .named)))")
                    .font(.subheadline)
                    .foregroundStyle(.secondary)
                Label(status.title, systemImage: status.symbol)
                    .font(.caption.weight(.medium))
                    .foregroundStyle(status == .delivered ? Color.secondary : Color.accentColor)
            }
            Spacer()
            Button("Reorder", action: onReorder)
                .buttonStyle(.bordered)
        }
        .padding(.vertical, 4)
    }
}
