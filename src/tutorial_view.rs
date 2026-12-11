//! # tutorial_view.rs — Guided landing-page tour
//!
//! A short click-through that starts on the first visit (localStorage key
//! `'simple-chess.tutorial.v1'`) and can be re-opened with the "How it works" button.
//!
//! ```text
//! purpose → openings → request → Learn as White → progress and levels → ready
//! ```
//!
//! ## How it works
//! - `STEPS` is the single table of steps: a heading, one short text and the element to point
//!   at (a CSS selector on a `data-tour="…"` attribute). Every text is at most two short
//!   sentences (unit-tested).
//! - `TutorialCtl` (provided as context by `App`) holds the active flag and the current step.
//!   The card has only Back / Next (Done on the last step) and a small "Skip tour" link.
//!   Nothing in the tour asks the user to click anything in the app.
//! - While the tour is open `App` marks the whole page `inert`, so nothing behind the card can be
//!   clicked or focused. The tour card itself sits outside that wrapper.
//! - `TutorialOverlay` measures the target every ~60 ms (it moves with layout, scrolling and data
//!   loading) and draws one thin, soft outline around it. There is no dimmed backdrop.
//! - Escape closes the tour; Tab cycles inside the card only; focus returns to "How it works".
//!
//! All DOM access is WASM-only (`dom` module); native builds get no-op stubs so the pure
//! logic is unit-tested with `cargo test`.

use gloo_timers::future::TimeoutFuture;
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;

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

/// One tutorial step. Every text is at most two short sentences.
#[derive(Debug)]
pub struct StepDef {
    pub id: &'static str,
    /// Heading (a short phrase, not a sentence).
    pub title: &'static str,
    pub body: &'static str,
    /// CSS selector of the element to outline.
    pub spot: &'static str,
}

/// The whole tour, in order.
pub const STEPS: &[StepDef] = &[
    StepDef {
        id: "purpose",
        title: "Welcome to Simple Chess",
        body: "Practise chess openings one step at a time. This tour takes under a minute.",
        spot: "[data-tour=\"title\"]",
    },
    StepDef {
        id: "openings",
        title: "Pick an opening",
        body: "Your priorities are the featured openings to play against the computer. Pick one, then press Start Opening.",
        spot: "[data-tour=\"packs\"]",
    },
    StepDef {
        id: "request",
        title: "Request an opening",
        body: "Cannot find yours? Search under Request an opening and send us a request.",
        spot: "[data-tour=\"request\"]",
    },
    StepDef {
        id: "learn",
        title: "Learn as White",
        body: "Learn as White teaches the Queen's Gambit move by move. Study the lines, then drill them.",
        spot: "[data-tour=\"learn-white\"]",
    },
    StepDef {
        id: "progress",
        title: "Progress and levels",
        body: "The progress bar shows how much you have mastered. Finish a level to unlock the next.",
        spot: "[data-tour=\"progress-white\"]",
    },
    StepDef {
        id: "ready",
        title: "You are ready",
        body: "Press Done and pick an opening to begin. Reopen this tour any time with How it works.",
        spot: "[data-tour=\"how-it-works\"]",
    },
];

/// Text of the overlay buttons and the re-open button.
pub const HOW_IT_WORKS_LABEL: &str = "❓ How it works";
pub const NEXT_LABEL: &str = "Next ▶";
pub const BACK_LABEL: &str = "◀ Back";
pub const SKIP_LABEL: &str = "Skip tour";
pub const DONE_LABEL: &str = "Done ✓";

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

/// What the overlay last measured, and the step it was measured for.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Geom {
    idx: usize,
    spot: Option<Rect>,
    vw: f64,
    vh: f64,
}

/// Room around the outlined element.
const RING_PAD: f64 = 4.0;

/// The outlined rectangle grown by `RING_PAD`, kept inside the viewport.
pub fn ring_rect(spot: Rect, vw: f64, vh: f64) -> Rect {
    let x0 = (spot.x - RING_PAD).max(0.0);
    let y0 = (spot.y - RING_PAD).max(0.0);
    let x1 = (spot.x + spot.w + RING_PAD).min(vw);
    let y1 = (spot.y + spot.h + RING_PAD).min(vh);
    Rect { x: x0, y: y0, w: (x1 - x0).max(0.0), h: (y1 - y0).max(0.0) }
}

