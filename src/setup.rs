//! # setup.rs — Opening Selection Screen
//!
//! The first thing the user sees. Lets them choose:
//! 1. Opponent rating level (800–2500) for Explorer move weighting
//! 2. An opening pack for **Free practice**, shown two ways from the same `families.rs` data:
//!    - **Your priorities**: the featured packs as prominent cards
//!    - **Browse by what you face**: collapsible sections, one per `Category`
//!      ("Play as White", "Defend vs 1.e4", …), each listing its packs
//!
//! Colour is set by the pack, and each game starts on a randomly chosen line
//! from the pack.
//!
//! ## Curated Request System
//! Users can search a curated list of opening groups. Available packs can be
//! selected directly (the row shows the pack's category). Unavailable openings
//! can be requested via Formspree email submission, rate-limited to 2/week
//! per user via localStorage timestamps.
//!
//! ## Async loading pattern (Leptos 0.7)
//! Opening data is fetched at runtime (needed for the random variation
//! picker); nothing from it is listed on screen. If it fails to load, an
//! alert is shown instead of the hidden `data-loaded` marker.

use leptos::prelude::*;
use leptos::task::spawn_local;
use shakmaty::Color;

use crate::board::FONT;
use crate::families::{
    by_category, color_for_group, entry_in_group, families, family_for_group, Category, Family,
    GroupKey,
};
use crate::openings::{fetch_playable_entries, Opening, OpeningEntry, parse_opening};
use crate::trainer::load_progress;
use crate::trainer_view::LearnHomeCards;
use crate::tutorial_view::{TutorialCtl, HOW_IT_WORKS_LABEL, HOW_IT_WORKS_LINES, START_TOUR_LABEL};

#[cfg(target_arch = "wasm32")]
use js_sys;

#[cfg(target_arch = "wasm32")]
use gloo_storage::{LocalStorage, Storage};

// ── Visual constants ────────────────────────────────────────────────────────
const BG: &str          = "#1a0e0a";
const PANEL: &str       = "#2a1a12";
const BORDER: &str      = "#6b3a2a";
const ACCENT: &str      = "#c9a96e";
const TEXT: &str        = "#f0d9b5";
const BTN_BG: &str      = "#6b3a2a";
const SELECTED: &str    = "#8b4a1a";
const MUTED: &str       = "#b3a08a";
const ERROR: &str       = "#ff8a8a";

/// Focus rings, hover feedback and the phone layout cannot be written as inline
/// styles. The colours repeat `TEXT`, `BG` and `BORDER` above.
///
/// - Hover brightness is limited to devices that really hover, so a tap does
///   not leave the last card brighter.
/// - `.sc-action` (selection summary + Start) is the in-flow block on desktop
///   and a sticky bottom bar on phones (up to 640px wide, or up to 500px tall
///   for touchscreen landscape via `pointer:coarse`), with safe-area padding.
///   The long pack description is dropped there to keep the bar short.
/// - The bar is full-bleed: negative margins cancel the page gutter
///   (`--sc-gutter`, set on the page div), so cards never scroll past its sides.
/// - `scroll-padding-bottom`: portrait (9.5rem / ~152px) safely covers the invariant
///   bar height (~110-120px at 320px width with a wrapped summary line and 44px
///   button) plus the 5px focus ring with ample slack. Landscape phones (6.5rem /
///   ~104px) cover the single-line ~94px bar while preserving vertical space in short
///   viewports (e.g. 390px). The TSV failure alert is placed outside `.sc-action` in
///   normal flow so the bar height never grows.
const SETUP_CSS: &str = "\
.sc-card:focus-visible,.sc-toggle:focus-visible,.sc-row:focus-visible,\
.sc-btn:focus-visible,.sc-field:focus-visible{outline:3px solid #f0d9b5;outline-offset:2px;}\
@media (hover:hover){.sc-card:hover,.sc-toggle:hover,.sc-row:hover{filter:brightness(1.2);}}\
@media (max-width:640px){html{scroll-padding-bottom:9.5rem;}}\
@media (min-width:641px) and (max-height:500px) and (pointer:coarse){html{scroll-padding-bottom:6.5rem;}}\
@media (max-width:640px), ((max-height:500px) and (pointer:coarse)){\
.sc-action{position:sticky;bottom:0;z-index:10;box-sizing:border-box;background:#1a0e0a;\
width:calc(100% + 2 * var(--sc-gutter)) !important;max-width:none !important;\
margin:0 calc(-1 * var(--sc-gutter));\
border-top:1px solid #6b3a2a;\
padding:0.6rem var(--sc-gutter) calc(0.6rem + env(safe-area-inset-bottom));}\
.sc-desc{display:none;}}";

// ── Request system constants ────────────────────────────────────────────────
/// Formspree endpoint, read at compile time from the `FORMSPREE_ENDPOINT` env var.
/// When unset, the request system is automatically disabled (queue appears closed).
const FORMSPREE_ENDPOINT: Option<&str> = option_env!("FORMSPREE_ENDPOINT");
const REQUESTS_OPEN: bool = true;
const MAX_REQUESTS_PER_WEEK: usize = 2;

