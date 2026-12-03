import SwiftUI

/// Compact card Siri shows for confirmation and results. Takes plain values (not SwiftData
/// models) so it renders the same whether it comes from the app or from an intent.
struct OrderSnippetView: View {
    nonisolated enum Kind: Sendable { case confirm, placed, tracking }

    let kind: Kind
    let dishNames: [String]
    let total: Int
    var status: OrderStatus?
    var minutesRemaining: Int?

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            HStack {
                Label(header, systemImage: "takeoutbag.and.cup.and.straw.fill")
                    .font(.headline)
                    .foregroundStyle(.tint)
                Spacer()
                Text(total.rupees).font(.headline)
            }
            ForEach(dishNames, id: \.self) { name in
                Text(name).font(.subheadline)
            }
            if let status {
                StatusProgressView(status: status)
            }
            if let minutesRemaining, status != .delivered {
                Text("Arriving in \(minutesRemaining) min")
                    .font(.subheadline.weight(.medium))
                    .foregroundStyle(.secondary)
            }
        }
        .padding()
        // Siri doesn't apply the app's AccentColor to snippets, so set the brand orange here.
        .tint(.orange)
    }

    private var header: String {
        switch kind {
        // Shared by Order Food and the reorder actions, so it doesn't say "Reorder".
        case .confirm: "Order from FoodNow"
        case .placed: "Order placed"
        case .tracking: "Your FoodNow order"
        }
    }
}

/// Shown by TrackOrderIntent when nothing is on the way.
struct NoActiveOrderSnippetView: View {
    var body: some View {
        Label("No active FoodNow order", systemImage: "takeoutbag.and.cup.and.straw")
            .font(.headline)
            .padding()
    }
}

#Preview {
    OrderSnippetView(kind: .tracking, dishNames: ["Chicken Biryani", "Raita"], total: 420, status: .preparing, minutesRemaining: 30)
}
