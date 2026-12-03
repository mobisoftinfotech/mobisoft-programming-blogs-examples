import SwiftUI
import SwiftData

struct OrderStatusView: View {
    @Query(sort: \Order.placedAt, order: .reverse) private var orders: [Order]
    @State private var confirmReset = false
    @State private var showLog = false

    var body: some View {
        NavigationStack {
            // Status is derived from time, so re-render every second to animate progress.
            TimelineView(.periodic(from: .now, by: 1)) { context in
                let active = orders.first { $0.status(at: context.date) != .delivered }
                Group {
                    if let order = active {
                        ActiveOrderCard(order: order, now: context.date)
                    } else {
                        ContentUnavailableView {
                            Label("No active order", systemImage: "takeoutbag.and.cup.and.straw")
                        } description: {
                            if let last = orders.first {
                                Text("Your last order, \(last.summary), was delivered.")
                            } else {
                                Text("Order something from the menu.")
                            }
                        }
                    }
                }
            }
            .navigationTitle("Order Status")
            .toolbar {
                Menu {
                    Button("Siri log", systemImage: "list.bullet.clipboard") {
                        showLog = true
                    }
                    Button("Advance status", systemImage: "forward.fill") {
                        OrderService.shared.advanceActiveOrder()
                    }
                    Button("Reset demo data", systemImage: "arrow.counterclockwise", role: .destructive) {
                        confirmReset = true
                    }
                } label: {
                    Label("Demo", systemImage: "ladybug")
                }
            }
            .sheet(isPresented: $showLog) { IntentLogView() }
            .confirmationDialog("Reset all orders to the demo starting point?", isPresented: $confirmReset, titleVisibility: .visible) {
                Button("Reset demo data", role: .destructive) { OrderService.shared.resetDemoData() }
            }
        }
    }
}

private struct ActiveOrderCard: View {
    let order: Order
    let now: Date

    var body: some View {
        let status = order.status(at: now)
        ScrollView {
            VStack(alignment: .leading, spacing: 20) {
                VStack(alignment: .leading, spacing: 4) {
                    Text(status.title)
                        .font(.largeTitle.bold())
                        .contentTransition(.numericText())
                    Text("Arriving in \(order.minutesRemaining(at: now)) min")
                        .font(.title3)
                        .foregroundStyle(.secondary)
                }
                StatusProgressView(status: status)
                Divider()
                ForEach(order.lines, id: \.self) { line in
                    HStack {
                        Text(line.quantity > 1 ? "\(line.quantity)× \(line.name)" : line.name)
                        Spacer()
                        Text(line.subtotal.rupees).foregroundStyle(.secondary)
                    }
                }
                HStack {
                    Text("Total").bold()
                    Spacer()
                    Text(order.total.rupees).bold()
                }
            }
            .padding()
            .animation(.default, value: status)
        }
    }
}

/// Four-step Placed → Preparing → Out for delivery → Delivered tracker. Shared with the Siri snippet.
struct StatusProgressView: View {
    let status: OrderStatus

    var body: some View {
        let current = OrderStatus.allCases.firstIndex(of: status) ?? 0
        HStack(spacing: 0) {
            ForEach(Array(OrderStatus.allCases.enumerated()), id: \.element) { index, step in
                VStack(spacing: 6) {
                    Image(systemName: step.symbol)
                        .font(.body)
                        .frame(width: 36, height: 36)
                        .foregroundStyle(index <= current ? Color.white : Color.secondary)
                        .background(index <= current ? AnyShapeStyle(.tint) : AnyShapeStyle(Color.secondary.opacity(0.15)), in: .circle)
                    Text(step.shortTitle)
                        .font(.caption2)
                        .multilineTextAlignment(.center)
                        .lineLimit(2)
                        .minimumScaleFactor(0.7)
                        .fixedSize(horizontal: false, vertical: true)
                        .foregroundStyle(index == current ? .primary : .secondary)
                }
                .frame(maxWidth: .infinity)
            }
        }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel("Status: \(status.title)")
    }
}

/// Every App Intent run, newest first: which action Siri picked and with what values.
struct IntentLogView: View {
    @Environment(\.dismiss) private var dismiss
    @State private var entries = IntentLog.entries()

    var body: some View {
        NavigationStack {
            List(entries) { entry in
                VStack(alignment: .leading, spacing: 2) {
                    HStack {
                        Text(entry.intent).font(.headline)
                        Spacer()
                        Text(entry.date.formatted(date: .omitted, time: .standard))
                            .font(.caption)
                            .foregroundStyle(.secondary)
                    }
                    if !entry.details.isEmpty {
                        Text(entry.details).font(.subheadline).foregroundStyle(.secondary)
                    }
                }
            }
            .overlay {
                if entries.isEmpty {
                    ContentUnavailableView("No Siri runs yet", systemImage: "waveform",
                                           description: Text("Ask Siri something about FoodNow, then come back."))
                }
            }
            .navigationTitle("Siri log")
            .navigationBarTitleDisplayMode(.inline)
            .refreshable { entries = IntentLog.entries() }
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Clear", role: .destructive) {
                        IntentLog.clear()
                        entries = []
                    }
                }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Done") { dismiss() }
                }
            }
        }
    }
}
