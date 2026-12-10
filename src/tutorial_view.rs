//! # tutorial_view.rs — Guided landing-page tutorial
//!
//! A short, visual tour that starts on the first visit (localStorage key
//! `'simple-chess.tutorial.v1'`) and can be re-opened with the "How it works" button.
//!
//! ```text
//! purpose → openings → request → White card → [drill: move, miss, move, bar, hint] → ready
//! ```
//!
//! ## How it works
//! - `STEPS` is the single table of steps: text, which element to spotlight (a CSS selector
//!   on a `data-tour="…"` attribute), which screen the step lives on, and which `TourEvent`
//!   moves the tour forward. Every text block is at most two short sentences (unit-tested).
//! - `TutorialCtl` (provided as context by `App`) holds the active flag and the current step.
//!   The UI reports what the user did with `TutorialCtl::notify(TourEvent)`; a visible Next
//!   button is always the fallback.
//! - `TutorialOverlay` measures the spotlight element every ~60 ms, dims the rest of the page
//!   with four click-blocking panels around a hole (so the target stays clickable), draws the
//!   glowing ring, the "Tap here" pointer and the instruction card.
//! - The drill steps use a **sandbox** drill (`TrainerDrillScreen { sandbox: true }`): it starts
//!   from `tutorial_seed_progress()` and never writes localStorage, so the tour cannot change
//!   the user's real progress.
//! - The tour never sends an opening request: `setup.rs` answers a request press during the
//!   tour with a preview message instead of calling Formspree.
//!
//! All DOM access is WASM-only (`dom` module); native builds get no-op stubs so the pure
//! logic is unit-tested with `cargo test`.

use gloo_timers::future::TimeoutFuture;
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::trainer::Progress;

// ── Storage ─────────────────────────────────────────────────────────────────

/// localStorage key remembering that the tour was finished or skipped.
pub const TUTORIAL_STORAGE_KEY: &str = "simple-chess.tutorial.v1";

/// Value written under `TUTORIAL_STORAGE_KEY` once the tour was seen.
pub const TUTORIAL_SEEN_VALUE: &str = "seen";

/// Any non-empty stored value means "seen" (so a test or a later version may store `1`).
pub fn is_seen_value(raw: Option<&str>) -> bool {
    raw.map_or(false, |s| !s.trim().is_empty())
}

/// True when the tour was seen. When localStorage is unavailable this also returns true, so the
/// tour never nags a user whose choice could not be remembered. The button still opens it.
pub fn tutorial_seen() -> bool {
    match dom::storage_get(TUTORIAL_STORAGE_KEY) {
        Some(raw) => is_seen_value(raw.as_deref()),
        None => true,
    }
}

/// Remembers that the tour was seen (ignored when storage is unavailable).
pub fn mark_tutorial_seen() {
    dom::storage_set(TUTORIAL_STORAGE_KEY, TUTORIAL_SEEN_VALUE);
}

// ── Step table ──────────────────────────────────────────────────────────────

/// Which app screen a step lives on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    /// The landing page.
    Setup,
    /// The sandbox drill of the White repertoire.
    Drill,
}

/// Something the user did that can move the tour forward.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TourEvent {
    /// A pack card in "Free practice" was tapped.
    PackTapped,
    /// "Continue Drill" was pressed on the White Learn card.
    DrillOpened,
    /// The repertoire move was played in the drill.
    MovePlayed,
    /// A wrong move was played in the drill.
    WrongMove,
    /// The Hint button was pressed in the drill.
    HintUsed,
}