/// The card goes on the side of the screen with more free room beside the target (the bottom
/// when both are equal, within thumb reach on a phone), so it rarely covers the target or its
/// outline.
pub fn card_at_top(spot: Option<Rect>, vh: f64) -> bool {
    spot.map_or(false, |s| {
        // A target taller than most of the screen that starts near the top keeps its top (the
        // heading) visible: the card goes to the bottom, over its lower part.
        if s.h > vh * 0.6 && s.y <= vh * 0.25 {
            return false;
        }
        s.y.max(0.0) > (vh - (s.y + s.h)).max(0.0)
    })
}

/// True when the target starts inside the viewport (a target taller than most of the screen
/// only needs its top edge visible).
pub fn in_view(spot: Rect, vh: f64) -> bool {
    spot.y >= 0.0 && spot.y < vh && (spot.y + spot.h <= vh || spot.h > vh * 0.7)
}

/// Scroll when the target is first measured on a step, or when layout moved it (for example the
/// Learn cards render after data loads) and it is no longer in view. A user's own scrolling does
/// not count as a move, so the tour never fights it.
pub fn should_scroll(first_seen: bool, layout_moved: bool, spot: Rect, vh: f64) -> bool {
    first_seen || (layout_moved && !in_view(spot, vh))
}

// ── Shared state ────────────────────────────────────────────────────────────

/// The tour's shared state, provided as context by `App`. Copy: it only holds signals.
#[derive(Clone, Copy)]
pub struct TutorialCtl {
    pub active: RwSignal<bool>,
    pub step: RwSignal<usize>,
}

impl TutorialCtl {
    pub fn new() -> Self {
        Self { active: RwSignal::new(false), step: RwSignal::new(0) }
    }

    pub fn is_active(&self) -> bool {
        self.active.get_untracked()
    }

    /// Opens the tour at the first step.
    pub fn start(&self) {
        self.step.set(0);
        self.active.set(true);
    }

    /// Closes the tour (finished or skipped) and remembers it.
    pub fn finish(&self) {
        mark_tutorial_seen();
        self.active.set(false);
    }

    /// Moves to the next step, or closes the tour after the last one.
    pub fn next(&self) {
        if !self.is_active() {
            return;
        }
        let next = self.step.get_untracked() + 1;
        if next >= STEPS.len() {
            self.finish();
        } else {
            self.step.set(next);
        }
    }

    /// Moves to the previous step (nothing on the first one).
    pub fn back(&self) {
        let cur = self.step.get_untracked();
        if cur > 0 {
            self.step.set(cur - 1);
        }
    }
}

impl Default for TutorialCtl {
    fn default() -> Self {
        Self::new()
    }
}

// ── Overlay component ───────────────────────────────────────────────────────

