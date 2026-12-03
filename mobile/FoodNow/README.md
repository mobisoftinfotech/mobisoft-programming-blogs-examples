# FoodNow – Siri-ready demo app

A small SwiftUI food-ordering app whose actions Siri can run without opening the app: reorder a past order, order a dish, track a delivery, look up past orders and search the menu. It is a sample of how to expose an app to the new Siri with App Intents, App Entities, App Shortcuts and Spotlight indexing, plus notes on what actually worked on a real iPhone.

All data is local mock data (a 13-dish menu and 5 past orders, stored with SwiftData). There is no backend, login or payment.

## Requirements

- Xcode 27.2 or later (iOS 27.2 SDK). Deployment target is iOS 27.0.
- To try Siri: an Apple Intelligence–capable iPhone (iPhone 15 Pro or newer) on iOS 27.2, with Apple Intelligence and Siri turned on and Developer Mode enabled. Tested on an iPhone 15 Pro on iOS 27.2.
- The simulator is enough to build the app and run the tests.

## Run

1. Open `FoodNow.xcodeproj`.
2. Target **FoodNow** → Signing & Capabilities → choose your Team (a free Apple ID works). Change the bundle identifier from `com.mobisoft.foodnow` to one of your own; if you do, also change it in `FoodNowIntentTests/IntentTests.swift`.
3. Run on the iPhone and open the app once, so the system indexes the intents, dishes, orders and App Shortcuts.
4. Ask Siri, for example: "Order biryani again on FoodNow", "Where's my FoodNow order?", "Show paneer dishes in FoodNow".

Tests (simulator): `⌘U`, or
`xcodebuild -scheme FoodNow -destination 'platform=iOS Simulator,name=<iOS 27.2 simulator>' test`

- `FoodNowTests`: unit tests for `OrderService` (search, reorder, delivery clock).
- `FoodNowIntentTests`: run the App Intents and entity queries through `AppIntentsTesting`, against the installed app.

## How it works

Siri never touches the UI. It runs an App Intent, which calls the same `OrderService` the screens use, so an order placed by Siri is identical to one placed by tapping.

| Siri action | Intent | Example phrase |
| --- | --- | --- |
| Reorder Food | `ReorderLastOrderIntent` | "Order biryani again on FoodNow" |
| Order Food | `OrderDishIntent` | "Order Paneer Tikka from FoodNow" |
| Repeat Last Order | `RepeatLastOrderIntent` | "Get me the same thing as last time from FoodNow" |
| Track Order | `TrackOrderIntent` | "Where's my FoodNow order?" |
| Find Past Orders | `FindOrdersIntent` | "What did I order last on FoodNow" |
| Search (in-app) | `SearchDishesIntent` | "Show paneer dishes in FoodNow" |

All phrases are in `Intents/FoodNowShortcuts.swift`. Ordering actions always ask for confirmation, with a snippet showing the dishes and total.

```
FoodNow/
  Model/       Dish, Order, delivery clock, seed data (SwiftData)
  Services/    OrderService (all reads and writes), IntentLog (Siri debug log)
  Intents/     App Intents, DishEntity / OrderEntity, FoodKind, App Shortcuts, Spotlight indexing
  Views/       Menu, Orders and Status tabs, Siri snippet views
```

## Things to know

- **Status clock:** order status is derived from elapsed time at 6× speed (`DeliveryClock.speed` in `Model/Order.swift`). A 35-minute order is delivered in about 6 real minutes, and Siri sees the correct status even when the app is closed.
- **Demo menu** (ladybug icon on the Status tab): *Siri log*, *Advance status* and *Reset demo data*. Launching with the `-resetDemoData` argument also resets.
- **Siri log:** every intent run is recorded (which action, with what values, and the outcome) and shown under Status → Demo → Siri log. It is the quickest way to see what Siri actually did.
- **App Schemas:** the iOS 27.2 SDK has no food/ordering schema domain, so the ordering intents are custom, with detailed titles, descriptions and search keywords. Only the search intent uses a schema (`.system.searchInApp`).
- **Hidden intent:** `ResetDemoDataIntent` (`isDiscoverable = false`) is used by the intent tests.

## What we learned testing with Siri

Findings from testing by voice on an iPhone 15 Pro (iOS 27.2):

- **Custom intents need App Shortcut phrases.** Without a schema, Siri only ran FoodNow's custom intents when a request matched an App Shortcut phrase. Everything else went to the search intent.
- **The search schema is a catch-all.** With `.system.searchInApp`, Siri sends anything it can't match to search, including ordering and tracking requests. Without it, Siri said "FoodNow doesn't support in-app searching". So search must handle order words sensibly and must never place an order itself.
- **Entity parameters in phrases only match full titles.** "Order biryani again" didn't match a `DishEntity` phrase ("Chicken Biryani"); an `AppEnum` of generic food words (`FoodKind`) did.
- **Near-identical phrases collide.** "Reorder my last paneer" matched "Reorder my last order", the food word was dropped, and the wrong order was placed. Intents now ask instead of guessing, and "same as last time" is a separate intent with different wording.
- **Speech recognition writes "re-order".** Phrases starting "Reorder…" never matched by voice, so "Re-order…" variants were added.
- **Bump the build number** after changing intents or phrases, so iOS re-reads the app's actions.