/// One tutorial step. Every text field is at most two short sentences.
#[derive(Debug)]
pub struct StepDef {
    pub id: &'static str,
    /// Heading (a short phrase, not a sentence).
    pub title: &'static str,
    pub body: &'static str,
    /// Optional second block (a "because" or a safety note).
    pub extra: Option<&'static str>,
    pub screen: Screen,
    /// CSS selector of the element(s) to spotlight; several matches are spotlit together.
    pub spot: &'static str,
    /// CSS selector of the first element that gets the big "Tap here" pointer.
    pub pointer: Option<&'static str>,
    /// Text on the pointer badge.
    pub tap_label: &'static str,
    /// This event moves the tour to the next step.
    pub advance_on: Option<TourEvent>,
    /// This event jumps to the step with the given id instead.
    pub jump: Option<(TourEvent, &'static str)>,
    /// The Next button plays the highlighted drill move for the user.
    pub autoplay: bool,
}

/// The whole tour, in order.
pub const STEPS: &[StepDef] = &[
    StepDef {
        id: "purpose",
        title: "Welcome to Simple Chess",
        body: "Learn one opening for White and one for Black. Levels and a progress bar help it stick.",
        extra: None,
        screen: Screen::Setup,
        spot: "[data-tour=\"title\"]",
        pointer: None,
        tap_label: "",
        advance_on: None,
        jump: None,
        autoplay: false,
    },
    StepDef {
        id: "openings",
        title: "Look at the openings",
        body: "These cards are the Free practice openings. Tap any card to pick one.",
        extra: None,
        screen: Screen::Setup,
        spot: "[data-tour=\"packs\"]",
        pointer: Some("[data-tour=\"packs\"] .sc-card"),
        tap_label: "Tap here",
        advance_on: Some(TourEvent::PackTapped),
        jump: None,
        autoplay: false,
    },
    StepDef {
        id: "request",
        title: "Ask for another opening",
        body: "Search here for an opening you want. If it is missing, request it.",
        extra: Some("Nothing is sent during this tour."),
        screen: Screen::Setup,
        spot: "[data-tour=\"request\"]",
        pointer: Some("[data-tour=\"request\"] input"),
        tap_label: "Type here",
        advance_on: None,
        jump: None,
        autoplay: false,
    },
    StepDef {
        id: "white",
        title: "Play as White",
        body: "Tap Continue Drill on this White card. You will play two moves.",
        extra: None,
        screen: Screen::Setup,
        spot: "[data-tour=\"learn-white\"]",
        pointer: Some("[data-tour=\"white-drill\"]"),
        tap_label: "Tap here",
        advance_on: Some(TourEvent::DrillOpened),
        jump: None,
        autoplay: false,
    },
    StepDef {
        id: "move1",
        title: "Make your first move",
        body: "Tap the glowing pawn. Then tap the glowing square.",
        extra: Some("Because d4 claims the centre. It also frees your bishop."),
        screen: Screen::Drill,
        spot: "[data-tour=\"next-from\"], [data-tour=\"next-to\"]",
        pointer: Some("[data-tour=\"next-from\"]"),
        tap_label: "Tap here",
        advance_on: Some(TourEvent::MovePlayed),
        jump: None,
        autoplay: true,
    },
    StepDef {
        id: "miss",
        title: "Now make a mistake",
        body: "Move any other piece on purpose. The right move shows at once.",
        extra: Some("A miss earns no credit for that move."),
        screen: Screen::Drill,
        spot: "[data-tour=\"board\"]",
        pointer: None,
        tap_label: "",
        advance_on: Some(TourEvent::WrongMove),
        jump: Some((TourEvent::MovePlayed, "bar")),
        autoplay: false,
    },
    StepDef {
        id: "move2",
        title: "Play the glowing move",
        body: "Now play the move that glows. Take your time.",
        extra: Some("Because c4 attacks the d5 pawn. It starts the Queen's Gambit."),
        screen: Screen::Drill,
        spot: "[data-tour=\"next-from\"], [data-tour=\"next-to\"]",
        pointer: Some("[data-tour=\"next-from\"]"),
        tap_label: "Tap here",
        advance_on: Some(TourEvent::MovePlayed),
        jump: None,
        autoplay: true,
    },
    StepDef {
        id: "bar",
        title: "Watch the bar",
        body: "Each clean move fills the bar. Three in a row masters a move.",
        extra: Some("At 90% the next level unlocks. Nothing here is saved."),
        screen: Screen::Drill,
        spot: "[data-tour=\"level-bar\"]",
        pointer: None,
        tap_label: "",
        advance_on: None,
        jump: None,
        autoplay: false,
    },
    StepDef {
        id: "hint",
        title: "Use a hint",
        body: "Press Hint to see the move. That move goes back to zero.",
        extra: Some("So try first, and hint last."),
        screen: Screen::Drill,
        spot: "[data-tour=\"hint-btn\"]",
        pointer: Some("[data-tour=\"hint-btn\"]"),
        tap_label: "Tap here",
        advance_on: None,
        jump: None,
        autoplay: false,
    },
    StepDef {
        id: "done",
        title: "You are ready",
        body: "Tap Continue Drill to practise for real. Your progress saves from now on.",
        extra: None,
        screen: Screen::Setup,
        spot: "[data-tour=\"learn-white\"]",
        pointer: Some("[data-tour=\"white-drill\"]"),
        tap_label: "Tap here",
        advance_on: Some(TourEvent::DrillOpened),
        jump: None,
        autoplay: false,
    },
];

/// Shown above the sandbox drill board. Two short sentences.
pub const SANDBOX_NOTE: &str =
    "Practice mode: nothing here is saved. Pretend you have practised these moves before.";

/// Text of the overlay buttons and the re-open button.
pub const HOW_IT_WORKS_LABEL: &str = "❓ How it works";
pub const NEXT_LABEL: &str = "Next ▶";
pub const BACK_LABEL: &str = "◀ Back";
pub const SKIP_LABEL: &str = "Skip tour";
pub const DONE_LABEL: &str = "Done ✓";

/// Request status text shown instead of sending anything while the tour is open.
pub const REQUEST_PREVIEW_NOTE: &str = "Tour preview: nothing was sent. Close the tour to ask for real.";

/// Index of the step with `id`.
pub fn step_index(id: &str) -> Option<usize> {
    STEPS.iter().position(|s| s.id == id)
}

/// Where Back goes from step `idx`. Drill steps cannot be rewound (the board would no longer
/// match the text), so leaving or re-entering the drill goes back to the White card step.
pub fn back_target(idx: usize) -> Option<usize> {
    if idx == 0 {
        return None;
    }
    let prev = idx - 1;
    // Drill -> drill, and the final step -> the last drill step: back to the White card.
    if STEPS[prev].screen == Screen::Drill {
        return step_index("white");
    }
    Some(prev)
}

/// Progress of the sandbox drill: the player has practised three White moves before, so the
/// bar visibly rises on the first two clean moves and drops when the hint resets the third.
///
/// Node ids come from `repertoire.rs` (a unit test checks that they exist in Level 1).
pub fn tutorial_seed_progress() -> Progress {
    let mut p = Progress::default();
    for (id, streak) in [("w:d4", 2), ("w:d4_d5_c4", 2), ("w:d4_d5_c4_e6_Nc3", 3)] {
        p.nodes.entry(id.to_string()).or_default().streak = streak;
    }
    p
}

// ── Text rules ──────────────────────────────────────────────────────────────

/// Number of sentences in `text` (ends with `.`, `!` or `?`).
pub fn sentence_count(text: &str) -> usize {
    sentences(text).len()
}

/// Word count of the longest sentence in `text`.
pub fn longest_sentence_words(text: &str) -> usize {
    sentences(text).iter().map(|s| s.split_whitespace().count()).max().unwrap_or(0)
}

fn sentences(text: &str) -> Vec<&str> {
    text.split(|c| c == '.' || c == '!' || c == '?')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect()
}

// ── Geometry (pure) ─────────────────────────────────────────────────────────

/// A rectangle in viewport (CSS pixel) coordinates.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// What the overlay last measured.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Geom {
    spot: Option<Rect>,
    pointer: Option<Rect>,
    vw: f64,
    vh: f64,
}

