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

impl GroupKey {
    /// Fixed short ID of the pack (`P1`..). Exhaustive `match`: a new pack cannot compile
    /// without one. NEVER renumber or reuse an ID; a new pack takes the next free number.
    pub fn id(self) -> &'static str {
        match self {
            GroupKey::QueensGambit => "P1",
            GroupKey::ModernDefense => "P2",
            GroupKey::PircDefense => "P3",
            GroupKey::KingsIndian => "P4",
            GroupKey::ItalianGame => "P5",
            GroupKey::CaroKann => "P6",
        }
    }
}

/// What the player faces: the top level of the setup-screen hierarchy.
///
/// The category decides the colour the player takes, so the two can never disagree.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Category {
    PlayAsWhite,
    VsE4,
    VsD4,
    Versatile,
}

impl Category {
    /// Every category, in display order.
    pub const ALL: [Category; 4] =
        [Category::PlayAsWhite, Category::VsE4, Category::VsD4, Category::Versatile];

    /// Section heading shown on the setup screen and next to search results.
    pub fn label(self) -> &'static str {
        match self {
            Category::PlayAsWhite => "Play as White",
            Category::VsE4 => "Defend vs 1.e4 (Black)",
            Category::VsD4 => "Defend vs 1.d4 (Black)",
            Category::Versatile => "Versatile (Black, works vs 1.e4, 1.d4 and more)",
        }
    }

    /// The colour the player takes in every pack of this category.
    pub fn player_color(self) -> Color {
        match self {
            Category::PlayAsWhite => Color::White,
            Category::VsE4 | Category::VsD4 | Category::Versatile => Color::Black,
        }
    }

    /// For Black categories, the White first move(s) the packs answer.
    pub fn answers(self) -> Option<&'static str> {
        match self {
            Category::PlayAsWhite => None,
            Category::VsE4 => Some("1.e4"),
            Category::VsD4 => Some("1.d4"),
            Category::Versatile => Some("1.e4, 1.d4 and more"),
        }
    }
}

/// A structured chess opening family/pack.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Family {
    pub key: GroupKey,
    pub name: &'static str,
    /// Sub-lines the pack covers, shown on the card as "Covers: …".
    pub covers: &'static [&'static str],
    pub blurb: &'static str,
    pub description: &'static str,
    pub category: Category,
    pub priority: bool,
}

