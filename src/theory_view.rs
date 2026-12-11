//! # theory_view.rs — Opening theory in the game screen
//!
//! Glue between the pure content in [`crate::theory`] and the board UI:
//!
//! - **Pure helpers** (unit-tested natively): `GroupKey` → theory family id,
//!   [`why_content`] (what the "Why this move" card says for a SAN line),
//!   [`advice_badge`] (label + colours per [`AdviceKind`]).
//! - **Components**: [`WhyCard`], [`OpeningIdeas`], [`AfterBookView`].
//!
//! All text is plain DOM text (no `aria-live` on the Why card: it would be too chatty).

use leptos::prelude::*;

use crate::board::{ACCENT, BORDER, FONT, TEXT};
use crate::families::GroupKey;
use crate::theory::{
    annotate_nearest, generic_tip, AdviceKind, AfterBook, FamilyTheory, Idea,
};

// ── Pure helpers ───────────────────────────────────────────────────────────

/// Theory family id (as understood by [`crate::theory::family_theory`]) for a pack.
///
/// The `match` is exhaustive, so a new `GroupKey` without a mapping is a compile error.
pub fn theory_id(key: GroupKey) -> &'static str {
    match key {
        GroupKey::QueensGambit => "queens-gambit",
        GroupKey::ModernDefense => "modern",
        GroupKey::PircDefense => "pirc",
        GroupKey::KingsIndian => "kings-indian",
        GroupKey::ItalianGame => "italian",
        GroupKey::CaroKann => "caro-kann",
    }
}

/// "1. e4" for ply 1 (White's first move), "1... e5" for ply 2, "2. Nf3" for ply 3 …
pub fn ply_label(ply: usize, san: &str) -> String {
    let number = ply.div_ceil(2);
    if ply % 2 == 1 {
        format!("{number}. {san}")
    } else {
        format!("{number}... {san}")
    }
}

/// What the "Why this move" card shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WhyContent {
    /// Short heading line: "After 1... e5", or "Opening tip" before the first move.
    pub after: String,
    /// Set when the explanation belongs to an EARLIER position than the latest move
    /// (only a prefix of the line is annotated): "Nearest explained position — after 3. Bc4".
    pub nearest_note: Option<String>,
    /// One to three sentences. Never empty (falls back to a generic tip).
    pub explanation: &'static str,
    /// What else to consider / what happens otherwise, when the theory has it.
    pub alternative: Option<&'static str>,
    /// "Learn plays Nc3 here; Nf3 is an alternative." when the move just played is the learner's
    /// own and the Learn repertoire plays another move at that position (Learn wins).
    pub learn_note: Option<String>,
}

/// The Learn note for the latest move of `sans` in family `id` (see [`WhyContent::learn_note`]).
pub fn learn_note(id: Option<&str>, sans: &[String]) -> Option<String> {
    let id = id?;
    let (last, before) = sans.split_last()?;
    // White moves on odd plies. The Learn repertoires are White (queens-gambit) and Black (modern).
    let white_moved = sans.len() % 2 == 1;
    let learner_white = match id {
        "queens-gambit" => true,
        "modern" => false,
        _ => return None,
    };
    if white_moved != learner_white {
        return None;
    }
    let refs: Vec<&str> = before.iter().map(String::as_str).collect();
    let learn = crate::theory::learn_move_at(id, &refs)?;
    (learn != last).then(|| format!("Learn plays {learn} here; {last} is an alternative."))
}

/// Content of the Why card for the SAN moves played so far in family `id`.
pub fn why_content(id: Option<&str>, sans: &[String]) -> WhyContent {
    let after = match sans.last() {
        Some(last) => format!("After {}", ply_label(sans.len(), last)),
        None => "Opening tip".to_string(),
    };
    let refs: Vec<&str> = sans.iter().map(String::as_str).collect();
    if let Some((ann, matched)) = id.and_then(|id| annotate_nearest(id, &refs)) {
        let nearest_note = (matched < sans.len())
            .then(|| format!("Nearest explained position \u{2014} after {}", ply_label(matched, &sans[matched - 1])));
        return WhyContent {
            after,
            nearest_note,
            explanation: ann.explanation,
            alternative: ann.alternative,
            learn_note: learn_note(Some(id.unwrap_or_default()), sans),
        };
    }
    WhyContent {
        after,
        nearest_note: None,
        explanation: generic_tip("opening"),
        alternative: None,
        learn_note: learn_note(id, sans),
    }
}