/// Room around the spotlit element for the ring.
const RING_PAD: f64 = 6.0;

/// The spotlit rectangle grown by `RING_PAD`, kept inside the viewport.
pub fn ring_rect(spot: Rect, vw: f64, vh: f64) -> Rect {
    let x0 = (spot.x - RING_PAD).max(0.0);
    let y0 = (spot.y - RING_PAD).max(0.0);
    let x1 = (spot.x + spot.w + RING_PAD).min(vw);
    let y1 = (spot.y + spot.h + RING_PAD).min(vh);
    Rect { x: x0, y: y0, w: (x1 - x0).max(0.0), h: (y1 - y0).max(0.0) }
}

/// The dimming panels: one full-screen panel without a spotlight, else four panels (top,
/// bottom, left, right) around a hole, so the spotlit element stays clickable while the rest of
/// the page is dimmed and blocked.
pub fn backdrop_rects(spot: Option<Rect>, vw: f64, vh: f64) -> Vec<Rect> {
    let Some(s) = spot else {
        return vec![Rect { x: 0.0, y: 0.0, w: vw, h: vh }];
    };
    let hole = ring_rect(s, vw, vh);
    let (x1, y1) = (hole.x + hole.w, hole.y + hole.h);
    vec![
        Rect { x: 0.0, y: 0.0, w: vw, h: hole.y },
        Rect { x: 0.0, y: y1, w: vw, h: (vh - y1).max(0.0) },
        Rect { x: 0.0, y: hole.y, w: hole.x, h: hole.h },
        Rect { x: x1, y: hole.y, w: (vw - x1).max(0.0), h: hole.h },
    ]
}

/// The instruction card sits at the top when the spotlight is in the lower part of the screen,
/// otherwise at the bottom (thumb reach on a phone), so it rarely covers the target.
pub fn card_at_top(spot: Option<Rect>, vh: f64) -> bool {
    spot.map_or(false, |s| s.y + s.h / 2.0 > vh * 0.55)
}

/// Where the "Tap here" badge goes: `(centre x, top y, below_target)`. It sits above the target
/// (arrow down) unless the target is near the top of the screen (then below, arrow up).
pub fn pointer_pos(target: Rect, vw: f64, vh: f64) -> (f64, f64, bool) {
    let x = (target.x + target.w / 2.0).clamp(70.0, (vw - 70.0).max(70.0));
    if target.y < 80.0 {
        let y = (target.y + target.h + 10.0).min((vh - 60.0).max(0.0));
        (x, y, true)
    } else {
        (x, (target.y - 56.0).max(8.0), false)
    }
}

// ── Shared state ────────────────────────────────────────────────────────────

/// The tour's shared state, provided as context by `App`. Copy: it only holds signals.
#[derive(Clone, Copy)]
pub struct TutorialCtl {
    pub active: RwSignal<bool>,
    pub step: RwSignal<usize>,
    /// Incremented by Next on an autoplay step; the sandbox drill then plays the move.
    pub autoplay: RwSignal<u32>,
    /// True while `App` shows the sandbox drill that belongs to the tour.
    pub sandbox_drill: RwSignal<bool>,
    /// True while an autoplay move or reply is animating/pending, to disable Next and debounce.
    pub busy: RwSignal<bool>,
}

impl TutorialCtl {
    pub fn new() -> Self {
        Self {
            active: RwSignal::new(false),
            step: RwSignal::new(0),
            autoplay: RwSignal::new(0),
            sandbox_drill: RwSignal::new(false),
            busy: RwSignal::new(false),
        }
    }

    pub fn is_active(&self) -> bool {
        self.active.get_untracked()
    }

