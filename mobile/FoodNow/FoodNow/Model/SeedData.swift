import Foundation

/// Mock menu and order history loaded on first launch (and on "Reset demo data").
nonisolated enum SeedData {
    struct DishSeed: Sendable {
        let id: String
        let name: String
        let price: Int
        let category: String
        let symbol: String
        let keywords: [String]
    }

    static let dishes: [DishSeed] = [
        .init(id: "chicken-biryani", name: "Chicken Biryani", price: 380, category: "Biryani", symbol: "fork.knife", keywords: ["biryani", "chicken", "rice"]),
        .init(id: "veg-biryani", name: "Veg Biryani", price: 300, category: "Biryani", symbol: "leaf", keywords: ["biryani", "vegetable", "rice"]),
        .init(id: "mutton-biryani", name: "Hyderabadi Mutton Biryani", price: 480, category: "Biryani", symbol: "flame", keywords: ["biryani", "mutton", "hyderabadi", "rice"]),
        .init(id: "paneer-tikka", name: "Paneer Tikka", price: 320, category: "Starters", symbol: "square.grid.3x3.fill", keywords: ["paneer", "tikka", "tandoor"]),
        .init(id: "paneer-butter-masala", name: "Paneer Butter Masala", price: 340, category: "Curries", symbol: "drop.fill", keywords: ["paneer", "curry", "masala"]),
        .init(id: "palak-paneer", name: "Palak Paneer", price: 310, category: "Curries", symbol: "leaf.fill", keywords: ["paneer", "palak", "spinach", "curry"]),
        .init(id: "butter-chicken", name: "Butter Chicken", price: 390, category: "Curries", symbol: "frying.pan", keywords: ["chicken", "curry", "murgh makhani"]),
        .init(id: "masala-dosa", name: "Masala Dosa", price: 180, category: "South Indian", symbol: "circle.circle", keywords: ["dosa", "south indian"]),
        .init(id: "idli-sambar", name: "Idli Sambar", price: 140, category: "South Indian", symbol: "circle.grid.2x1.fill", keywords: ["idli", "sambar", "south indian"]),
        .init(id: "chole-bhature", name: "Chole Bhature", price: 220, category: "North Indian", symbol: "circle.hexagongrid", keywords: ["chole", "bhature", "chickpea"]),
        .init(id: "garlic-naan", name: "Garlic Naan", price: 70, category: "Breads", symbol: "rectangle.roundedtop", keywords: ["naan", "bread", "garlic"]),
        .init(id: "raita", name: "Raita", price: 40, category: "Sides", symbol: "cup.and.saucer", keywords: ["raita", "yogurt", "curd"]),
        .init(id: "gulab-jamun", name: "Gulab Jamun", price: 120, category: "Desserts", symbol: "circle.fill", keywords: ["gulab jamun", "dessert", "sweet"]),
    ]

    struct OrderSeed: Sendable {
        let items: [(dishID: String, quantity: Int)]
        let daysAgo: Double
        let etaMinutes: Int
    }

    /// Past orders, all delivered. The most recent biryani order totals ₹420 for the demo script.
    static let pastOrders: [OrderSeed] = [
        .init(items: [("chicken-biryani", 1), ("raita", 1)], daysAgo: 1, etaMinutes: 35),
        .init(items: [("paneer-tikka", 1), ("garlic-naan", 2)], daysAgo: 3, etaMinutes: 30),
        .init(items: [("masala-dosa", 2)], daysAgo: 5, etaMinutes: 25),
        .init(items: [("butter-chicken", 1), ("garlic-naan", 2), ("gulab-jamun", 1)], daysAgo: 8, etaMinutes: 40),
        .init(items: [("veg-biryani", 1)], daysAgo: 12, etaMinutes: 35),
    ]
}
