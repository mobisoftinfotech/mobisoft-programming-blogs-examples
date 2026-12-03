import SwiftUI
import SwiftData

struct MenuView: View {
    @Environment(AppState.self) private var appState
    // Observing the store keeps the list fresh after a reset.
    @Query private var allDishes: [Dish]
    @Query private var allOrders: [Order]
    @State private var errorMessage: String?

    private var pastOrders: [Order] {
        _ = allOrders.count
        return Array(OrderService.shared.searchOrders(appState.menuSearch).prefix(3))
    }

    private var dishes: [Dish] {
        _ = allDishes.count
        return OrderService.shared.searchDishes(appState.menuSearch)
    }

    var body: some View {
        @Bindable var appState = appState
        NavigationStack {
            List {
                Section {
                    ForEach(dishes) { dish in
                        DishRow(dish: dish) { order(dish) }
                    }
                }
                if !pastOrders.isEmpty {
                    Section("Your past orders") {
                        ForEach(pastOrders) { past in
                            HStack {
                                VStack(alignment: .leading, spacing: 2) {
                                    Text(past.summary).font(.subheadline.weight(.semibold))
                                    Text("\(past.total.rupees) · \(past.placedAt.formatted(.relative(presentation: .named)))")
                                        .font(.caption)
                                        .foregroundStyle(.secondary)
                                }
                                Spacer()
                                Button("Reorder") {
                                    OrderService.shared.reorder(past)
                                    appState.selectedTab = .status
                                }
                                .buttonStyle(.bordered)
                            }
                        }
                    }
                }
            }
            .overlay {
                if dishes.isEmpty && pastOrders.isEmpty {
                    ContentUnavailableView.search(text: appState.menuSearch)
                }
            }
            .navigationTitle("FoodNow")
            .searchable(text: $appState.menuSearch, prompt: "Biryani, paneer, dosa…")
            .alert("Couldn't place order", isPresented: .constant(errorMessage != nil)) {
                Button("OK") { errorMessage = nil }
            } message: {
                Text(errorMessage ?? "")
            }
        }
    }

    private func order(_ dish: Dish) {
        do {
            try OrderService.shared.placeOrder(dishID: dish.id)
            appState.selectedTab = .status
        } catch {
            errorMessage = error.localizedDescription
        }
    }
}

private struct DishRow: View {
    let dish: Dish
    let onOrder: () -> Void

    var body: some View {
        HStack(spacing: 12) {
            Image(systemName: dish.symbol)
                .font(.title3)
                .foregroundStyle(.tint)
                .frame(width: 40, height: 40)
                .background(.tint.opacity(0.12), in: .rect(cornerRadius: 10))
            VStack(alignment: .leading, spacing: 2) {
                Text(dish.name).font(.headline)
                Text("\(dish.category) · \(dish.price.rupees)")
                    .font(.subheadline)
                    .foregroundStyle(.secondary)
            }
            Spacer()
            Button("Order", action: onOrder)
                .buttonStyle(.borderedProminent)
                .accessibilityIdentifier("order-\(dish.id)")
        }
        .padding(.vertical, 4)
    }
}

#Preview {
    MenuView()
        .environment(AppState.shared)
        .modelContainer(OrderService.shared.container)
}
