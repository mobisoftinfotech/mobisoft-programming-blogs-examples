import Foundation
import SwiftData

/// A menu item. Prices are whole rupees to keep the demo simple.
@Model
final class Dish {
    @Attribute(.unique) var id: String
    var name: String
    var price: Int
    var category: String
    /// SF Symbol shown in lists, snippets and Siri results.
    var symbol: String
    /// Extra words people might say for this dish ("biryani", "paneer").
    var keywords: [String]
    var sortIndex: Int

    init(id: String, name: String, price: Int, category: String, symbol: String, keywords: [String], sortIndex: Int) {
        self.id = id
        self.name = name
        self.price = price
        self.category = category
        self.symbol = symbol
        self.keywords = keywords
        self.sortIndex = sortIndex
    }

    /// Text that free-text search and entity queries match against.
    var searchableText: [String] { [name, category] + keywords }
}