// ── Curated opening list ────────────────────────────────────────────────────

/// Openings that appear in search but have no pack yet (request-only).
const UNAVAILABLE_OPENINGS: &[&str] = &[
    "Sicilian Defense",
    "Ruy Lopez",
    "French Defense",
    "Nimzo-Indian Defense",
    "London System",
    // Packs removed because they had no Learn lines and no link to Learn Modern/QG (see
    // CLAUDE.md "Pack decisions"): users can ask for them back.
    "Italian Game",
    "Caro-Kann Defense",
];

/// A search/autocomplete row: a pack from `families()` or a request-only opening.
struct SearchEntry {
    name: &'static str,
    family: Option<Family>,
}

/// Pack names come from `families()` so a rename cannot diverge from the cards.
fn search_entries() -> Vec<SearchEntry> {
    families()
        .into_iter()
        .map(|f| SearchEntry { name: f.name, family: Some(f) })
        .chain(UNAVAILABLE_OPENINGS.iter().map(|&name| SearchEntry { name, family: None }))
        .collect()
}

// ── Opening Group types ─────────────────────────────────────────────────────

/// What is currently selected.
#[derive(Clone, Debug, PartialEq)]
pub enum SelectedEntry {
    /// A pack — randomly picks a matching line on Start.
    Group(GroupKey),
    /// An unavailable opening name — request panel shown.
    Request(String),
}

/// Status of a request submission.
#[derive(Clone, Debug, PartialEq)]
enum RequestStatus {
    Idle,
    Submitting,
    Success,
    RateLimited,
    QueueClosed,
    Error(String),
}

/// The signals shared by the cards, search and request panels.
#[derive(Clone, Copy)]
struct SetupState {
    selected: RwSignal<Option<SelectedEntry>>,
    request_status: RwSignal<RequestStatus>,
    show_custom: RwSignal<bool>,
    search_text: RwSignal<String>,
    /// Start was pressed but the pack had no loadable line.
    start_failed: RwSignal<bool>,
    /// The guided tour (tutorial_view.rs); opened by the "How it works" button.
    tour: TutorialCtl,
}

/// Selects a pack and resets everything that belonged to the previous choice.
fn select_pack(state: SetupState, key: GroupKey) {
    state.selected.set(Some(SelectedEntry::Group(key)));
    state.request_status.set(RequestStatus::Idle);
    state.show_custom.set(false);
    state.search_text.set(String::new());
    state.start_failed.set(false);
}

/// Random index in [0, n). WASM uses Math.random(); native returns 0.
pub(crate) fn random_index(n: usize) -> usize {
    if n == 0 { return 0; }
    #[cfg(target_arch = "wasm32")]
    { (js_sys::Math::random() * n as f64) as usize }
    #[cfg(not(target_arch = "wasm32"))]
    { 0 }
}

/// The request queue is closed when the switch is off or no endpoint was compiled in.
fn queue_closed(open: bool, endpoint: Option<&str>) -> bool {
    !open || endpoint.is_none()
}

// ── Rate-limit helpers (cfg-gated) ──────────────────────────────────────────

#[cfg(target_arch = "wasm32")]
fn requests_remaining() -> usize {
    let timestamps: Vec<f64> = LocalStorage::get("chess_opening_requests").unwrap_or_default();
    let week_ms = 7.0 * 24.0 * 60.0 * 60.0 * 1000.0;
    let now = js_sys::Date::now();
    let recent = timestamps.iter().filter(|&&t| now - t < week_ms).count();
    MAX_REQUESTS_PER_WEEK.saturating_sub(recent)
}

#[cfg(not(target_arch = "wasm32"))]
fn requests_remaining() -> usize {
    MAX_REQUESTS_PER_WEEK
}

#[cfg(target_arch = "wasm32")]
fn record_request() {
    let mut timestamps: Vec<f64> = LocalStorage::get("chess_opening_requests").unwrap_or_default();
    timestamps.push(js_sys::Date::now());
    let _ = LocalStorage::set("chess_opening_requests", &timestamps);
}

#[cfg(not(target_arch = "wasm32"))]
fn record_request() {}

// ── Formspree submission (cfg-gated) ────────────────────────────────────────

#[cfg(target_arch = "wasm32")]
async fn submit_opening_request(name: String) -> Result<(), String> {
    let endpoint = FORMSPREE_ENDPOINT
        .ok_or_else(|| "Request system not configured".to_string())?;
    let body = serde_json::json!({ "opening": name });
    let resp = gloo_net::http::Request::post(endpoint)
        .header("Content-Type", "application/json")
        .header("Accept", "application/json")
        .body(body.to_string())
        .map_err(|e| format!("{e}"))?
        .send()
        .await
        .map_err(|e| format!("{e}"))?;
    if resp.ok() { Ok(()) } else { Err(format!("HTTP {}", resp.status())) }
}