/// The soft outline and the card. Colours repeat the retro palette; the font is inherited from
/// the global rule in `App`.
const TOUR_CSS: &str = "\
.sc-tour-ring{position:fixed;z-index:1001;pointer-events:none;box-sizing:border-box;\
border:2px solid rgba(201,169,110,0.7);\
transition:left .2s,top .2s,width .2s,height .2s;}\
.sc-tour-card{position:fixed;left:50%;transform:translateX(-50%);z-index:1003;\
width:min(calc(100vw - 1.2rem - env(safe-area-inset-left) - env(safe-area-inset-right)),30rem);\
box-sizing:border-box;max-height:48vh;overflow-y:auto;background:#2a1a12;\
color:#f0d9b5;border:1px solid #c9a96e;padding:0.8rem 1rem;}\
@media (max-height:500px){.sc-tour-card{max-height:calc(100vh - 1.2rem);padding:0.5rem 1rem;}\
.sc-tour-card h2{margin-bottom:0.2rem;}.sc-tour-card p.sc-tour-count{margin-bottom:0.35rem;}}\
.sc-tour-card h2{margin:0 0 0.3rem 0;color:#c9a96e;font-size:1rem;}\
.sc-tour-card p{margin:0 0 0.35rem 0;font-size:0.9rem;line-height:1.4;}\
.sc-tour-card p.sc-tour-count{color:#b3a08a;font-size:0.8rem;margin:0 0 0.6rem 0;}\
.sc-tour-btn{min-height:44px;min-width:44px;padding:0.4rem 1rem;font-size:0.85rem;\
letter-spacing:0.08em;text-transform:uppercase;cursor:pointer;border:1px solid #6b3a2a;\
background:transparent;color:#c9a96e;}\
.sc-tour-btn.sc-tour-primary{background:#6b3a2a;color:#f0d9b5;border-color:#c9a96e;flex:1;}\
.sc-tour-btn.sc-tour-link{border-color:transparent;color:#b3a08a;text-decoration:underline;\
text-transform:none;letter-spacing:0;}\
.sc-tour-btn:disabled{opacity:0.45;cursor:default;}\
.sc-tour-btn:focus-visible{outline:3px solid #f0d9b5;outline-offset:2px;}\
.sc-howto{min-height:44px;padding:0.4rem 1rem;font-size:0.85rem;cursor:pointer;background:transparent;\
color:#c9a96e;border:1px solid #6b3a2a;}\
.sc-howto:focus-visible{outline:3px solid #f0d9b5;outline-offset:2px;}\
@media (prefers-reduced-motion:reduce){.sc-tour-ring{transition:none;}}";

fn px(v: f64) -> String {
    format!("{:.1}px", v)
}

fn rect_style(r: Rect) -> String {
    format!("left:{};top:{};width:{};height:{};", px(r.x), px(r.y), px(r.w), px(r.h))
}