/// Look of the small badge in front of an advice item: text label plus colours
/// (the label carries the meaning, the colour only reinforces it).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Badge {
    pub label: &'static str,
    pub bg: &'static str,
    pub fg: &'static str,
}

pub fn advice_badge(kind: AdviceKind) -> Badge {
    let (label, bg) = match kind {
        AdviceKind::Trade => ("Trade", "#c9a96e"),
        AdviceKind::KeepClosed => ("Keep closed", "#8fa7c9"),
        AdviceKind::Break => ("Break", "#e08a5c"),
        AdviceKind::Watch => ("Watch", "#e07a72"),
        AdviceKind::Endgame => ("Endgame", "#8bc34a"),
    };
    Badge { label, bg, fg: "#1a0e0a" }
}

/// Viewports narrower than this (portrait phones) start with "Opening ideas" collapsed.
const COMPACT_WIDTH: f64 = 600.0;
/// Viewports shorter than this (landscape phones, short laptops) do too.
const COMPACT_HEIGHT: f64 = 700.0;

/// Whether the "Opening ideas" panel should start collapsed for a viewport of
/// `width` x `height` CSS pixels: too narrow OR too short to spare the room.
pub fn ideas_start_collapsed(width: f64, height: f64) -> bool {
    width < COMPACT_WIDTH || height < COMPACT_HEIGHT
}

/// Current `(innerWidth, innerHeight)`; `None` if unavailable.
#[cfg(target_arch = "wasm32")]
fn viewport_size() -> Option<(f64, f64)> {
    let w = window();
    Some((w.inner_width().ok()?.as_f64()?, w.inner_height().ok()?.as_f64()?))
}

#[cfg(not(target_arch = "wasm32"))]
fn viewport_size() -> Option<(f64, f64)> {
    None
}

fn viewport_collapsed() -> bool {
    viewport_size().map(|(w, h)| ideas_start_collapsed(w, h)).unwrap_or(false)
}

// ── Components ─────────────────────────────────────────────────────────────

const MUTED: &str = "opacity:0.7;";

/// "Why this move" card: explanation for the latest move, optional alternative,
/// and a muted note when the match is only a prefix of the line.
///
/// `content` is re-evaluated whenever the signals it reads change.
#[component]
pub fn WhyCard(content: impl Fn() -> WhyContent + 'static) -> impl IntoView {
    // The closure is not `Send`; keep it in a local StoredValue so the render closure is.
    let content = StoredValue::new_local(content);
    view! {
        <div
            role="region"
            aria-label="Why this move"
            style=format!(
                "border-top:1px solid {BORDER}; padding:0.5rem 0.2rem 0 0.2rem; \
                 width:100%; max-width:min(90vw, 540px); box-sizing:border-box; \
                 color:{TEXT}; text-align:left; \
                 height:14rem; overflow-y:auto;"
            )
        >
            <h2 style=format!("color:{ACCENT}; font-size:0.8rem; margin:0 0 0.3rem 0; letter-spacing:0.06em;")>
                "Why this move"
            </h2>
            {move || {
                let c = content.with_value(|f| f());
                let alt = c.alternative.map(|a| view! {
                    <p style="font-size:0.85rem; line-height:1.5; margin:0.4rem 0 0 0;">
                        <strong>"Alternative: "</strong>{a}
                    </p>
                });
                let learn = c.learn_note.map(|n| view! {
                    <p style="font-size:0.85rem; line-height:1.5; margin:0.4rem 0 0 0;">{n}</p>
                });
                let note = c.nearest_note.map(|n| view! {
                    <p style=format!("font-size:0.75rem; font-style:italic; margin:0.4rem 0 0 0; {MUTED}")>{n}</p>
                });
                view! {
                    <p style=format!("font-size:0.75rem; margin:0 0 0.3rem 0; {MUTED}")>{c.after}</p>
                    <p style="font-size:0.85rem; line-height:1.5; margin:0;">{c.explanation}</p>
                    {alt}
                    {learn}
                    {note}
                }
            }}
        </div>
    }
}