#[cfg(not(target_arch = "wasm32"))]
async fn submit_opening_request(_name: String) -> Result<(), String> {
    Ok(())
}

// ── SetupScreen component ───────────────────────────────────────────────────

/// The setup / opening selection screen.
///
/// ## Props
/// - `on_start`: called with `(color, opening, rating, matching_entries, index, group)` to begin
///   an opening game; `group` is the chosen pack, which selects the theory shown in the game.
#[component]
pub fn SetupScreen(
    on_start: impl Fn(Color, Opening, u16, Vec<OpeningEntry>, usize, GroupKey) + 'static,
    on_start_drill: impl Fn(Color, usize, crate::trainer::DrillMode) + 'static + Copy,
    on_start_study: impl Fn(Color, usize) + 'static + Copy,
    on_start_pool: impl Fn() + 'static + Copy,
) -> impl IntoView {

    // ── Async load (needed for the random variation picker) ──────────────────
    let entries_resource = LocalResource::new(fetch_playable_entries);

    // StoredValue populated by Suspend block — holds full dataset for start_opening().
    let all_entries_sv = StoredValue::new(Vec::<OpeningEntry>::new());

    // ── Reactive signals ────────────────────────────────────────────────────
    let state = SetupState {
        selected:       RwSignal::new(None),
        request_status: RwSignal::new(RequestStatus::Idle),
        show_custom:    RwSignal::new(false),
        search_text:    RwSignal::new(String::new()),
        start_failed:   RwSignal::new(false),
        tour:           expect_context::<TutorialCtl>(),
    };
    let rating      = RwSignal::new(1600u16);
    let custom_text = RwSignal::new(String::new());
    let howto_open  = RwSignal::new(false);
    let howto_ref   = NodeRef::<leptos::html::Button>::new();
    let progress    = RwSignal::new(load_progress());

    // ── Action handlers ─────────────────────────────────────────────────────
    let start_opening = move || {
        state.start_failed.set(false);
        let r = rating.get_untracked();

        if let Some(SelectedEntry::Group(key)) = state.selected.get_untracked() {
            let color = color_for_group(&key);
            let matching: Vec<OpeningEntry> = all_entries_sv.with_value(|entries| {
                entries.iter().filter(|e| entry_in_group(key, e)).cloned().collect()
            });
            if matching.is_empty() {
                state.start_failed.set(true);
                return;
            }
            let idx = random_index(matching.len());
            match parse_opening(&matching[idx]) {
                Some(opening) => on_start(color, opening, r, matching, idx, key),
                None => state.start_failed.set(true),
            }
        }
    };

    // ── Request submission handler ──────────────────────────────────────────
    let do_submit_request = move |name: String| {
        if queue_closed(REQUESTS_OPEN, FORMSPREE_ENDPOINT) {
            state.request_status.set(RequestStatus::QueueClosed);
            return;
        }
        if requests_remaining() == 0 {
            state.request_status.set(RequestStatus::RateLimited);
            return;
        }
        state.request_status.set(RequestStatus::Submitting);
        spawn_local(async move {
            match submit_opening_request(name).await {
                Ok(()) => {
                    record_request();
                    state.request_status.set(RequestStatus::Success);
                }
                Err(msg) => {
                    state.request_status.set(RequestStatus::Error(msg));
                }
            }
        });
    };

    // ── View ────────────────────────────────────────────────────────────────
    view! {
        <style>{SETUP_CSS}</style>
        <div style=format!(
            "--sc-gutter:clamp(0.75rem, 3vw, 2rem); \
             display:flex; flex-direction:column; align-items:center; \
             font-family:{FONT}; background:{BG}; \
             min-height:100vh; padding:var(--sc-gutter) var(--sc-gutter) 32px; gap:24px; color:{TEXT};"
        )>

            // ── Title + "How it works" (the tour's first spotlight) ────────
            <div
                data-tour="title"
                style="display:flex; flex-direction:column; align-items:center; gap:12px; width:100%;"
                on:keydown=move |ev: leptos::ev::KeyboardEvent| {
                    // Escape closes the panel and returns focus to the button.
                    if ev.key() == "Escape" && howto_open.get_untracked() {
                        howto_open.set(false);
                        if let Some(b) = howto_ref.get_untracked() { let _ = b.focus(); }
                    }
                }
            >
                <h1 style=format!("color:{ACCENT}; letter-spacing:0.15em; font-size:1.6rem; \
                                   text-transform:uppercase; margin:0; text-align:center;")>
                    "♟ Simple Chess ♟"
                </h1>
                <p style=format!("color:{ACCENT}; font-size:0.85rem; margin:0;")>
                    "Opening Trainer"
                </p>
                <button
                    type="button"
                    class="sc-howto"
                    data-tour="how-it-works"
                    node_ref=howto_ref
                    aria-expanded=move || if howto_open.get() { "true" } else { "false" }
                    aria-controls="sc-howto-panel"
                    on:click=move |_| howto_open.update(|o| *o = !*o)
                >
                    {HOW_IT_WORKS_LABEL}
                </button>
                // The tutorial is an option here: a summary plus a button that starts the tour.
                <div
                    id="sc-howto-panel"
                    role="region"
                    aria-label="How it works"
                    data-testid="howto-panel"
                    hidden=move || !howto_open.get()
                    style=move || format!(
                        "display:{}; flex-direction:column; gap:12px; box-sizing:border-box; \
                         width:100%; max-width:30rem; padding:12px 16px; \
                         border:1px solid {BORDER}; font-size:0.9rem; line-height:1.4;",
                        if howto_open.get() { "flex" } else { "none" }
                    )
                >
                    <ul style="margin:0; padding-left:1.2rem;">
                        {HOW_IT_WORKS_LINES.iter().map(|l| view! { <li>{*l}</li> }).collect_view()}
                    </ul>
                    <button
                        type="button"
                        class="sc-howto"
                        data-testid="start-tour"
                        on:click=move |_| {
                            howto_open.set(false);
                            state.tour.start();
                        }
                    >
                        {START_TOUR_LABEL}
                    </button>
                </div>
            </div>

            // ── Opening data status (loading / failed) ──────────────────────
            <Suspense fallback=move || view! {
                <div role="status" style=format!("color:{ACCENT}; font-size:0.85rem;")>
                    "⏳ Loading opening data…"
                </div>
            }>
                {move || Suspend::new(async move {
                    let loaded = entries_resource.await;
                    all_entries_sv.set_value(loaded.iter().cloned().collect::<Vec<_>>());
                    if all_entries_sv.with_value(|v| v.is_empty()) {
                        view! {
                            <p role="alert" style=format!(
                                "color:{ERROR}; border:1px solid {ERROR}; padding:0.6rem 0.9rem; \
                                 margin:0; font-size:0.85rem; max-width:{PAGE_MAX_WIDTH}; \
                                 text-align:center;"
                            )>
                                "⚠ Couldn't load the opening data, so games can't start. \
                                 Check your connection and reload the page."
                            </p>
                        }.into_any()
                    } else {
                        view! { <span style="display:none;" data-loaded="true" /> }.into_any()
                    }
                })}
            </Suspense>

            // ── Repertoire Trainer (Learn Mode) ─────────────────────────────
            <div style=format!("width:100%; max-width:{PAGE_MAX_WIDTH};")>
                <LearnHomeCards
                    progress=progress
                    on_start_drill=on_start_drill
                    on_start_study=on_start_study
                    on_start_pool=on_start_pool
                />
            </div>

            // ── Free practice: pick any opening pack and play it out ───────
            <section
                aria-labelledby="sc-free-practice"
                style="display:flex; flex-direction:column; align-items:center; \
                       gap:24px; width:100%;"
            >
                <div style=format!(
                    "width:100%; max-width:{PAGE_MAX_WIDTH}; border-top:1px solid {BORDER}; \
                     padding-top:24px;"
                )>
                    <h2 id="sc-free-practice" style=format!("{} margin-bottom:8px;", heading_style())>
                        "Free practice"
                    </h2>
                    <p style=format!("color:{MUTED}; font-size:0.8rem; margin:0;")>
                        "Pick any opening below and play it against the computer, \
                         including the opening you drilled above once the book ends."
                    </p>
                </div>

                // ── Rating slider ───────────────────────────────────────────────
                <div style=panel_style()>
                    <div style="display:flex; justify-content:space-between; align-items:baseline; gap:12px;">
                        <label for="sc-rating" style=format!("color:{ACCENT}; font-size:0.8rem; \
                                                              letter-spacing:0.1em; text-transform:uppercase;")>
                            "Opponent Rating"
                        </label>
                        <span style=format!("color:{TEXT}; font-size:0.9rem; font-weight:bold;")>
                            {move || format!("{}", rating.get())}
                        </span>
                    </div>
                    <div style="display:flex; align-items:center; gap:1rem; width:100%;">
                        <span style=format!("color:{MUTED}; font-size:0.75rem;")>"800"</span>
                        <input
                            id="sc-rating"
                            class="sc-field"
                            type="range"
                            min="800"
                            max="2500"
                            step="100"
                            prop:value=move || rating.get().to_string()
                            style=format!("flex:1; min-height:44px; accent-color:{ACCENT};")
                            on:input=move |e| {
                                if let Ok(v) = event_target_value(&e).parse::<u16>() {
                                    rating.set(v);
                                }
                            }
                        />
                        <span style=format!("color:{MUTED}; font-size:0.75rem;")>"2500"</span>
                    </div>
                </div>

                // ── Your priorities (featured packs) ────────────────────────────
                <section
                    aria-labelledby="sc-priorities"
                    data-tour="packs"
                    style=format!("{}box-sizing:border-box;", panel_style())
                >
                    <h3 id="sc-priorities" style=heading_style()>"Your priorities"</h3>
                    <div style=card_grid_style(170)>
                        {families().into_iter().filter(|f| f.priority)
                            .map(|f| pack_card(f, state, true))
                            .collect_view()}
                    </div>
                </section>

                // ── Hierarchy: what the player faces ────────────────────────────
                <section aria-labelledby="sc-browse" style=panel_style()>
                    <h3 id="sc-browse" style=heading_style()>"Browse by what you face"</h3>
                    {Category::ALL.into_iter()
                        .map(|c| category_section(c, state))
                        .collect_view()}
                </section>
            </section>

            // ── Error alert (in normal flow above the action bar) ───────────
            {move || state.start_failed.get().then(|| view! {
                <p role="alert" style=format!(
                    "color:{ERROR}; margin:0; font-size:0.82rem; text-align:center; \
                     width:100%; max-width:{PAGE_MAX_WIDTH};"
                )>
                    "⚠ No lines could be loaded for this pack. If the opening data is \
                     still loading wait a moment, otherwise reload the page."
                </p>
            })}

            // ── Selection summary + Start ───────────────────────────────────
            <div class="sc-action" style=format!(
                "display:flex; flex-direction:column; align-items:center; \
                 gap:0.6rem; width:100%; max-width:{PAGE_MAX_WIDTH};"
            )>
                <div role="status" style=format!(
                    "color:{TEXT}; font-size:0.82rem; text-align:center; width:100%;"
                )>
                    {move || match state.selected.get() {
                        Some(SelectedEntry::Group(key)) => {
                            let family = family_for_group(key);
                            let side = match family.player_color() {
                                Color::White => "White",
                                Color::Black => "Black",
                            };
                            view! {
                                <p style="margin:0 0 0.3rem 0; font-weight:bold;">
                                    {format!("Selected: {} · you play {side} · {}", family.name, key.id())}
                                </p>
                                <p class="sc-desc" style=format!("margin:0; color:{ACCENT}; \
                                                  font-style:italic; word-break:break-word;")>
                                    {family.description}
                                </p>
                            }.into_any()
                        }
                        _ => view! {
                            <p style=format!("margin:0; color:{MUTED};")>
                                "Choose an opening pack above to begin."
                            </p>
                        }.into_any(),
                    }}
                </div>
                <button
                    type="button"
                    class="sc-btn"
                    style=move || action_btn_style(
                        matches!(state.selected.get(), Some(SelectedEntry::Group(_)))
                    )
                    disabled=move || !matches!(state.selected.get(), Some(SelectedEntry::Group(_)))
                    on:click=move |_| start_opening()
                >
                    "▶ Start Opening"
                </button>
            </div>

            // ── Request an Opening section ──────────────────────────────────
            <div data-tour="request" style=format!("display:flex; flex-direction:column; gap:0.5rem; \
                                width:100%; max-width:{PAGE_MAX_WIDTH}; border-top:1px solid {BORDER}; \
                                padding-top:24px;")>
                <h2 style=heading_style()>"Request an Opening"</h2>

                // Search input
                <input
                    class="sc-field"
                    type="text"
                    aria-label="Search openings"
                    placeholder="Search openings…"
                    prop:value=move || state.search_text.get()
                    style=format!("background:{PANEL}; color:{TEXT}; border:1px solid {BORDER}; \
                                   padding:0.4rem 0.8rem; min-height:44px; font-family:{FONT}; \
                                   font-size:0.9rem; width:100%;")
                    on:input=move |e| {
                        let val = event_target_value(&e);
                        state.search_text.set(val);
                        state.selected.set(None);
                        state.show_custom.set(false);
                        state.request_status.set(RequestStatus::Idle);
                        state.start_failed.set(false);
                    }
                />

                // ── Autocomplete dropdown (visible only when search ≥ 1 char) ─
                {move || {
                    let raw = state.search_text.get();
                    let query = raw.to_lowercase();
                    if query.is_empty() {
                        return view! { <div style="display:none;" /> }.into_any();
                    }

                    let matches: Vec<SearchEntry> = search_entries()
                        .into_iter()
                        .filter(|c| c.name.to_lowercase().contains(&query))
                        .collect();

                    view! {
                        <div role="group" aria-label="Search results" style=format!(
                            "border:1px solid {BORDER}; background:{PANEL}; \
                             font-size:0.85rem; max-height:320px; overflow-y:auto;"
                        )>
                            {matches.is_empty().then(|| view! {
                                <p style=format!("color:{MUTED}; margin:0; padding:0.6rem 0.8rem;")>
                                    {format!("No curated opening matches “{}”.", raw.trim())}
                                </p>
                            })}
                            {matches.into_iter().map(|curated| {
                                let name = curated.name;
                                let family = curated.family.clone();
                                let detail = match &curated.family {
                                    Some(f) => format!("{} · Available", f.category.label()),
                                    None => "Not yet available".to_string(),
                                };
                                let is_available = curated.family.is_some();

                                view! {
                                    <button
                                        type="button"
                                        class="sc-row"
                                        style=format!(
                                            "display:flex; flex-wrap:wrap; align-items:center; \
                                             justify-content:space-between; width:100%; \
                                             min-height:44px; padding:0.4rem 0.8rem; gap:0.2rem 0.75rem; \
                                             background:{PANEL}; border:0; \
                                             border-bottom:1px solid rgba(107,58,42,0.5); \
                                             color:{TEXT}; font-family:{FONT}; font-size:0.85rem; \
                                             text-align:left; cursor:pointer;"
                                        )
                                        on:click=move |_| {
                                            if let Some(ref f) = family {
                                                select_pack(state, f.key);
                                            } else {
                                                state.selected.set(Some(SelectedEntry::Request(name.to_string())));
                                                state.search_text.set(String::new());
                                                state.show_custom.set(false);
                                                state.request_status.set(RequestStatus::Idle);
                                                state.start_failed.set(false);
                                            }
                                        }
                                    >
                                        <span style=format!("color:{};",
                                            if is_available { ACCENT } else { TEXT })>
                                            {name}
                                        </span>
                                        <span style=format!("font-size:0.75rem; color:{};",
                                            if is_available { ACCENT } else { MUTED })>
                                            {detail}
                                        </span>
                                    </button>
                                }
                            }).collect_view()}

                            // "Request something else" row
                            <button
                                type="button"
                                class="sc-row"
                                style=format!(
                                    "display:flex; align-items:center; width:100%; min-height:44px; \
                                     padding:0.4rem 0.8rem; background:{PANEL}; border:0; \
                                     color:{ACCENT}; font-family:{FONT}; font-size:0.85rem; \
                                     text-align:left; cursor:pointer;"
                                )
                                on:click=move |_| {
                                    state.show_custom.set(true);
                                    state.selected.set(None);
                                    state.search_text.set(String::new());
                                    state.request_status.set(RequestStatus::Idle);
                                    state.start_failed.set(false);
                                }
                            >
                                "📩 Request something else"
                            </button>
                        </div>
                    }.into_any()
                }}

                // ── Request panel (for unavailable curated opening) ─────────
                {move || {
                    match state.selected.get() {
                        Some(SelectedEntry::Request(ref name)) => {
                            let opening_name = name.clone();
                            let opening_name_submit = name.clone();
                            view! {
                                <div style=format!(
                                    "border:1px solid {BORDER}; background:{PANEL}; \
                                     padding:0.75rem 1rem; font-size:0.85rem;"
                                )>
                                    <p style=format!("color:{TEXT}; margin:0 0 0.5rem 0;")>
                                        {format!("{} is not yet available.", opening_name)}
                                    </p>
                                    {move || request_panel_view(
                                        state.request_status,
                                        opening_name_submit.clone(),
                                        do_submit_request,
                                    ).into_any()}
                                </div>
                            }.into_any()
                        }
                        _ => view! { <div style="display:none;" /> }.into_any(),
                    }
                }}

                // ── Custom request panel (free-text "something else") ───────
                {move || {
                    if !state.show_custom.get() {
                        return view! { <div style="display:none;" /> }.into_any();
                    }

                    view! {
                        <div style=format!(
                            "border:1px solid {BORDER}; background:{PANEL}; \
                             padding:0.75rem 1rem; font-size:0.85rem;"
                        )>
                            <p style=format!("color:{TEXT}; margin:0 0 0.5rem 0;")>
                                "Describe the opening you'd like added:"
                            </p>
                            <input
                                class="sc-field"
                                type="text"
                                aria-label="Opening you'd like added"
                                placeholder="e.g. Scandinavian Defense, King's Gambit…"
                                prop:value=move || custom_text.get()
                                style=format!("background:{BG}; color:{TEXT}; border:1px solid {BORDER}; \
                                               padding:0.4rem 0.8rem; min-height:44px; font-family:{FONT}; \
                                               font-size:0.9rem; width:100%; margin-bottom:0.5rem;")
                                on:input=move |e| custom_text.set(event_target_value(&e))
                            />
                            {move || {
                                let txt = custom_text.get();
                                request_panel_view(
                                    state.request_status,
                                    txt.trim().to_string(),
                                    do_submit_request,
                                ).into_any()
                            }}
                        </div>
                    }.into_any()
                }}
            </div>

            // ── Tip ─────────────────────────────────────────────────────────
            <p style=format!("color:{MUTED}; font-size:0.75rem; \
                               max-width:480px; text-align:center; margin:0;")>
                "In opening mode the computer plays the opposing side automatically. \
                 Hint (1st click) shows the piece to move; (2nd click) shows the destination."
            </p>
        </div>
    }
}

