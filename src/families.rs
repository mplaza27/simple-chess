use shakmaty::Color;

use crate::openings::OpeningEntry;

/// Defines `GroupKey` together with `GroupKey::ALL`, so the list of keys used
/// by `families()` and the tests is generated from the enum itself.
macro_rules! group_keys {
    ($($variant:ident),+ $(,)?) => {
        /// Which featured opening pack is selected.
        #[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
        pub enum GroupKey {
            $($variant),+
        }

        impl GroupKey {
            /// Every key, in display order.
            pub const ALL: &'static [GroupKey] = &[$(GroupKey::$variant),+];
        }
    };
}

group_keys!(QueensGambit, ModernDefense, PircDefense, KingsIndian, ItalianGame, CaroKann);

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

/// Returns the opening family definition for a group key.
///
/// The `match` is exhaustive, so adding a `GroupKey` variant without a family
/// is a compile error and lookup can never fail.
pub fn family_for_group(key: GroupKey) -> Family {
    match key {
        GroupKey::QueensGambit => Family {
            key: GroupKey::QueensGambit,
            name: "Queen's Gambit",
            lines_summary: "QGD · QGA · Slav · Semi-Slav",
            blurb: "Exchange · Tarrasch · and more",
            description: "★ Queen's Gambit Pack — randomly selects from all Queen's Gambit, Slav, and Semi-Slav variations. A different line is chosen each time you click Start.",
            player_color: Color::White,
            category: Category::WhiteRepertoire,
            priority: true,
        },
        GroupKey::ModernDefense => Family {
            key: GroupKey::ModernDefense,
            name: "Modern Defense",
            lines_summary: "Modern Defense ...g6",
            blurb: "vs 1.e4 · vs 1.d4 · and more",
            description: "★ Modern Defense Pack — randomly selects from all Modern Defense (...g6) lines. White plays realistic weighted-random responses.",
            player_color: Color::Black,
            category: Category::Versatile,
            priority: true,
        },
        GroupKey::PircDefense => Family {
            key: GroupKey::PircDefense,
            name: "Pirc Defense",
            lines_summary: "Pirc Defense ...d6",
            blurb: "Dynamic defense vs 1.e4",
            description: "★ Pirc Defense Pack — randomly selects from all Pirc Defense (...d6, ...Nf6, ...g6) lines. White plays realistic weighted-random responses.",
            player_color: Color::Black,
            category: Category::VsE4,
            priority: true,
        },
        GroupKey::KingsIndian => Family {
            key: GroupKey::KingsIndian,
            name: "King's Indian Defense",
            lines_summary: "Classical · Sämisch · Four Pawns",
            blurb: "Aggressive hypermodern defense vs 1.d4",
            description: "★ King's Indian Defense Pack — randomly selects from all King's Indian Defense lines. White plays realistic weighted-random responses.",
            player_color: Color::Black,
            category: Category::VsD4,
            priority: true,
        },
        GroupKey::ItalianGame => Family {
            key: GroupKey::ItalianGame,
            name: "Italian Game",
            lines_summary: "Giuoco Piano · Evans Gambit",
            blurb: "Two Knights · and more",
            description: "★ Italian Game Pack — randomly selects from all Italian Game variations (Giuoco Piano, Evans Gambit, Two Knights). A different line is chosen each game.",
            player_color: Color::White,
            category: Category::WhiteRepertoire,
            priority: false,
        },
        GroupKey::CaroKann => Family {
            key: GroupKey::CaroKann,
            name: "Caro-Kann Defense",
            lines_summary: "Advance · Classical · Exchange",
            blurb: "Panov · and more",
            description: "★ Caro-Kann Defense Pack — randomly selects from all Caro-Kann Defense lines (Advance, Classical, Exchange). White plays realistic weighted-random responses.",
            player_color: Color::Black,
            category: Category::VsE4,
            priority: false,
        },
    }
}

/// Returns the complete list of opening families, in `GroupKey::ALL` order.
pub fn families() -> Vec<Family> {
    GroupKey::ALL.iter().copied().map(family_for_group).collect()
}

/// Returns the player color for a given opening group key.
pub fn color_for_group(key: &GroupKey) -> Color {
    family_for_group(*key).player_color
}

/// Returns true if an entry belongs to the Queen's Gambit family.
pub fn is_queens_gambit(e: &OpeningEntry) -> bool {
    e.name.starts_with("Queen's Gambit")
        || e.name.starts_with("Slav Defense")
        || e.name.starts_with("Semi-Slav Defense")
}

/// Returns true if an entry belongs to the Modern Defense family.
pub fn is_modern_defense(e: &OpeningEntry) -> bool {
    e.name.starts_with("Modern Defense")
}

/// Returns true if an entry belongs to the Pirc Defense family.
pub fn is_pirc_defense(e: &OpeningEntry) -> bool {
    e.name.starts_with("Pirc Defense")
}

/// Returns true if an entry belongs to the King's Indian Defense family.
pub fn is_kings_indian(e: &OpeningEntry) -> bool {
    e.name.starts_with("King's Indian Defense")
}

/// Returns true if an entry belongs to the Italian Game family.
pub fn is_italian_game(e: &OpeningEntry) -> bool {
    e.name.starts_with("Italian Game")
}

/// Returns true if an entry belongs to the Caro-Kann Defense family.
pub fn is_caro_kann(e: &OpeningEntry) -> bool {
    e.name.starts_with("Caro-Kann Defense")
}

/// Returns true if an entry belongs to the pack identified by `key`.
pub fn entry_in_group(key: GroupKey, e: &OpeningEntry) -> bool {
    match key {
        GroupKey::QueensGambit => is_queens_gambit(e),
        GroupKey::ModernDefense => is_modern_defense(e),
        GroupKey::PircDefense => is_pirc_defense(e),
        GroupKey::KingsIndian => is_kings_indian(e),
        GroupKey::ItalianGame => is_italian_game(e),
        GroupKey::CaroKann => is_caro_kann(e),
    }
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
        let fam = families();
        assert_eq!(fam.len(), GroupKey::ALL.len());
        for &key in GroupKey::ALL {
            assert_eq!(family_for_group(key).key, key);
            assert_eq!(fam.iter().filter(|f| f.key == key).count(), 1, "{:?}", key);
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

    #[test]
    fn test_priority_split() {
        let featured: Vec<_> = families().into_iter().filter(|f| f.priority).map(|f| f.key).collect();
        assert_eq!(
            featured,
            [GroupKey::QueensGambit, GroupKey::ModernDefense, GroupKey::PircDefense, GroupKey::KingsIndian]
        );
        let more: Vec<_> = families().into_iter().filter(|f| !f.priority).map(|f| f.key).collect();
        assert_eq!(more, [GroupKey::ItalianGame, GroupKey::CaroKann]);
    }

    #[test]
    fn test_entry_in_group_matches_filters() {
        let e = |name: &str| OpeningEntry { eco: "A00".into(), name: name.into(), pgn: "1. e4".into() };
        assert!(entry_in_group(GroupKey::KingsIndian, &e("King's Indian Defense: Sämisch")));
        assert!(!entry_in_group(GroupKey::KingsIndian, &e("Pirc Defense")));
        assert!(entry_in_group(GroupKey::PircDefense, &e("Pirc Defense: Austrian Attack")));
        assert!(!entry_in_group(GroupKey::ModernDefense, &e("Pirc Defense")));
    }
}
