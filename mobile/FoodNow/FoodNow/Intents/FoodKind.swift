import AppIntents

/// The generic food words people say ("order biryani again"). App Shortcut phrases with a
/// DishEntity parameter only match full dish titles ("Chicken Biryani"), so on device
/// "Order biryani again on FoodNow" fell through to the search action. An AppEnum is known at
/// build time, so Siri can match these words in phrases exactly.
enum FoodKind: String, AppEnum {
    case biryani, paneer, dosa, idli, chole, naan, raita, chicken
    case gulabJamun = "gulab jamun"

    static let typeDisplayRepresentation: TypeDisplayRepresentation = "Food"

    static let caseDisplayRepresentations: [FoodKind: DisplayRepresentation] = [
        .biryani: DisplayRepresentation(title: "Biryani", synonyms: ["biriyani", "briyani"]),
        .paneer: DisplayRepresentation(title: "Paneer", synonyms: ["paneer tikka"]),
        .dosa: DisplayRepresentation(title: "Dosa", synonyms: ["masala dosa"]),
        .idli: DisplayRepresentation(title: "Idli", synonyms: ["idli sambar"]),
        .chole: DisplayRepresentation(title: "Chole", synonyms: ["chole bhature"]),
        .naan: DisplayRepresentation(title: "Naan", synonyms: ["garlic naan"]),
        .raita: DisplayRepresentation(title: "Raita"),
        .chicken: DisplayRepresentation(title: "Chicken"),
        .gulabJamun: DisplayRepresentation(title: "Gulab Jamun"),
    ]
}