impl Family {
    /// The colour the player takes in this pack.
    pub fn player_color(&self) -> Color {
        self.category.player_color()
    }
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
            covers: &["Queen's Gambit Declined", "Queen's Gambit Accepted", "Slav", "Semi-Slav"],
            blurb: "White's classic pawn offer: 1.d4 d5 2.c4",
            description: "★ Queen's Gambit Pack — randomly selects from all Queen's Gambit, Slav, and Semi-Slav variations. A different line is chosen each time you click Start.",
            category: Category::PlayAsWhite,
            priority: true,
        },
        GroupKey::ModernDefense => Family {
            key: GroupKey::ModernDefense,
            name: "Modern Defense",
            covers: &["Semi-Averbakh", "Two Knights", "Bishop Attack", "Lizard"],
            blurb: "Flexible ...g6 setup that works against almost anything",
            description: "★ Modern Defense Pack — randomly selects from all Modern Defense (...g6) lines. White plays realistic weighted-random responses.",
            category: Category::Versatile,
            priority: true,
        },
        GroupKey::PircDefense => Family {
            key: GroupKey::PircDefense,
            name: "Pirc Defense",
            covers: &["Austrian", "Classical", "150 Attack"],
            blurb: "Dynamic ...d6, ...Nf6, ...g6 setup against 1.e4",
            description: "★ Pirc Defense Pack — randomly selects from all Pirc Defense (...d6, ...Nf6, ...g6) lines. White plays realistic weighted-random responses.",
            category: Category::VsE4,
            priority: true,
        },
        GroupKey::KingsIndian => Family {
            key: GroupKey::KingsIndian,
            name: "King's Indian Defense",
            covers: &["Classical", "Orthodox", "Sämisch", "Fianchetto", "Four Pawns"],
            blurb: "Aggressive hypermodern counterattack against 1.d4",
            description: "★ King's Indian Defense Pack — randomly selects from all King's Indian Defense lines. White plays realistic weighted-random responses.",
            category: Category::VsD4,
            priority: true,
        },
        GroupKey::ItalianGame => Family {
            key: GroupKey::ItalianGame,
            name: "Italian Game",
            covers: &["Giuoco Piano", "Evans Gambit", "Two Knights"],
            blurb: "Classical 1.e4 e5 development with Bc4",
            description: "Italian Game Pack — randomly selects from all Italian Game variations (Giuoco Piano, Evans Gambit, Two Knights). A different line is chosen each game.",
            category: Category::PlayAsWhite,
            priority: false,
        },
        GroupKey::CaroKann => Family {
            key: GroupKey::CaroKann,
            name: "Caro-Kann Defense",
            covers: &["Advance", "Classical", "Exchange", "Panov"],
            blurb: "Solid ...c6 and ...d5 setup against 1.e4",
            description: "Caro-Kann Defense Pack — randomly selects from all Caro-Kann Defense lines (Advance, Classical, Exchange). White plays realistic weighted-random responses.",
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
    family_for_group(*key).player_color()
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
            assert_eq!(family.player_color(), color_for_group(&family.key));
            assert_eq!(family.player_color(), family.category.player_color());
        }
    }

    #[test]
    fn test_every_group_key_in_exactly_one_category() {
        for &key in GroupKey::ALL {
            let homes = Category::ALL
                .iter()
                .filter(|&&c| by_category(c).iter().any(|f| f.key == key))
                .count();
            assert_eq!(homes, 1, "{:?} must be in exactly one category", key);
        }
        let total: usize = Category::ALL.iter().map(|&c| by_category(c).len()).sum();
        assert_eq!(total, GroupKey::ALL.len());
    }

    #[test]
    fn test_category_metadata() {
        let labels: HashSet<_> = Category::ALL.iter().map(|c| c.label()).collect();
        assert_eq!(labels.len(), Category::ALL.len(), "labels must be distinct");
        assert_eq!(Category::PlayAsWhite.label(), "Play as White");
        assert_eq!(Category::VsE4.label(), "Defend vs 1.e4 (Black)");
        assert_eq!(Category::VsD4.label(), "Defend vs 1.d4 (Black)");
        assert_eq!(
            Category::Versatile.label(),
            "Versatile (Black, works vs 1.e4, 1.d4 and more)"
        );
        // Black categories say which White first move they answer; White ones do not.
        for &c in &Category::ALL {
            assert_eq!(c.answers().is_some(), c.player_color() == Color::Black, "{:?}", c);
        }
        assert_eq!(Category::VsE4.answers(), Some("1.e4"));
        assert_eq!(Category::VsD4.answers(), Some("1.d4"));
    }

    /// Every "Covers:" term must start a name segment of a line in the pack's data.
    /// Segments are the parts of an opening name between ':' and ',', so "Classical"
    /// is not satisfied by "Semi-Classical Variation".
    #[test]
    fn test_covers_match_dataset() {
        let names: Vec<&str> = [
            include_str!("../assets/openings/a.tsv"),
            include_str!("../assets/openings/b.tsv"),
            include_str!("../assets/openings/c.tsv"),
            include_str!("../assets/openings/d.tsv"),
            include_str!("../assets/openings/e.tsv"),
        ]
        .iter()
        .flat_map(|tsv| tsv.lines().skip(1))
        .filter_map(|line| line.split('\t').nth(1))
        .collect();

        for family in families() {
            assert!(!family.covers.is_empty(), "{:?} has no covers", family.key);
            for &term in family.covers {
                let found = names.iter().any(|&n| {
                    let e = OpeningEntry { row: 0, eco: String::new(), name: n.into(), pgn: String::new() };
                    entry_in_group(family.key, &e)
                        && n.split([':', ',']).any(|segment| segment.trim().starts_with(term))
                });
                assert!(found, "{:?}: no dataset line matches cover '{}'", family.key, term);
            }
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

        let white_rep = by_category(Category::PlayAsWhite);
        assert_eq!(white_rep.len(), 2);
    }

    #[test]
    fn test_priority_split() {
        let featured: HashSet<_> = families().into_iter().filter(|f| f.priority).map(|f| f.key).collect();
        let expected: HashSet<_> = [
            GroupKey::QueensGambit,
            GroupKey::ModernDefense,
            GroupKey::PircDefense,
            GroupKey::KingsIndian,
        ]
        .into_iter()
        .collect();
        assert_eq!(featured, expected);
        let more: Vec<_> = families().into_iter().filter(|f| !f.priority).map(|f| f.key).collect();
        assert_eq!(more, [GroupKey::ItalianGame, GroupKey::CaroKann]);
    }

    #[test]
    fn test_entry_in_group_matches_filters() {
        let e = |name: &str| OpeningEntry { row: 0, eco: "A00".into(), name: name.into(), pgn: "1. e4".into() };
        assert!(entry_in_group(GroupKey::KingsIndian, &e("King's Indian Defense: Sämisch")));
        assert!(!entry_in_group(GroupKey::KingsIndian, &e("Pirc Defense")));
        assert!(entry_in_group(GroupKey::PircDefense, &e("Pirc Defense: Austrian Attack")));
        assert!(!entry_in_group(GroupKey::ModernDefense, &e("Pirc Defense")));
    }

    #[test]
    fn pack_ids_are_unique_and_well_formed() {
        let mut seen = std::collections::HashSet::new();
        for &k in GroupKey::ALL {
            let id = k.id();
            let b = id.as_bytes();
            assert!(b.len() == 2 && b[0] == b'P' && b[1].is_ascii_digit(), "bad pack id {id}");
            assert!(seen.insert(id), "duplicate pack id {id}");
        }
        assert_eq!(GroupKey::QueensGambit.id(), "P1");
    }
}