    pub fn current(&self) -> &'static StepDef {
        &STEPS[self.step.get_untracked().min(STEPS.len() - 1)]
    }

    /// Opens the tour at the first step.
    pub fn start(&self) {
        self.step.set(0);
        self.busy.set(false);
        self.active.set(true);
    }

    /// Closes the tour (finished or skipped) and remembers it.
    pub fn finish(&self) {
        mark_tutorial_seen();
        self.busy.set(false);
        self.active.set(false);
    }

    /// Moves to the next step, or closes the tour after the last one.
    pub fn advance(&self) {
        let next = self.step.get_untracked() + 1;
        if next >= STEPS.len() {
            self.finish();
        } else {
            self.step.set(next);
        }
    }

    /// The Next button. On an autoplay step it plays the highlighted drill move instead; the
    /// drill then reports `MovePlayed`, which advances the tour.
    pub fn next(&self) {
        if !self.is_active() || self.busy.get_untracked() {
            return;
        }
        if self.current().autoplay {
            self.busy.set(true);
            self.autoplay.update(|n| *n += 1);
        } else {
            self.advance();
        }
    }

    pub fn back(&self) {
        if self.busy.get_untracked() {
            return;
        }
        if let Some(t) = back_target(self.step.get_untracked()) {
            self.step.set(t);
        }
    }

    /// The app reports what the user did; the current step decides whether that moves on.
    pub fn notify(&self, event: TourEvent) {
        if !self.is_active() {
            return;
        }
        let step = self.current();
        if step.advance_on == Some(event) {
            self.advance();
        } else if let Some((e, id)) = step.jump {
            if e == event {
                if let Some(i) = step_index(id) {
                    self.step.set(i);
                }
            }
        }
    }
}

impl Default for TutorialCtl {
    fn default() -> Self {
        Self::new()
    }
}

// ── Overlay component ───────────────────────────────────────────────────────

/// Focus rings, the glow and the reduced-motion fallback. Colours repeat the retro palette.
const TOUR_CSS: &str = "\
.sc-tour-dim{position:fixed;background:rgba(10,5,3,0.74);z-index:1000;pointer-events:auto;}\
.sc-tour-ring{position:fixed;z-index:1001;pointer-events:none;box-sizing:border-box;\
border:4px solid #ffd36b;border-radius:10px;animation:sc-tour-glow 1.3s ease-in-out infinite;}\
@keyframes sc-tour-glow{\
0%,100%{box-shadow:0 0 6px 2px rgba(255,211,107,0.55),inset 0 0 8px 1px rgba(255,211,107,0.35);}\
50%{box-shadow:0 0 28px 12px rgba(255,211,107,0.95),inset 0 0 18px 4px rgba(255,211,107,0.6);}}\
.sc-tour-pointer{position:fixed;z-index:1002;pointer-events:none;transform:translateX(-50%);\
background:#ffd36b;color:#1a0e0a;font-weight:bold;font-size:1.2rem;padding:0.45rem 1rem;\
border-radius:999px;border:3px solid #1a0e0a;box-shadow:0 2px 12px rgba(0,0,0,0.7);\
white-space:nowrap;font-family:'Courier New',monospace;animation:sc-tour-bob 0.9s ease-in-out infinite;}\
@keyframes sc-tour-bob{0%,100%{margin-top:0;}50%{margin-top:-9px;}}\
.sc-tour-card{position:fixed;left:50%;transform:translateX(-50%);z-index:1003;\
width:min(94vw,34rem);box-sizing:border-box;max-height:48vh;overflow-y:auto;background:#2a1a12;\
color:#f0d9b5;border:3px solid #ffd36b;border-radius:12px;padding:0.8rem 1rem;\
box-shadow:0 6px 24px rgba(0,0,0,0.75);font-family:'Courier New',monospace;}\
.sc-tour-card h2{margin:0 0 0.3rem 0;color:#ffd36b;font-size:1.25rem;}\
.sc-tour-card p{margin:0 0 0.35rem 0;font-size:1.05rem;line-height:1.4;}\
.sc-tour-card p.sc-tour-extra{color:#c9a96e;font-size:0.95rem;}\
.sc-tour-card p.sc-tour-count{color:#b3a08a;font-size:0.8rem;margin:0;}\
.sc-tour-btn{min-height:48px;min-width:48px;padding:0.5rem 1.1rem;font-family:'Courier New',monospace;\
font-size:1rem;font-weight:bold;border-radius:8px;cursor:pointer;border:2px solid #c9a96e;\
background:#6b3a2a;color:#f0d9b5;}\
.sc-tour-btn.sc-tour-primary{background:#ffd36b;color:#1a0e0a;border-color:#ffd36b;font-size:1.15rem;\
padding:0.5rem 1.6rem;flex:1;}\
.sc-tour-btn.sc-tour-link{background:transparent;border-color:transparent;color:#b3a08a;\
text-decoration:underline;}\
.sc-tour-btn:focus-visible{outline:4px solid #ffffff;outline-offset:2px;}\
.sc-tour-dot{display:inline-block;width:12px;height:12px;border-radius:50%;\
border:2px solid #c9a96e;box-sizing:border-box;}\
.sc-tour-dot[data-on=\"true\"]{background:#ffd36b;border-color:#ffd36b;}\
.sc-howto{min-height:48px;padding:0.5rem 1.4rem;font-family:'Courier New',monospace;font-size:1.05rem;\
font-weight:bold;border-radius:999px;cursor:pointer;background:#ffd36b;color:#1a0e0a;\
border:3px solid #c9a96e;}\
.sc-howto:focus-visible{outline:4px solid #f0d9b5;outline-offset:3px;}\
@media (prefers-reduced-motion:reduce){\
.sc-tour-ring{animation:none;box-shadow:none;outline:6px solid #ffd36b;outline-offset:2px;}\
.sc-tour-pointer{animation:none;}}";

fn px(v: f64) -> String {
    format!("{:.1}px", v)
}

fn rect_style(r: Rect) -> String {
    format!("left:{};top:{};width:{};height:{};", px(r.x), px(r.y), px(r.w), px(r.h))
}