// ── Pack cards and hierarchy sections ──────────────────────────────────────

/// One pack card. `prominent` cards form the "Your priorities" row; the others
/// sit in their category section. Both drive the same selection signal.
fn pack_card(family: Family, state: SetupState, prominent: bool) -> impl IntoView {
    let key = family.key;
    let is_selected = move || state.selected.get() == Some(SelectedEntry::Group(key));
    let play_text = match family.player_color() {
        Color::White => "Play as ♔ White",
        Color::Black => "Play as ♚ Black",
    };
    let answers = family.category.answers().map(|a| format!("Answers {a}"));
    let covers = format!("Covers: {}", family.covers.join(" · "));
    let name_size = if prominent { "1.05rem" } else { "0.95rem" };
    // The star marks the featured row only; a pack listed in its section says "Featured".
    let title = if prominent { format!("★ {}", family.name) } else { family.name.to_string() };
    let featured_tag = (!prominent && family.priority).then(|| view! {
        <span style=format!("color:{MUTED}; font-size:0.7rem; font-weight:normal; \
                             text-transform:uppercase; letter-spacing:0.05em;")>
            "Featured"
        </span>
    });

    view! {
        <button
            type="button"
            class="sc-card"
            aria-pressed=move || if is_selected() { "true" } else { "false" }
            style=move || card_style(is_selected(), prominent)
            on:click=move |_| {
                select_pack(state, key);
            }
        >
            <span style=format!("display:flex; flex-wrap:wrap; align-items:center; gap:0.4rem; \
                                 color:{ACCENT}; font-size:{name_size}; font-weight:bold;")>
                <span>{title}</span>
                {featured_tag}
                <span
                    class="sc-id"
                    data-testid="pack-id"
                    style=format!("color:{MUTED}; font-size:0.7rem; font-weight:normal; \
                                   border:1px solid {BORDER}; padding:0 0.3rem;")
                >
                    {key.id()}
                </span>
            </span>
            <span style=format!("color:{TEXT}; font-size:0.78rem;")>{family.blurb}</span>
            <span style=format!("color:{ACCENT}; font-size:0.78rem; font-weight:bold;")>
                {play_text}
            </span>
            {answers.map(|a| view! {
                <span style=format!("color:{TEXT}; font-size:0.78rem;")>{a}</span>
            })}
            <span style=format!("color:{MUTED}; font-size:0.75rem;")>{covers}</span>
            <span style=move || format!(
                "color:{TEXT}; font-size:0.78rem; font-weight:bold; display:{};",
                if is_selected() { "block" } else { "none" }
            )>
                "✓ Selected"
            </span>
        </button>
    }
}