/// The outline and the card. Mount once, next to the (inert while open) page.
#[component]
pub fn TutorialOverlay(ctl: TutorialCtl) -> impl IntoView {
    let geom = RwSignal::new(Geom::default());
    let next_ref = NodeRef::<html::Button>::new();
    // Counts measure loops, so a loop from an earlier open stops at once when a new one starts.
    let loop_id = StoredValue::new(0u32);

    // Measure the target (it moves with layout, scrolling and data loading).
    // Started when the tour opens, parked completely when the tour closes.
    Effect::new(move |_| {
        let active = ctl.active.get();
        loop_id.update_value(|n| *n = n.wrapping_add(1));
        let mine = loop_id.get_value();
        if active {
            // A reopened tour must not draw the last open's ring before its first measure.
            if geom.get_untracked() != Geom::default() {
                geom.set(Geom::default());
            }
            spawn_local(async move {
                // Document-space top and height of the target at the last measurement, and
                // the step they belong to. Used to tell layout moves from the user's scrolling.
                let mut last: Option<(usize, f64, f64)> = None;
                while ctl.active.try_get_untracked() == Some(true)
                    && loop_id.try_get_value() == Some(mine)
                {
                    let idx = ctl.step.get_untracked().min(STEPS.len() - 1);
                    let step = &STEPS[idx];
                    let (vw, vh) = dom::viewport();
                    let spot = dom::union(step.spot);
                    if let Some(s) = spot {
                        let page_y = s.y + dom::scroll_y();
                        let (first_seen, layout_moved) = match last {
                            Some((i, y, h)) if i == idx => {
                                (false, (page_y - y).abs() > 1.0 || (s.h - h).abs() > 1.0)
                            }
                            _ => (true, false),
                        };
                        if should_scroll(first_seen, layout_moved, s, vh) {
                            dom::scroll_into_view(step.spot, s.h > vh * 0.7);
                        }
                        last = Some((idx, page_y, s.h));
                    }
                    let g = Geom { idx, spot, vw, vh };
                    if geom.try_get_untracked() != Some(g) {
                        let _ = geom.try_set(g);
                    }
                    TimeoutFuture::new(60).await;
                }
            });
        }
    });

    // Escape closes the tour; Tab / Shift-Tab cycle focus within the tour card only.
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
                    g.spot.map(|s| view! {
                        <div
                            class="sc-tour-ring"
                            data-tour-ring=STEPS[g.idx.min(STEPS.len() - 1)].id
                            style=rect_style(ring_rect(s, g.vw, g.vh))
                        />
                    })
                }}
                // Rebuilt only when the step changes. Geometry is read in the `style` closure
                // alone, so scrolling or a layout shift never recreates the card (that would
                // drop focus from Next and re-announce the live region).
                {move || {
                    let idx = ctl.step.get().min(STEPS.len() - 1);
                    let step = &STEPS[idx];
                    let last = idx + 1 == STEPS.len();
                    let place = move || {
                        let g = geom.get();
                        if card_at_top(g.spot, g.vh) {
                            "top:max(0.6rem, env(safe-area-inset-top));"
                        } else {
                            "bottom:max(0.6rem, env(safe-area-inset-bottom));"
                        }
                    };
                    view! {
                        <div
                            class="sc-tour-card"
                            role="dialog"
                            aria-modal="true"
                            aria-labelledby="sc-tour-title"
                            data-tour-step=step.id
                            data-tour-spot=step.spot
                            style=place
                        >
                            <div aria-live="polite">
                                <h2 id="sc-tour-title">{step.title}</h2>
                                <p id="sc-tour-body">{step.body}</p>
                            </div>
                            <p class="sc-tour-count">
                                {format!("Step {} of {}", idx + 1, STEPS.len())}
                            </p>
                            <div style="display:flex;flex-wrap:wrap;gap:0.5rem;align-items:center;">
                                <button
                                    type="button"
                                    class="sc-tour-btn"
                                    aria-label="Back"
                                    disabled=idx == 0
                                    on:click=move |_| ctl.back()
                                >
                                    {BACK_LABEL}
                                </button>
                                <button
                                    type="button"
                                    node_ref=next_ref
                                    class="sc-tour-btn sc-tour-primary"
                                    aria-label=if last { "Done" } else { "Next" }
                                    on:click=move |_| ctl.next()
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

    pub fn scroll_y() -> f64 {
        web_sys::window().and_then(|w| w.scroll_y().ok()).unwrap_or(0.0)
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
    pub fn scroll_y() -> f64 {
        0.0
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

    #[test]
    fn test_sentence_counter() {
        assert_eq!(sentence_count("One. Two."), 2);
        assert_eq!(sentence_count("One short sentence"), 1);
        assert_eq!(sentence_count("A! B? C."), 3);
        assert_eq!(sentence_count(""), 0);
        assert_eq!(longest_sentence_words("Tap here now. Go."), 3);
    }

    /// The owner's rule: every text on the card is at most two short sentences.
    #[test]
    fn test_every_text_is_at_most_two_short_sentences() {
        for s in STEPS {
            assert!(sentence_count(s.body) >= 1, "{}: empty text", s.id);
            assert!(sentence_count(s.body) <= 2, "{}: more than two sentences: {}", s.id, s.body);
            assert!(longest_sentence_words(s.body) <= 12, "{}: sentence too long: {}", s.id, s.body);
            // The heading is a short phrase, not a sentence.
            assert_eq!(sentence_count(s.title), 1, "{}", s.id);
            assert!(!s.title.contains(['.', '!', '?']), "{}: heading with punctuation", s.id);
            assert!(s.title.split_whitespace().count() <= 5, "{}: heading too long", s.id);
        }
    }

    #[test]
    fn test_step_table_is_a_short_plain_click_through() {
        assert!((5..=6).contains(&STEPS.len()));
        let mut ids: Vec<_> = STEPS.iter().map(|s| s.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), STEPS.len(), "step ids must be unique");
        for s in STEPS {
            assert!(s.spot.contains("data-tour"), "{}: every step outlines a data-tour element", s.id);
            // No step asks the user to operate the app.
            let text = format!("{} {}", s.title, s.body).to_lowercase();
            for banned in ["tap here", "glowing", "on purpose", "make a mistake", "hint"] {
                assert!(!text.contains(banned), "{}: action wording {banned:?}", s.id);
            }
        }
        // The topics the owner asked for appear in order.
        let order: Vec<_> = ["purpose", "openings", "request", "learn", "progress", "ready"]
            .iter()
            .map(|id| STEPS.iter().position(|s| s.id == *id).unwrap_or_else(|| panic!("missing step {id}")))
            .collect();
        assert!(order.windows(2).all(|w| w[0] < w[1]));
    }

    #[test]
    fn test_storage_key_and_seen_values() {
        assert_eq!(TUTORIAL_STORAGE_KEY, "simple-chess.tutorial.v1");
        assert!(!is_seen_value(None));
        assert!(!is_seen_value(Some("")));
        assert!(!is_seen_value(Some("  ")));
        assert!(is_seen_value(Some("1")));
        assert!(is_seen_value(Some(TUTORIAL_SEEN_VALUE)));
        // Native builds have no localStorage: the tour must not nag then.
        assert!(tutorial_seen());
    }

    #[test]
    fn test_ring_is_thin_and_stays_inside_the_viewport() {
        let spot = Rect { x: 100.0, y: 200.0, w: 80.0, h: 60.0 };
        let r = ring_rect(spot, 400.0, 800.0);
        assert_eq!(r, Rect { x: 96.0, y: 196.0, w: 88.0, h: 68.0 });
        let r = ring_rect(Rect { x: -20.0, y: 10.0, w: 1000.0, h: 5000.0 }, 400.0, 800.0);
        assert!(r.x >= 0.0 && r.y >= 0.0 && r.x + r.w <= 400.0 && r.y + r.h <= 800.0);
    }

    #[test]
    fn test_card_placement() {
        let high = Rect { x: 0.0, y: 50.0, w: 100.0, h: 40.0 };
        let low = Rect { x: 0.0, y: 600.0, w: 100.0, h: 40.0 };
        assert!(!card_at_top(Some(high), 800.0));
        assert!(card_at_top(Some(low), 800.0));
        assert!(!card_at_top(None, 800.0));
        // The card takes the side with more free room, even for a target taller than half the
        // screen whose centre is on the other side.
        let tall_low = Rect { x: 0.0, y: 300.0, w: 100.0, h: 450.0 };
        assert!(card_at_top(Some(tall_low), 800.0));
        let tall_high = Rect { x: 0.0, y: 0.0, w: 100.0, h: 500.0 };
        assert!(!card_at_top(Some(tall_high), 800.0));
        // A tall target that starts near the top (landscape phone): bottom, so its heading shows.
        let tall_top = Rect { x: 0.0, y: 12.0, w: 100.0, h: 380.0 };
        assert!(!card_at_top(Some(tall_top), 390.0));
        // Equal room: the bottom.
        assert!(!card_at_top(Some(Rect { x: 0.0, y: 300.0, w: 100.0, h: 200.0 }), 800.0));
    }

    #[test]
    fn test_scrolls_when_first_seen_or_moved_out_of_view() {
        let vh = 800.0;
        let visible = Rect { x: 0.0, y: 100.0, w: 100.0, h: 200.0 };
        let below = Rect { x: 0.0, y: 1500.0, w: 100.0, h: 200.0 };
        assert!(should_scroll(true, false, visible, vh), "first measurement always scrolls");
        assert!(!should_scroll(false, false, below, vh), "user scrolling is left alone");
        assert!(!should_scroll(false, true, visible, vh), "moved but still in view");
        assert!(should_scroll(false, true, below, vh), "late layout pushed it off-screen");
        // A tall target only needs its top edge in view.
        let tall = Rect { x: 0.0, y: 0.0, w: 100.0, h: 900.0 };
        assert!(in_view(tall, vh));
        assert!(!in_view(Rect { y: -50.0, ..visible }, vh));
    }

    #[test]
    fn test_texts_work_without_the_outline() {
        // The outline is omitted when its target is missing, so no text may rely on it.
        for s in STEPS {
            let text = format!("{} {}", s.title, s.body).to_lowercase();
            for pointing in ["this card", "these cards", "the bar shows", "search here", "tour here"] {
                assert!(!text.contains(pointing), "{}: relies on the outline: {pointing:?}", s.id);
            }
        }
    }

    #[test]
    fn test_ring_has_no_radius_and_no_glow() {
        let ring_css = TOUR_CSS.split(".sc-tour-card{").next().unwrap();
        assert!(!ring_css.contains("border-radius"));
        assert!(!ring_css.contains("box-shadow"));
        // The card has no glow either.
        assert!(!TOUR_CSS.contains("box-shadow"));
    }
}
