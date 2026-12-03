import SwiftUI

struct RootView: View {
    @Environment(AppState.self) private var appState

    var body: some View {
        @Bindable var appState = appState
        TabView(selection: $appState.selectedTab) {
            Tab("Menu", systemImage: "menucard", value: AppState.Tab.menu) {
                MenuView()
            }
            Tab("Orders", systemImage: "list.bullet.rectangle", value: AppState.Tab.orders) {
                OrdersView()
            }
            Tab("Status", systemImage: "scooter", value: AppState.Tab.status) {
                OrderStatusView()
            }
        }
    }
}