/// A collapsible section for one `Category`. Sections that contain a featured
/// pack start expanded.
fn category_section(category: Category, state: SetupState) -> impl IntoView {
    let packs = by_category(category);
    let count = packs.len();
    let expanded = RwSignal::new(packs.iter().any(|f| f.priority));
    let label_id = format!("sc-label-{category:?}");
    let body_id = format!("sc-body-{category:?}");

    view! {
        <section aria-labelledby=label_id.clone() style="margin-top:8px;">
            <h4 style="margin:0;">
                <button
                    type="button"
                    class="sc-toggle"
                    aria-expanded=move || if expanded.get() { "true" } else { "false" }
                    aria-controls=body_id.clone()
                    style=format!(
                        "display:flex; align-items:center; gap:0.6rem; width:100%; \
                         min-height:44px; padding:0.4rem 0.2rem; background:transparent; \
                         border:0; border-bottom:1px solid {BORDER}; color:{ACCENT}; font-family:{FONT}; \
                         font-size:0.9rem; font-weight:bold; text-align:left; cursor:pointer;"
                    )
                    on:click=move |_| expanded.update(|e| *e = !*e)
                >
                    <span aria-hidden="true">{move || if expanded.get() { "▾" } else { "▸" }}</span>
                    <span id=label_id.clone() style="flex:1;">{category.label()}</span>
                    <span style=format!("color:{MUTED}; font-size:0.75rem; font-weight:normal; \
                                         white-space:nowrap;")>
                        {format!("{count} pack{}", if count == 1 { "" } else { "s" })}
                    </span>
                </button>
            </h4>
            <div
                id=body_id.clone()
                style=move || if expanded.get() {
                    format!("margin-top:12px; {}", card_grid_style(220))
                } else {
                    "display:none;".to_string()
                }
            >
                {packs.into_iter().map(|f| pack_card(f, state, false)).collect_view()}
            </div>
        </section>
    }
}

