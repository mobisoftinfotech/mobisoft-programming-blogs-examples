import Foundation
import Testing
@testable import FoodNow

/// Unit tests for the business logic shared by the screens and the App Intents.
@MainActor
struct OrderServiceTests {
    /// Settable clock so status tests don't have to wait.
    final class TestClock {
        var now = Date(timeIntervalSinceReferenceDate: 800_000_000)
    }

    let clock = TestClock()
    let service: OrderService

    init() {
        let clock = clock
        service = OrderService(inMemory: true, now: { clock.now })
    }

    /// Siri sent "Where's my FoodNow order?" to the search action as "order".
    @Test func siriSearchForOrderWordsOpensStatusOrHistory() {
        let state = AppState()
        state.showSearchResults(for: "order", service: service)
        #expect(state.selectedTab == .status)
        state.showSearchResults(for: "past orders", service: service)
        #expect(state.selectedTab == .orders)
        state.showSearchResults(for: "paneer", service: service)
        #expect(state.selectedTab == .menu)
        #expect(state.menuSearch == "paneer")
    }

    /// Siri sent "re-order last order" and "re-order my last paneer" to search (build 9).
    @Test func siriSearchForReorderShowsPastOrdersWithoutOrdering() {
        let state = AppState()
        state.showSearchResults(for: "re-order last order", service: service)
        #expect(state.selectedTab == .orders)
        state.showSearchResults(for: "re-order my last paneer", service: service)
        #expect(state.selectedTab == .menu)
        #expect(state.menuSearch == "paneer")
        #expect(service.activeOrder() == nil, "Search must never place an order")
    }

    @Test func seedsMenuAndDeliveredHistory() {
        #expect(service.allDishes().count == SeedData.dishes.count)
        #expect(service.orders().count == SeedData.pastOrders.count)
        #expect(service.activeOrder() == nil, "Seeded orders are all delivered")
    }

    @Test func biryaniSearchPrefersMostRecentlyOrdered() {
        let results = service.searchDishes("biryani")
        #expect(results.map(\.name).first == "Chicken Biryani")
        #expect(results.count == 3)
    }

    @Test func paneerDishesSearchIgnoresFillerWords() {
        let names = Set(service.searchDishes("show me paneer dishes").map(\.name))
        #expect(names == ["Paneer Tikka", "Paneer Butter Masala", "Palak Paneer"])
    }

    @Test func unknownSearchReturnsNothing() {
        #expect(service.searchDishes("pizza").isEmpty)
    }

    @Test func reorderWithDishCopiesLastMatchingOrder() throws {
        let order = try service.reorderLast(matching: "chicken-biryani")
        #expect(order.dishNames == ["Chicken Biryani", "Raita"])
        #expect(order.total == 420)
        #expect(order.placedAt == clock.now)
        #expect(service.activeOrder()?.id == order.id)
        #expect(service.orders().first?.id == order.id, "New order is newest")
    }

    @Test func reorderWithoutDishCopiesMostRecentOrder() throws {
        let order = try service.reorderLast()
        #expect(order.dishNames == ["Chicken Biryani", "Raita"])
    }

    @Test func reorderOfNeverOrderedDishThrows() {
        #expect(throws: OrderServiceError.noMatchingOrder(dishName: "Idli Sambar")) {
            try service.reorderLast(matching: "idli-sambar")
        }
    }

    @Test func statusAdvancesWithTimeUntilDelivered() throws {
        let order = try service.reorderLast(matching: "chicken-biryani") // 35 min ETA
        #expect(order.status(at: clock.now) == .placed)
        #expect(order.minutesRemaining(at: clock.now) == 35)

        clock.now += 60 // 6 simulated minutes
        #expect(order.status(at: clock.now) == .preparing)
        #expect(order.minutesRemaining(at: clock.now) == 29)

        clock.now += 3 * 60 // 24 simulated minutes
        #expect(order.status(at: clock.now) == .outForDelivery)

        clock.now += 3 * 60 // past the ETA
        #expect(order.status(at: clock.now) == .delivered)
        #expect(service.activeOrder() == nil)
    }

    @Test func placingFromMenuCreatesActiveOrder() throws {
        let order = try service.placeOrder(dishID: "masala-dosa")
        #expect(order.total == 180)
        #expect(service.activeOrder()?.id == order.id)
    }

    @Test func genericWordsBelongToMostRecentlyOrderedDish() throws {
        var aliases = service.spokenAliases()
        #expect(aliases["chicken-biryani"]?.contains("biryani") == true)
        #expect(aliases["veg-biryani"]?.contains("biryani") != true)

        // Ordering Veg Biryani makes it "the biryani".
        try service.placeOrder(dishID: "veg-biryani")
        aliases = service.spokenAliases()
        #expect(aliases["veg-biryani"]?.contains("biryani") == true)
        #expect(aliases["chicken-biryani"]?.contains("biryani") != true)
    }

    @Test func orderSearchFindsOrdersByGenericDishWord() {
        let orders = service.searchOrders("biryani")
        #expect(orders.count == 2)
        #expect(orders.first?.dishNames == ["Chicken Biryani", "Raita"])
        #expect(service.searchOrders("").isEmpty)
    }

    @Test func resetRestoresSeedData() throws {
        try service.reorderLast()
        service.resetDemoData()
        #expect(service.orders().count == SeedData.pastOrders.count)
        #expect(service.activeOrder() == nil)
    }
}
