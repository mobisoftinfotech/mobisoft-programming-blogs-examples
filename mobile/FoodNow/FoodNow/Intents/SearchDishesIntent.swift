import AppIntents
import SwiftUI

/// "Show me paneer dishes in FoodNow." Opens the app on the menu (and matching past orders)
/// filtered by the search term.
///
/// Adopts the `.system.searchInApp` schema: on the iOS 27.3 beta, Siri's open-ended planner
/// only routed requests to FoodNow when this schema was present (without it Siri replied
/// "FoodNow does not support in-app searching"). Side effect seen on device: Siri may also
/// send ordering requests here, so the search results include a Reorder button.
@AppIntent(schema: .system.searchInApp)
struct SearchDishesIntent: ShowInAppSearchResultsIntent {
    static let searchScopes: [StringSearchScope] = [.general]

    var criteria: StringSearchCriteria

    @MainActor
    // Keep the exact shape the schema defines (plain result, no dialog): build 2, which Siri
    // did route to, used this. Build 4 added a dialog and Siri no longer found the action
    // on device (cause not confirmed; the dialog is the only code difference).
    func perform() async throws -> some IntentResult {
        IntentLog.record("Search (in-app)", "term: \"\(criteria.term)\"")
        AppState.shared.showSearchResults(for: criteria.term)
        return .result()
    }
}
