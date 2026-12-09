use shakmaty::Color;
use crate::setup::GroupKey;

/// Category of chess opening families.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Category {
    VsE4,
    VsD4,
    Versatile,
    WhiteRepertoire,
}

/// A structured chess opening family/pack.
#[derive(Clone, Debug, PartialEq)]
pub struct Family {
    pub key: GroupKey,
    pub name: &'static str,
    pub blurb: &'static str,
    pub player_color: Color,
    pub category: Category,
    pub priority: bool,
}

/// Returns the complete list of opening families.
pub fn families() -> Vec<Family> {
    vec![
        Family {
            key: GroupKey::QueensGambit,
            name: "Queen's Gambit",
            blurb: "White's premier classical response to 1...d5.",
            player_color: Color::White,
            category: Category::WhiteRepertoire,
            priority: true,
        },
        Family {
            key: GroupKey::ModernDefense,
            name: "Modern Defense",
            blurb: "Versatile hypermodern defense with ...g6 and ...Bg7.",
            player_color: Color::Black,
            category: Category::Versatile,
            priority: true,
        },
        Family {
            key: GroupKey::ItalianGame,
            name: "Italian Game",
            blurb: "Classic e4 opening fighting for the center.",
            player_color: Color::White,
            category: Category::WhiteRepertoire,
            priority: false,
        },
        Family {
            key: GroupKey::CaroKann,
            name: "Caro-Kann Defense",
            blurb: "Solid, resilient defense for Black against 1.e4.",
            player_color: Color::Black,
            category: Category::VsE4,
            priority: false,
        },
        Family {
            key: GroupKey::PircDefense,
            name: "Pirc Defense",
            blurb: "Dynamic counterattacking defense with ...d6, ...Nf6 and ...g6.",
            player_color: Color::Black,
            category: Category::VsE4,
            priority: true,
        },
        Family {
            key: GroupKey::KingsIndian,
            name: "King's Indian Defense",
            blurb: "Aggressive hypermodern weapon for Black against 1.d4.",
            player_color: Color::Black,
            category: Category::VsD4,
            priority: true,
        },
    ]
}

/// Filters the opening families by category.
pub fn by_category(category: Category) -> Vec<Family> {
    families()
        .into_iter()
        .filter(|f| f.category == category)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn test_families_no_duplicates() {
        let mut keys = HashSet::new();
        for family in families() {
            assert!(keys.insert(family.key), "Duplicate family key found!");
        }
    }

    #[test]
    fn test_by_category() {
        let vs_e4 = by_category(Category::VsE4);
        assert_eq!(vs_e4.len(), 2);
        assert!(vs_e4.iter().any(|f| f.key == GroupKey::CaroKann));
        assert!(vs_e4.iter().any(|f| f.key == GroupKey::PircDefense));

        let vs_d4 = by_category(Category::VsD4);
        assert_eq!(vs_d4.len(), 1);
        assert_eq!(vs_d4[0].key, GroupKey::KingsIndian);

        let versatile = by_category(Category::Versatile);
        assert_eq!(versatile.len(), 1);
        assert_eq!(versatile[0].key, GroupKey::ModernDefense);

        let white_rep = by_category(Category::WhiteRepertoire);
        assert_eq!(white_rep.len(), 2);
    }
}