/// The dim panels, ring, pointer and instruction card. Mount once, next to the phase switch.
#[component]
pub fn TutorialOverlay(ctl: TutorialCtl) -> impl IntoView {
    let geom = RwSignal::new(Geom::default());
    let next_ref = NodeRef::<html::Button>::new();

    // Measure the spotlight (it moves with layout, scrolling and data loading).
    // Started when the tour opens, parked completely when the tour closes.
    Effect::new(move |_| {
        let active = ctl.active.get();
        if active {
            spawn_local(async move {
                let mut scrolled_for: Option<usize> = None;
                while ctl.active.try_get_untracked() == Some(true) {
                    let idx = ctl.step.get_untracked().min(STEPS.len() - 1);
                    let step = &STEPS[idx];
                    let (vw, vh) = dom::viewport();
                    let spot = dom::union(step.spot);
                    if scrolled_for != Some(idx) && spot.is_some() {
                        dom::scroll_into_view(step.spot, spot.map_or(false, |s| s.h > vh * 0.7));
                        scrolled_for = Some(idx);
                    }
                    let pointer = step.pointer.and_then(dom::first);
                    let g = Geom { spot, pointer, vw, vh };
                    if geom.try_get_untracked() != Some(g) {
                        let _ = geom.try_set(g);
                    }
                    TimeoutFuture::new(60).await;
                }
            });
        }
    });

    // Escape skips the tour; Tab / Shift-Tab cycle focus within the tour card only (its buttons).
    // Keyboard users cannot Tab to the highlighted target: the Next button covers every step.
    #[cfg(target_arch = "wasm32")]
    let esc = window_event_listener(leptos::ev::keydown, move |ev: web_sys::KeyboardEvent| {
        if ctl.active.try_get_untracked() != Some(true) {
            return;
        }
        let key = ev.key();
        if key == "Escape" {
            ctl.finish();
        } else if key == "Tab" {
            dom::handle_tab_key(&ev);
        }
    });
    #[cfg(not(target_arch = "wasm32"))]
    let esc = window_event_listener(leptos::ev::keydown, move |ev| {
        if ev.key() == "Escape" && ctl.active.try_get_untracked() == Some(true) {
            ctl.finish();
        }
    });
    on_cleanup(move || esc.remove());

    // Focus: the Next button on every step; "How it works" when the tour closes.
    Effect::new(move |prev: Option<bool>| {
        let active = ctl.active.get();
        let _step = ctl.step.get();
        if active {
            spawn_local(async move {
                TimeoutFuture::new(30).await;
                if let Some(b) = next_ref.get_untracked() {
                    let _ = b.focus();
                }
            });
        } else if prev == Some(true) {
            spawn_local(async {
                TimeoutFuture::new(60).await;
                dom::focus("[data-tour=\"how-it-works\"]");
            });
        }
        active
    });

    view! {
        <style>{TOUR_CSS}</style>
        {move || ctl.active.get().then(|| view! {
            <div class="sc-tour-root">
                {move || {
                    let g = geom.get();
                    backdrop_rects(g.spot, g.vw, g.vh)
                        .into_iter()
                        .map(|r| view! { <div class="sc-tour-dim" style=rect_style(r) /> })
                        .collect_view()
                }}
                {move || {
                    let g = geom.get();
                    g.spot.map(|s| view! {
                        <div
                            class="sc-tour-ring"
                            data-tour-ring=STEPS[ctl.step.get().min(STEPS.len() - 1)].id
                            style=rect_style(ring_rect(s, g.vw, g.vh))
                        />
                    })
                }}
                {move || {
                    let g = geom.get();
                    let label = STEPS[ctl.step.get().min(STEPS.len() - 1)].tap_label;
                    g.pointer.map(|p| {
                        let (x, y, below) = pointer_pos(p, g.vw, g.vh);
                        view! {
                            <div
                                class="sc-tour-pointer"
                                aria-hidden="true"
                                style=format!("left:{};top:{};", px(x), px(y))
                            >
                                {format!("{} {}", if below { "👆" } else { "👇" }, label)}
                            </div>
                        }
                    })
                }}
                {move || {
                    let idx = ctl.step.get().min(STEPS.len() - 1);
                    let step = &STEPS[idx];
                    let last = idx + 1 == STEPS.len();
                    let g = geom.get();
                    let place = if card_at_top(g.spot, g.vh) {
                        "top:max(0.6rem, env(safe-area-inset-top));"
                    } else {
                        "bottom:max(0.6rem, env(safe-area-inset-bottom));"
                    };
                    view! {
                        <div
                            class="sc-tour-card"
                            role="dialog"
                            aria-modal="true"
                            aria-labelledby="sc-tour-title"
                            aria-describedby="sc-tour-body"
                            data-tour-step=step.id
                            data-tour-spot=step.spot
                            style=place
                        >
                            <div aria-live="polite">
                                <h2 id="sc-tour-title">{step.title}</h2>
                                <p id="sc-tour-body">{step.body}</p>
                                {step.extra.map(|e| view! { <p class="sc-tour-extra">{e}</p> })}
                            </div>
                            <div
                                role="group"
                                aria-label=format!("Step {} of {}", idx + 1, STEPS.len())
                                style="display:flex;align-items:center;gap:0.35rem;margin:0.4rem 0 0.6rem 0;"
                            >
                                {(0..STEPS.len()).map(|i| view! {
                                    <span class="sc-tour-dot" aria-hidden="true"
                                          data-on=if i == idx { "true" } else { "false" } />
                                }).collect_view()}
                                <p class="sc-tour-count" style="margin-left:0.4rem;">
                                    {format!("Step {} of {}", idx + 1, STEPS.len())}
                                </p>
                            </div>
                            <div style="display:flex;flex-wrap:wrap;gap:0.5rem;align-items:center;">
                                <button
                                    type="button"
                                    class="sc-tour-btn"
                                    aria-label="Back"
                                    disabled=move || back_target(idx).is_none() || ctl.busy.get()
                                    style=move || if back_target(idx).is_none() || ctl.busy.get() { "opacity:0.45;" } else { "" }
                                    on:click=move |_| ctl.back()
                                >
                                    {BACK_LABEL}
                                </button>
                                <button
                                    type="button"
                                    node_ref=next_ref
                                    class="sc-tour-btn sc-tour-primary"
                                    aria-label=if last { "Done" } else { "Next" }
                                    disabled=move || ctl.busy.get()
                                    style=move || if ctl.busy.get() { "opacity:0.6;cursor:wait;" } else { "" }
                                    on:click=move |_| if last { ctl.finish() } else { ctl.next() }
                                >
                                    {if last { DONE_LABEL } else { NEXT_LABEL }}
                                </button>
                                <button
                                    type="button"
                                    class="sc-tour-btn sc-tour-link"
                                    aria-label="Skip tour"
                                    on:click=move |_| ctl.finish()
                                >
                                    {SKIP_LABEL}
                                </button>
                            </div>
                        </div>
                    }
                }}
            </div>
        })}
    }
}