fn bullet_list(items: &'static [&'static str]) -> impl IntoView {
    view! {
        <ul style="margin:0; padding-left:1.1rem; display:flex; flex-direction:column; gap:0.25rem;">
            {items.iter().map(|t| view! { <li>{*t}</li> }).collect_view()}
        </ul>
    }
}

/// Collapsible "Opening ideas" panel for a family. Collapsed by default when the
/// viewport is narrower than 600 px or shorter than 700 px (see
/// [`ideas_start_collapsed`]), open otherwise. Until the user toggles it, it follows
/// resize / orientation changes; after that their choice stays. The body scrolls
/// (max 32vh) so an open panel never pushes the board off a short screen.
#[component]
pub fn OpeningIdeas(
    theory: &'static FamilyTheory,
    /// The "General ideas" checklist for the line so far; re-read when the moves change.
    ideas: impl Fn() -> Vec<Idea> + 'static,
) -> impl IntoView {
    let ideas = StoredValue::new_local(ideas);
    let open = RwSignal::new(!viewport_collapsed());
    let user_toggled = RwSignal::new(false);
    // Orientation changes also fire `resize`. The listener lives on `window`, so it is NOT
    // removed automatically: keep the handle and remove it when this component is
    // disposed. `try_*` is belt and braces: if a resize still lands after disposal, the
    // signals are gone and the closure does nothing instead of panicking.
    let resize_handle = window_event_listener(leptos::ev::resize, move |_| {
        if user_toggled.try_get_untracked() == Some(false) {
            let _ = open.try_set(!viewport_collapsed());
        }
    });
    on_cleanup(move || resize_handle.remove());
    let heading = |t: &'static str| {
        view! { <h3 style=format!("color:{ACCENT}; font-size:0.8rem; margin:0.6rem 0 0.2rem 0;")>{t}</h3> }
    };

    view! {
        <div style=format!(
            "border-top:1px solid {BORDER}; width:100%; \
             max-width:min(90vw, 540px); box-sizing:border-box; color:{TEXT};"
        )>
            <button
                aria-expanded=move || open.get().to_string()
                style=format!(
                    "display:flex; justify-content:space-between; align-items:center; width:100%; \
                     background:transparent; color:{ACCENT}; border:none; padding:0.35rem 0.2rem; \
                     font-family:{FONT}; font-size:0.8rem; letter-spacing:0.08em; \
                     cursor:pointer; min-height:40px; text-align:left; touch-action:manipulation;"
                )
                on:click=move |_| {
                    user_toggled.set(true);
                    open.update(|o| *o = !*o);
                }
            >
                <span>"Opening ideas"</span>
                <span aria-hidden="true">{move || if open.get() { "\u{25BE}" } else { "\u{25B8}" }}</span>
            </button>
            {move || open.get().then(|| view! {
                <div
                    role="region"
                    aria-label="Opening ideas"
                    style="padding:0 0.2rem 0.5rem 0.2rem; font-size:0.85rem; line-height:1.5; \
                           max-height:min(32vh, 16rem); overflow-y:auto; text-align:left;"
                >
                    <GeneralIdeas ideas=Signal::derive(move || ideas.with_value(|f| f())) />
                    {heading("The big idea")}
                    <p style="margin:0;">{theory.big_idea}</p>
                    {heading("Pawn structure")}
                    <p style="margin:0;">{theory.pawn_structure}</p>
                    {heading("Your plans")}
                    {bullet_list(theory.plans_for_player)}
                    {heading("Your opponent's plans")}
                    {bullet_list(theory.plans_for_opponent)}
                    {heading("Common mistakes")}
                    {bullet_list(theory.common_mistakes)}
                    {heading("When to choose it")}
                    <p style="margin:0;">{theory.when_to_choose_it}</p>
                </div>
            })}
        </div>
    }
}

