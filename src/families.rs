use shakmaty::Color;

/// Which featured opening pack is selected.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum GroupKey {
    QueensGambit,
    ModernDefense,
    ItalianGame,
    CaroKann,
    PircDefense,
    KingsIndian,
}

/// Category of chess opening families.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Category {
    VsE4,
    VsD4,
    Versatile,
    WhiteRepertoire,
}

/// A structured chess opening family/pack.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Family {
    pub key: GroupKey,
    pub name: &'static str,
    pub lines_summary: &'static str,
    pub blurb: &'static str,
    pub description: &'static str,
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
            lines_summary: "QGD · QGA · Slav · Semi-Slav",
            blurb: "Exchange · Tarrasch · and more",
            description: "★ Queen's Gambit Pack — randomly selects from all Queen's Gambit, Slav, and Semi-Slav variations. A different line is chosen each time you click Start.",
            player_color: Color::White,
            category: Category::WhiteRepertoire,
            priority: true,
        },
        Family {
            key: GroupKey::ModernDefense,
            name: "Modern Defense",
            lines_summary: "Modern Defense ...g6",
            blurb: "vs 1.e4 · vs 1.d4 · and more",
            description: "★ Modern Defense Pack — randomly selects from all Modern Defense (...g6) lines. White plays realistic weighted-random responses.",
            player_color: Color::Black,
            category: Category::Versatile,
            priority: true,
        },
        Family {
            key: GroupKey::PircDefense,
            name: "Pirc Defense",
            lines_summary: "Pirc Defense ...d6",
            blurb: "Dynamic defense vs 1.e4",
            description: "★ Pirc Defense Pack — randomly selects from all Pirc Defense (...d6, ...Nf6, ...g6) lines. White plays realistic weighted-random responses.",
            player_color: Color::Black,
            category: Category::VsE4,
            priority: true,
        },
        Family {
            key: GroupKey::KingsIndian,
            name: "King's Indian Defense",
            lines_summary: "Classical · Sämisch · Four Pawns",
            blurb: "Aggressive hypermodern defense vs 1.d4",
            description: "★ King's Indian Defense Pack — randomly selects from all King's Indian Defense lines. White plays realistic weighted-random responses.",
            player_color: Color::Black,
            category: Category::VsD4,
            priority: true,
        },
        Family {
            key: GroupKey::ItalianGame,
            name: "Italian Game",
            lines_summary: "Giuoco Piano · Evans Gambit",
            blurb: "Two Knights · and more",
            description: "★ Italian Game Pack — randomly selects from all Italian Game variations (Giuoco Piano, Evans Gambit, Two Knights). A different line is chosen each game.",
            player_color: Color::White,
            category: Category::WhiteRepertoire,
            priority: false,
        },
        Family {
            key: GroupKey::CaroKann,
            name: "Caro-Kann Defense",
            lines_summary: "Advance · Classical · Exchange",
            blurb: "Panov · and more",
            description: "★ Caro-Kann Defense Pack — randomly selects from all Caro-Kann Defense lines (Advance, Classical, Exchange). White plays realistic weighted-random responses.",
            player_color: Color::Black,
            category: Category::VsE4,
            priority: false,
        },
    ]
}

/// Finds the opening family definition for a group key.
pub fn family_for_group(key: GroupKey) -> Family {
    families()
        .into_iter()
        .find(|f| f.key == key)
        .expect("Every GroupKey must have an associated Family")
}

/// Returns the player color for a given opening group key.
pub fn color_for_group(key: &GroupKey) -> Color {
    family_for_group(*key).player_color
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
    fn test_every_group_key_in_families() {
        let all_keys = [
            GroupKey::QueensGambit,
            GroupKey::ModernDefense,
            GroupKey::ItalianGame,
            GroupKey::CaroKann,
            GroupKey::PircDefense,
            GroupKey::KingsIndian,
        ];
        let fam = families();
        for key in all_keys {
            assert!(fam.iter().any(|f| f.key == key), "Missing family for {:?}", key);
        }
    }

    #[test]
    fn test_color_for_group_matches_family() {
        for family in families() {
            assert_eq!(family.player_color, color_for_group(&family.key));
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