// ── Request panel inner view ────────────────────────────────────────────────

fn request_button(
    opening_name: String,
    do_submit: impl Fn(String) + 'static,
) -> impl IntoView {
    view! {
        <button
            type="button"
            class="sc-btn"
            style=format!(
                "background:{BTN_BG}; color:{TEXT}; border:1px solid {ACCENT}; \
                 padding:0.4rem 1rem; min-height:44px; font-family:{FONT}; \
                 font-size:0.85rem; cursor:pointer; margin-bottom:0.3rem;"
            )
            disabled=opening_name.is_empty()
            on:click=move |_| do_submit(opening_name.clone())
        >
            "📩 Request this opening"
        </button>
    }
}

fn request_panel_view(
    request_status: RwSignal<RequestStatus>,
    opening_name: String,
    do_submit: impl Fn(String) + 'static,
) -> impl IntoView {
    let status = request_status.get();
    let remaining = requests_remaining();

    match status {
        RequestStatus::Success => {
            view! {
                <p role="status" style=format!("color:{ACCENT}; margin:0;")>
                    "✓ Request submitted! We'll review it soon."
                </p>
            }.into_any()
        }
        RequestStatus::Submitting => {
            view! {
                <p role="status" style=format!("color:{ACCENT}; margin:0;")>
                    "⏳ Submitting…"
                </p>
            }.into_any()
        }
        RequestStatus::RateLimited => {
            view! {
                <p style=format!("color:{MUTED}; margin:0;")>
                    "You've used both weekly requests. Try again in a few days."
                </p>
            }.into_any()
        }
        RequestStatus::QueueClosed => {
            view! {
                <p style=format!("color:{MUTED}; margin:0;")>
                    "Requests are temporarily closed — check back later."
                </p>
            }.into_any()
        }
        RequestStatus::Error(msg) => {
            // Keep the button so the user can retry.
            view! {
                <div>
                    <p role="alert" style=format!("color:{ERROR}; margin:0 0 0.5rem 0;")>
                        {format!("Error: {msg}. Please try again.")}
                    </p>
                    {request_button(opening_name, do_submit)}
                </div>
            }.into_any()
        }
        RequestStatus::Idle => {
            if queue_closed(REQUESTS_OPEN, FORMSPREE_ENDPOINT) {
                view! {
                    <p style=format!("color:{MUTED}; margin:0;")>
                        "Requests are temporarily closed — check back later."
                    </p>
                }.into_any()
            } else if remaining == 0 {
                view! {
                    <p style=format!("color:{MUTED}; margin:0;")>
                        "You've used both weekly requests. Try again in a few days."
                    </p>
                }.into_any()
            } else {
                view! {
                    <div>
                        {request_button(opening_name, do_submit)}
                        <p style=format!("color:{MUTED}; font-size:0.78rem; margin:0;")>
                            {format!("{remaining} request(s) remaining this week")}
                        </p>
                    </div>
                }.into_any()
            }
        }
    }
}