// ── Browser access (WASM only; native builds get no-op stubs) ───────────────

#[cfg(target_arch = "wasm32")]
mod dom {
    use super::Rect;
    use wasm_bindgen::JsCast;

    fn elements(selector: &str) -> Vec<web_sys::Element> {
        let Some(doc) = web_sys::window().and_then(|w| w.document()) else { return Vec::new() };
        let Ok(list) = doc.query_selector_all(selector) else { return Vec::new() };
        (0..list.length())
            .filter_map(|i| list.item(i))
            .filter_map(|n| n.dyn_into::<web_sys::Element>().ok())
            .collect()
    }

    fn rect_of(el: &web_sys::Element) -> Option<Rect> {
        let r = el.get_bounding_client_rect();
        (r.width() > 0.0 && r.height() > 0.0)
            .then(|| Rect { x: r.x(), y: r.y(), w: r.width(), h: r.height() })
    }

    pub fn viewport() -> (f64, f64) {
        let Some(w) = web_sys::window() else { return (0.0, 0.0) };
        (
            w.inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(0.0),
            w.inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(0.0),
        )
    }

    /// Bounding box of all visible elements matching `selector`.
    pub fn union(selector: &str) -> Option<Rect> {
        elements(selector).iter().filter_map(rect_of).reduce(|a, b| {
            let x0 = a.x.min(b.x);
            let y0 = a.y.min(b.y);
            let x1 = (a.x + a.w).max(b.x + b.w);
            let y1 = (a.y + a.h).max(b.y + b.h);
            Rect { x: x0, y: y0, w: x1 - x0, h: y1 - y0 }
        })
    }

    /// Box of the first visible element matching `selector`.
    pub fn first(selector: &str) -> Option<Rect> {
        elements(selector).iter().find_map(rect_of)
    }

    /// Scrolls the first match into view (instant, so reduced-motion users get no animation).
    pub fn scroll_into_view(selector: &str, tall: bool) {
        if let Some(el) = elements(selector).first() {
            let opts = web_sys::ScrollIntoViewOptions::new();
            opts.set_block(if tall {
                web_sys::ScrollLogicalPosition::Start
            } else {
                web_sys::ScrollLogicalPosition::Center
            });
            opts.set_behavior(web_sys::ScrollBehavior::Instant);
            el.scroll_into_view_with_scroll_into_view_options(&opts);
        }
    }

    pub fn focus(selector: &str) {
        if let Some(el) = elements(selector).first() {
            if let Some(h) = el.dyn_ref::<web_sys::HtmlElement>() {
                let _ = h.focus();
            }
        }
    }

    /// Traps Tab and Shift+Tab focus cycling strictly within the tour card dialog.
    pub fn handle_tab_key(ev: &web_sys::KeyboardEvent) {
        let Some(doc) = web_sys::window().and_then(|w| w.document()) else { return };
        let mut focusables: Vec<web_sys::HtmlElement> = Vec::new();

        if let Ok(list) = doc.query_selector_all(".sc-tour-card button:not([disabled]), .sc-tour-card [tabindex='0']") {
            for i in 0..list.length() {
                if let Some(el) = list.item(i).and_then(|n| n.dyn_into::<web_sys::HtmlElement>().ok()) {
                    focusables.push(el);
                }
            }
        }

        if focusables.is_empty() {
            return;
        }

        let active_el = doc.active_element().and_then(|n| n.dyn_into::<web_sys::HtmlElement>().ok());
        let current_pos = active_el.as_ref().and_then(|cur| focusables.iter().position(|f| f == cur));
        let shift = ev.shift_key();

        match current_pos {
            None => {
                ev.prevent_default();
                if shift {
                    let _ = focusables.last().unwrap().focus();
                } else {
                    let _ = focusables.first().unwrap().focus();
                }
            }
            Some(pos) => {
                if shift && pos == 0 {
                    ev.prevent_default();
                    let _ = focusables.last().unwrap().focus();
                } else if !shift && pos + 1 == focusables.len() {
                    ev.prevent_default();
                    let _ = focusables.first().unwrap().focus();
                }
            }
        }
    }

