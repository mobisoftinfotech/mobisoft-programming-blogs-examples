import AppIntents
import AppIntentsTesting
import XCTest

/// Runs FoodNow's App Intents and entity queries the way the system does, against the
/// installed app. Each test starts from the seeded demo data (all past orders delivered).
final class IntentTests: XCTestCase {
    private let definitions = IntentDefinitions(bundleIdentifier: "com.mobisoft.foodnow")

    private var dishes: AppEntityDefinition { definitions.entities["DishEntity"] }
    private var reorder: AppIntentDefinition { definitions.intents["ReorderLastOrderIntent"] }
    private var track: AppIntentDefinition { definitions.intents["TrackOrderIntent"] }
    private var findOrders: AppIntentDefinition { definitions.intents["FindOrdersIntent"] }

    override func setUp() async throws {
        continueAfterFailure = false
        try await definitions.intents["ResetDemoDataIntent"].makeIntent().run()
    }

    // MARK: Entity queries

    func testDishQueryResolvesBiryaniToChickenBiryani() async throws {
        let matches = try await dishes.entities(matching: "biryani")
        let first = try XCTUnwrap(matches.first)
        let name: String = try first.name
        XCTAssertEqual(name, "Chicken Biryani")
    }

    func testDishQueryFindsPaneerDishes() async throws {
        let matches = try await dishes.entities(matching: "paneer")
        XCTAssertEqual(matches.count, 3)
    }

    // MARK: Reorder

    func testReorderWithDish() async throws {
        let biryani = dishes.makeReference(identifier: "chicken-biryani")
        let result = try await reorder.makeIntent(dish: biryani).run()

        let total: Int = try result.value.total
        let names: [String] = try result.value.dishNames
        XCTAssertEqual(total, 420)
        XCTAssertEqual(names, ["Chicken Biryani", "Raita"])
    }

    /// "Order biryani again on FoodNow": the generic word picks the newest order with any biryani.
    func testReorderWithFoodWord() async throws {
        let biryani = definitions.enums["FoodKind"].makeCase("biryani")
        let result = try await reorder.makeIntent(food: biryani).run()

        let total: Int = try result.value.total
        let names: [String] = try result.value.dishNames
        XCTAssertEqual(total, 420)
        XCTAssertEqual(names, ["Chicken Biryani", "Raita"])
    }

    /// "Reorder my last paneer from FoodNow": paneer, not the newer Chicken Biryani order.
    func testReorderWithPaneerOrdersPaneer() async throws {
        let paneer = definitions.enums["FoodKind"].makeCase("paneer")
        let result = try await reorder.makeIntent(food: paneer).run()

        let names: [String] = try result.value.dishNames
        let total: Int = try result.value.total
        XCTAssertEqual(names, ["Paneer Tikka", "Garlic Naan"])
        XCTAssertEqual(total, 460)
    }

    /// If Siri drops the food word, Reorder must ask, not fall back to the newest order.
    func testReorderWithoutDishDoesNotGuess() async throws {
        do {
            try await reorder.makeIntent().run()
            XCTFail("Expected Reorder to ask which dish instead of ordering something")
        } catch {
            // Expected: needs a value for Dish.
        }
        let track = try await self.track.makeIntent().run()
        let active: (any IntentValueExpressing)? = track.value
        XCTAssertNil(active, "Nothing should have been ordered")
    }

    func testRepeatLastOrderUsesMostRecentOrder() async throws {
        let result = try await definitions.intents["RepeatLastOrderIntent"].makeIntent().run()
        let names: [String] = try result.value.dishNames
        XCTAssertEqual(names, ["Chicken Biryani", "Raita"])
    }

    func testReorderWithNoMatchingOrderFails() async throws {
        let idli = dishes.makeReference(identifier: "idli-sambar")
        do {
            try await reorder.makeIntent(dish: idli).run()
            XCTFail("Expected an error: Idli Sambar was never ordered")
        } catch {
            // Expected: "I couldn't find a past FoodNow order with Idli Sambar."
        }
    }