// ── Style helpers ──────────────────────────────────────────────────────────

/// Content width shared by every panel; cards reflow to one column below it.
const PAGE_MAX_WIDTH: &str = crate::layout::PAGE_MAX_WIDTH;

fn panel_style() -> String {
    format!(
        "display:flex; flex-direction:column; align-items:stretch; gap:12px; \
         width:100%; max-width:{PAGE_MAX_WIDTH};"
    )
}

fn heading_style() -> String {
    format!(
        "color:{ACCENT}; font-size:0.85rem; font-weight:bold; letter-spacing:0.1em; \
         text-transform:uppercase; margin:0;"
    )
}

/// Auto-fill grid: one column on a phone, more as the width allows.
fn card_grid_style(min_card_px: u16) -> String {
    format!(
        "display:grid; grid-template-columns:repeat(auto-fill, minmax(min({min_card_px}px, 100%), 1fr)); \
         gap:12px; align-items:stretch;"
    )
}

fn card_style(selected: bool, prominent: bool) -> String {
    let border = if selected { TEXT } else if prominent { ACCENT } else { BORDER };
    let bg     = if selected { SELECTED } else { PANEL };
    let ring   = if selected { format!("box-shadow:0 0 0 1px {TEXT};") } else { String::new() };
    let pad    = if prominent { "0.8rem 0.9rem" } else { "0.6rem 0.8rem" };
    format!(
        "display:flex; flex-direction:column; align-items:flex-start; gap:0.25rem; \
         width:100%; min-height:44px; padding:{pad}; border:1px solid {border}; {ring} \
         background:{bg}; color:{TEXT}; font-family:{FONT}; text-align:left; cursor:pointer;"
    )
}

fn action_btn_style(enabled: bool) -> String {
    let opacity = if enabled { "1.0" } else { "0.5" };
    format!(
        "background:{BTN_BG}; color:{TEXT}; border:1px solid {ACCENT}; \
         padding:0.5rem 1.5rem; min-height:44px; font-family:{FONT}; \
         font-size:0.9rem; letter-spacing:0.1em; cursor:pointer; \
         text-transform:uppercase; opacity:{opacity};"
    )
}

#[cfg(test)]
mod request_gate_tests {
    use super::*;

    #[test]
    fn queue_is_closed_when_switched_off_or_without_an_endpoint() {
        assert!(!queue_closed(true, Some("https://formspree.io/f/x")));
        assert!(queue_closed(false, Some("https://formspree.io/f/x")));
        assert!(queue_closed(true, None));
        assert!(queue_closed(false, None));
    }
}