/// The "General ideas" checklist: a text badge (category) and one short sentence per idea.
/// Square corners, the one typeface, no colour-only meaning. Used inside the Opening ideas panel
/// (visible from move 1) and in the end-of-line panel (outside its live region).
#[component]
pub fn GeneralIdeas(#[prop(into)] ideas: Signal<Vec<Idea>>) -> impl IntoView {
    view! {
        <div
            data-testid="general-ideas"
            style=format!("text-align:left; color:{TEXT}; font-size:0.85rem; line-height:1.5; width:100%;")
        >
            <h3 style=format!("color:{ACCENT}; font-size:0.8rem; margin:0.6rem 0 0.3rem 0;")>"General ideas"</h3>
            <ul
                aria-label="General ideas"
                style="list-style:none; margin:0; padding:0; display:flex; flex-direction:column; gap:0.5rem;"
            >
                {move || ideas.get().into_iter().map(|idea| view! {
                    <li
                        data-testid="general-idea"
                        style="display:flex; flex-wrap:wrap; align-items:flex-start; gap:0.25rem 0.5rem;"
                    >
                        <span style=format!(
                            "border:1px solid {ACCENT}; color:{ACCENT}; font-size:0.7rem; font-weight:bold; \
                             padding:0.1rem 0.45rem; white-space:nowrap; letter-spacing:0.04em;"
                        )>
                            {idea.category.label()}
                        </span>
                        <span style="flex:1 1 12rem;">{idea.text}</span>
                    </li>
                }).collect_view()}
            </ul>
        </div>
    }
}

/// Post-book summary: position character and plan summary. Short enough to sit inside
/// the end panel's live region (the advice list is [`AfterBookAdvice`], outside it).
#[component]
pub fn AfterBookSummary(after: &'static AfterBook) -> impl IntoView {
    view! {
        <div style=format!(
            "text-align:left; color:{TEXT}; font-size:0.85rem; line-height:1.5; width:100%; \
             display:flex; flex-direction:column; gap:0.4rem;"
        )>
            <p style="margin:0;"><strong>"Position: "</strong>{after.position_character}</p>
            <p style="margin:0;"><strong>"Plan: "</strong>{after.plan_summary}</p>
        </div>
    }
}