    func testReorderSpecificPastOrder() async throws {
        // Find the dosa order the way Siri would, then pass it to Reorder.
        let found = try await findOrders.makeIntent(dish: dishes.makeReference(identifier: "masala-dosa")).run()
        let orders: DynamicPropertyPath = found.value
        let dosaOrder: AnyAppEntity = try orders[0]

        let reordered = try await reorder.makeIntent(order: dosaOrder).run()
        let names: [String] = try reordered.value.dishNames
        let total: Int = try reordered.value.total
        XCTAssertEqual(names, ["Masala Dosa"])
        XCTAssertEqual(total, 360)
    }

    // MARK: Order (new)

    private var orderDish: AppIntentDefinition { definitions.intents["OrderDishIntent"] }

    /// "Order Paneer Tikka from FoodNow" orders exactly that dish, not a past order.
    func testOrderDishOrdersThatDish() async throws {
        let paneerTikka = dishes.makeReference(identifier: "paneer-tikka")
        let result = try await orderDish.makeIntent(dish: paneerTikka).run()

        let names: [String] = try result.value.dishNames
        let total: Int = try result.value.total
        XCTAssertEqual(names, ["Paneer Tikka"])
        XCTAssertEqual(total, 320)
    }

    /// "Order dosa from FoodNow": only one dosa on the menu, so no question needed.
    func testOrderFoodWordWithOneMatchingDish() async throws {
        let dosa = definitions.enums["FoodKind"].makeCase("dosa")
        let result = try await orderDish.makeIntent(food: dosa).run()

        let names: [String] = try result.value.dishNames
        XCTAssertEqual(names, ["Masala Dosa"])
    }

    /// "Order something from FoodNow" asks what to order instead of ordering anything.
    func testOrderWithoutDishDoesNotGuess() async throws {
        do {
            try await orderDish.makeIntent().run()
            XCTFail("Expected Order to ask what to order")
        } catch {
            // Expected: needs a value for Dish.
        }
        let result = try await track.makeIntent().run()
        let active: (any IntentValueExpressing)? = result.value
        XCTAssertNil(active, "Nothing should have been ordered")
    }

    // MARK: Find orders

    func testFindOrdersWithDish() async throws {
        let result = try await findOrders.makeIntent(dish: dishes.makeReference(identifier: "chicken-biryani")).run()
        let orders: DynamicPropertyPath = result.value
        let names: [String] = try orders[0].dishNames
        XCTAssertEqual(names, ["Chicken Biryani", "Raita"])
    }

    func testFindOrdersWithoutDishReturnsHistory() async throws {
        let result = try await findOrders.makeIntent().run()
        let orders: DynamicPropertyPath = result.value
        let fifth: AnyAppEntity = try orders[4] // 5 seeded orders
        let names: [String] = try fifth.dishNames
        XCTAssertEqual(names, ["Veg Biryani"])
    }

    func testOrderQueryMatchesGenericWord() async throws {
        let matches = try await definitions.entities["OrderEntity"].entities(matching: "biryani")
        XCTAssertEqual(matches.count, 2)
    }

    // MARK: Track

    func testTrackWithNoActiveOrder() async throws {
        let result = try await track.makeIntent().run()
        let order: (any IntentValueExpressing)? = result.value
        XCTAssertNil(order)
    }

    func testTrackAfterReorderShowsActiveOrder() async throws {
        try await reorder.makeIntent(dish: dishes.makeReference(identifier: "chicken-biryani")).run()

        let result = try await track.makeIntent().run()
        let total: Int = try result.value.total
        let eta: Int = try result.value.etaMinutes
        XCTAssertEqual(total, 420)
        XCTAssertGreaterThan(eta, 0)
        XCTAssertLessThanOrEqual(eta, 35)
    }
}