    /// `None` when localStorage is unavailable; `Some(None)` when the key is not set.
    pub fn storage_get(key: &str) -> Option<Option<String>> {
        let storage = web_sys::window()?.local_storage().ok()??;
        storage.get_item(key).ok()
    }

    pub fn storage_set(key: &str, value: &str) {
        if let Some(Ok(Some(storage))) = web_sys::window().map(|w| w.local_storage()) {
            let _ = storage.set_item(key, value);
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod dom {
    use super::Rect;

    pub fn viewport() -> (f64, f64) {
        (0.0, 0.0)
    }
    pub fn union(_selector: &str) -> Option<Rect> {
        None
    }
    pub fn first(_selector: &str) -> Option<Rect> {
        None
    }
    pub fn scroll_into_view(_selector: &str, _tall: bool) {}
    pub fn focus(_selector: &str) {}
    pub fn storage_get(_key: &str) -> Option<Option<String>> {
        None
    }
    pub fn storage_set(_key: &str, _value: &str) {}
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repertoire::repertoire_for_color;
    use crate::trainer::{levels_for_color, Attempt};
    use shakmaty::Color;

    fn text_blocks(s: &StepDef) -> Vec<&'static str> {
        let mut v = vec![s.body];
        v.extend(s.extra);
        v
    }

    #[test]
    fn test_sentence_counter() {
        assert_eq!(sentence_count("One. Two."), 2);
        assert_eq!(sentence_count("One short sentence"), 1);
        assert_eq!(sentence_count("A! B? C."), 3);
        assert_eq!(sentence_count(""), 0);
        assert_eq!(longest_sentence_words("Tap here now. Go."), 3);
    }

    /// The owner's rule: every text block on the page is at most two short sentences.
    #[test]
    fn test_every_text_block_is_at_most_two_short_sentences() {
        for s in STEPS {
            for t in text_blocks(s) {
                assert!(sentence_count(t) >= 1, "{}: empty text", s.id);
                assert!(sentence_count(t) <= 2, "{}: more than two sentences: {t}", s.id);
                assert!(longest_sentence_words(t) <= 12, "{}: sentence too long: {t}", s.id);
            }
            // The heading is a short phrase, not a sentence.
            assert_eq!(sentence_count(s.title), 1, "{}", s.id);
            assert!(!s.title.contains(['.', '!', '?']), "{}: heading with punctuation", s.id);
            assert!(s.title.split_whitespace().count() <= 5, "{}: heading too long", s.id);
        }
        for t in [SANDBOX_NOTE, REQUEST_PREVIEW_NOTE] {
            assert!(sentence_count(t) <= 2 && longest_sentence_words(t) <= 12, "{t}");
        }
    }

    #[test]
    fn test_step_table_is_consistent() {
        assert!(STEPS.len() >= 8);
        let mut ids: Vec<_> = STEPS.iter().map(|s| s.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), STEPS.len(), "step ids must be unique");

        assert_eq!(STEPS[0].screen, Screen::Setup, "the tour starts on the landing page");
        assert_eq!(STEPS[STEPS.len() - 1].screen, Screen::Setup, "and ends there");
        for s in STEPS {
            assert!(s.spot.contains("data-tour"), "{}: every step highlights a data-tour element", s.id);
            assert_eq!(s.pointer.is_some(), !s.tap_label.is_empty(), "{}: pointer needs a label", s.id);
            if let Some((_, id)) = s.jump {
                assert!(step_index(id).is_some(), "{}: unknown jump target {id}", s.id);
            }
        }
        // The five topics the owner asked for appear in order.
        let order: Vec<_> = ["purpose", "openings", "request", "white", "move1", "bar"]
            .iter()
            .map(|id| step_index(id).unwrap_or_else(|| panic!("missing step {id}")))
            .collect();
        assert!(order.windows(2).all(|w| w[0] < w[1]));
    }

    #[test]
    fn test_drill_steps_form_one_block_between_setup_steps() {
        let first = STEPS.iter().position(|s| s.screen == Screen::Drill).unwrap();
        let last = STEPS.iter().rposition(|s| s.screen == Screen::Drill).unwrap();
        assert!(STEPS[first..=last].iter().all(|s| s.screen == Screen::Drill));
        assert_eq!(STEPS[first - 1].id, "white", "the White card step opens the drill");
        assert_eq!(STEPS[first - 1].advance_on, Some(TourEvent::DrillOpened));
    }

    #[test]
    fn test_autoplay_only_on_move_steps() {
        for s in STEPS {
            if s.autoplay {
                assert_eq!(s.advance_on, Some(TourEvent::MovePlayed), "{}", s.id);
                assert_eq!(s.screen, Screen::Drill);
            }
        }
    }

    #[test]
    fn test_back_never_rewinds_into_the_middle_of_the_drill() {
        assert_eq!(back_target(0), None);
        let white = step_index("white").unwrap();
        // From setup steps Back is the previous step.
        assert_eq!(back_target(1), Some(0));
        assert_eq!(back_target(white), Some(white - 1));
        // The first drill step goes back to the White card.
        assert_eq!(back_target(white + 1), Some(white));
        // Later drill steps and the final step return to the White card, not to a half-played board.
        for i in white + 2..STEPS.len() {
            assert_eq!(back_target(i), Some(white), "step {}", STEPS[i].id);
        }
    }

    #[test]
    fn test_back_target_screen_invariants_and_no_sandbox_trap() {
        // Every back_target from a drill step or the done step points to a Setup screen step.
        for (i, step) in STEPS.iter().enumerate() {
            if let Some(tgt) = back_target(i) {
                assert!(tgt < i, "back must strictly decrease step index");
                if step.screen == Screen::Drill || step.id == "done" {
                    assert_eq!(
                        STEPS[tgt].screen,
                        Screen::Setup,
                        "back from drill/done step {} must lead to Setup screen",
                        step.id
                    );
                }
            }
        }
    }

    #[test]
    fn test_storage_key_and_seen_values() {
        assert_eq!(TUTORIAL_STORAGE_KEY, "simple-chess.tutorial.v1");
        assert!(!is_seen_value(None));
        assert!(!is_seen_value(Some("")));
        assert!(!is_seen_value(Some("  ")));
        assert!(is_seen_value(Some("1")));
        assert!(is_seen_value(Some(TUTORIAL_SEEN_VALUE)));
        // The value the app writes is read back as seen.
        assert!(is_seen_value(Some(TUTORIAL_SEEN_VALUE)));
        // Native builds have no localStorage: the tour must not nag then.
        assert!(tutorial_seen());
    }

    /// The seed ids exist, sit in Level 1, and make the bar rise on a clean move.
    #[test]
    fn test_seed_progress_matches_the_repertoire_and_moves_the_bar() {
        let levels = levels_for_color(Color::White);
        let seed = tutorial_seed_progress();
        for id in seed.nodes.keys() {
            assert!(levels[0].node_ids.contains(id), "{id} must be a Level 1 node");
        }
        let rep = repertoire_for_color(Color::White);
        let ids = rep.player_node_ids();
        for id in seed.nodes.keys() {
            assert!(ids.contains(id), "{id} must exist in the repertoire");
        }
        let before = levels[0].percentage(&seed);
        let mut p = seed.clone();
        Attempt::default().correct(&mut p, "w:d4");
        assert!(levels[0].percentage(&p) > before, "a clean d4 raises the bar");
        Attempt::default().correct(&mut p, "w:d4_d5_c4");
        let after_two = levels[0].percentage(&p);
        // The hint on the third move resets it, so the bar drops again.
        let mut a = Attempt::default();
        a.hint(&mut p, "w:d4_d5_c4_e6_Nc3");
        assert!(levels[0].percentage(&p) < after_two);
        // The tour never reaches the 90% unlock by itself.
        assert!(after_two < 90);
    }

    #[test]
    fn test_guided_first_moves_are_d4_then_c4() {
        let rep = repertoire_for_color(Color::White);
        let first = crate::trainer::expected_player_node(&rep, None).unwrap();
        assert_eq!(first.san, "d4");
        assert!(STEPS[step_index("move1").unwrap()].extra.unwrap().contains("d4"));
        assert!(STEPS[step_index("move2").unwrap()].extra.unwrap().contains("c4"));
    }

    #[test]
    fn test_backdrop_leaves_a_hole_around_the_target() {
        let spot = Rect { x: 100.0, y: 200.0, w: 80.0, h: 60.0 };
        let panels = backdrop_rects(Some(spot), 400.0, 800.0);
        assert_eq!(panels.len(), 4);
        let area: f64 = panels.iter().map(|r| r.w * r.h).sum();
        let hole = ring_rect(spot, 400.0, 800.0);
        assert!((area - (400.0 * 800.0 - hole.w * hole.h)).abs() < 0.01);
        // No panel covers the middle of the target.
        let (cx, cy) = (spot.x + spot.w / 2.0, spot.y + spot.h / 2.0);
        assert!(panels.iter().all(|r| !(cx >= r.x && cx < r.x + r.w && cy >= r.y && cy < r.y + r.h)));
        // Without a target the whole screen is dimmed.
        assert_eq!(backdrop_rects(None, 400.0, 800.0).len(), 1);
    }

    #[test]
    fn test_ring_stays_inside_the_viewport() {
        let r = ring_rect(Rect { x: -20.0, y: 10.0, w: 1000.0, h: 5000.0 }, 400.0, 800.0);
        assert!(r.x >= 0.0 && r.y >= 0.0 && r.x + r.w <= 400.0 && r.y + r.h <= 800.0);
    }

    #[test]
    fn test_card_and_pointer_placement() {
        let high = Rect { x: 0.0, y: 50.0, w: 100.0, h: 40.0 };
        let low = Rect { x: 0.0, y: 600.0, w: 100.0, h: 40.0 };
        assert!(!card_at_top(Some(high), 800.0));
        assert!(card_at_top(Some(low), 800.0));
        assert!(!card_at_top(None, 800.0));
        let (_, y, below) = pointer_pos(high, 400.0, 800.0);
        assert!(below && y > 90.0);
        let (x, y, below) = pointer_pos(low, 400.0, 800.0);
        assert!(!below && y < 600.0);
        assert!(x >= 70.0 && x <= 330.0);
    }
}