/// Post-book advice list; each item has a text badge (and a colour) for its kind.
#[component]
pub fn AfterBookAdvice(after: &'static AfterBook) -> impl IntoView {
    view! {
        <div style=format!(
            "text-align:left; color:{TEXT}; font-size:0.85rem; line-height:1.5; width:100%;"
        )>
            <ul
                aria-label="Strategic advice"
                style="list-style:none; margin:0; padding:0; display:flex; flex-direction:column; gap:0.5rem;"
            >
                {after.advice.iter().map(|item| {
                    let b = advice_badge(item.kind);
                    view! {
                        <li style="display:flex; flex-wrap:wrap; align-items:flex-start; gap:0.25rem 0.5rem;">
                            <span style=format!(
                                "background:{}; color:{}; font-size:0.7rem; font-weight:bold; \
                                 padding:0.1rem 0.45rem; border-radius:3px; white-space:nowrap; \
                                 letter-spacing:0.04em;",
                                b.bg, b.fg
                            )>
                                {b.label}
                            </span>
                            <span style="flex:1 1 12rem;">{item.text}</span>
                        </li>
                    }
                }).collect_view()}
            </ul>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theory::family_theory;

    fn sans(line: &str) -> Vec<String> {
        line.split_whitespace().map(String::from).collect()
    }

    #[test]
    fn every_group_key_maps_to_a_known_family() {
        for &key in GroupKey::ALL {
            let id = theory_id(key);
            assert!(family_theory(id).is_some(), "{key:?} -> {id}");
        }
        // And the mapping is injective.
        let mut ids: Vec<_> = GroupKey::ALL.iter().map(|&k| theory_id(k)).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), GroupKey::ALL.len());
    }

    #[test]
    fn ideas_collapse_rule() {
        assert!(ideas_start_collapsed(390.0, 844.0)); // portrait phone: narrow
        assert!(ideas_start_collapsed(844.0, 390.0)); // landscape phone: short
        assert!(ideas_start_collapsed(1280.0, 650.0)); // short laptop
        assert!(ideas_start_collapsed(599.0, 900.0));
        assert!(!ideas_start_collapsed(600.0, 700.0));
        assert!(!ideas_start_collapsed(1440.0, 900.0));
    }

    #[test]
    fn ply_labels() {
        assert_eq!(ply_label(1, "e4"), "1. e4");
        assert_eq!(ply_label(2, "e5"), "1... e5");
        assert_eq!(ply_label(3, "Nf3"), "2. Nf3");
        assert_eq!(ply_label(8, "Nf6"), "4... Nf6");
    }

    #[test]
    fn why_content_never_empty_and_notes_prefix_matches() {
        // Before any move: generic tip, no note.
        let c = why_content(Some("queens-gambit"), &[]);
        assert_eq!(c.after, "Opening tip");
        assert!(!c.explanation.is_empty());
        assert!(c.nearest_note.is_none());

        // Unknown family / no family: generic tip.
        let c = why_content(None, &sans("e4 e5"));
        assert_eq!(c.after, "After 1... e5");
        assert_eq!(c.explanation, generic_tip("opening"));
        let c = why_content(Some("nope"), &sans("e4"));
        assert_eq!(c.explanation, generic_tip("opening"));

        // Known annotated line (theory.rs tests pin 1.d4 d5 2.c4 as annotated): an exact
        // match shows the annotation, not the generic tip, and carries no note.
        let line = sans("d4 d5 c4");
        let (ann, matched) = annotate_nearest("queens-gambit", &["d4", "d5", "c4"])
            .expect("queens-gambit annotates 1.d4 d5 2.c4");
        assert_eq!(matched, 3);
        let exact = why_content(Some("queens-gambit"), &line);
        assert_eq!(exact.explanation, ann.explanation);
        assert_ne!(exact.explanation, generic_tip("opening"));
        assert!(exact.nearest_note.is_none());

        // An extra unannotated move falls back to the nearest prefix, with a note.
        let mut longer = line.clone();
        longer.push("a6".into());
        longer.push("h3".into());
        let (ann2, matched2) = annotate_nearest("queens-gambit", &["d4", "d5", "c4", "a6", "h3"])
            .expect("prefix of an annotated line");
        assert_eq!(matched2, 3);
        let c = why_content(Some("queens-gambit"), &longer);
        assert_eq!(c.explanation, ann2.explanation);
        let note = c.nearest_note.expect("prefix match must carry a note");
        assert!(note.starts_with("Nearest explained position"), "{note}");
        assert!(note.contains(&ply_label(matched2, &longer[matched2 - 1])), "{note}");
    }

    #[test]
    fn badges_have_distinct_text_and_colour() {
        let kinds = [
            AdviceKind::Trade,
            AdviceKind::KeepClosed,
            AdviceKind::Break,
            AdviceKind::Watch,
            AdviceKind::Endgame,
        ];
        let badges: Vec<_> = kinds.iter().map(|&k| advice_badge(k)).collect();
        for (i, a) in badges.iter().enumerate() {
            assert!(!a.label.is_empty());
            for b in &badges[i + 1..] {
                assert_ne!(a.label, b.label);
                assert_ne!(a.bg, b.bg);
            }
        }
    }

    #[test]
    fn learn_note_names_the_learn_move_only_for_the_learners_alternatives() {
        // White's learner move after 1.d4 d5 2.c4 e6 is 3.Nc3 in Learn.
        let c = why_content(Some("queens-gambit"), &sans("d4 d5 c4 e6 Nf3"));
        assert_eq!(c.learn_note.as_deref(), Some("Learn plays Nc3 here; Nf3 is an alternative."));
        // The Learn move itself, the opponent's moves and other families give no note.
        assert_eq!(why_content(Some("queens-gambit"), &sans("d4 d5 c4 e6 Nc3")).learn_note, None);
        assert_eq!(why_content(Some("queens-gambit"), &sans("d4 d5 c4 e6")).learn_note, None);
        assert_eq!(why_content(Some("pirc"), &sans("e4 d6 d4 Nf6 Nf3")).learn_note, None);
        // Modern (Black learner): after 1.e4 g6 2.d4 Bg7 3.Nc3, Learn plays ...d6.
        let m = why_content(Some("modern"), &sans("e4 g6 d4 Bg7 Nc3 c6"));
        assert_eq!(m.learn_note.as_deref(), Some("Learn plays d6 here; c6 is an alternative."));
        // Along every Learn line no move of the learner gets a note.
        for color in [shakmaty::Color::White, shakmaty::Color::Black] {
            let id = if color == shakmaty::Color::White { "queens-gambit" } else { "modern" };
            for line in crate::trainer::extract_lines(&crate::repertoire::repertoire_for_color(color)) {
                let moves: Vec<String> = line.nodes.iter().map(|n| n.san.to_string()).collect();
                for end in 1..=moves.len() {
                    assert_eq!(learn_note(Some(id), &moves[..end]), None, "{}", moves[..end].join(" "));
                }
            }
        }
    }
}
