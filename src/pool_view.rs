//! # pool_view.rs — "Random pool" practice mode (UI)
//!
//! Three stages in one screen: **Setup** (side, pool size, Start), **Playing** (one whole opening
//! line per turn: the player plays every one of their moves from the start position and the
//! opponent's replies are the line's book moves) and **Finished** (totals, accuracy, the lines
//! that needed most runs, "New pool" / "Back").
//!
//! The rules live in `pool.rs`. This mode never changes the Learn progress: the session is
//! in-memory only.
//!
//! Safety nets copied from the drill: an `alive` flag cleared in `on_cleanup`, a generation
//! counter checked after the single `await` (the opponent's delay), a re-check that the position
//! in the line and the side to move still match, and input that is ignored on the opponent's turn,
//! so one run can never play a book move twice.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use gloo_timers::future::TimeoutFuture;
use leptos::prelude::*;
use leptos::task::spawn_local;
use shakmaty::{Color, Square};

use crate::layout::{PAGE_MAX_WIDTH, SCREEN_PAD};
use crate::board::FONT;
use crate::game::{GameState, Outcome};
use crate::pool::{collection, clamp_size, line_of, Pool, PoolItem, RunResult, Side, POOL_STREAK, SIZE_PRESETS};
use crate::repertoire::RepertoireNode;
use crate::setup::random_index;
use crate::trainer::{click_matches_node, display_targets, display_to, normalize_castle_target};
use crate::copy_view::CopyBoard;
use crate::trainer_view::{
    btn_style, coords_to_sq, show_good_feedback, display_order, is_light_square, opponent_delay_ms, piece_glyph, ACCENT,
    BORDER, DARK_SQ, GRID_STYLE, HINT_FROM, HINT_TO, LAST_MOVE_FROM, LAST_MOVE_TO, LIGHT_SQ, MUTED,
    SELECTED, TEXT, TRAINER_CSS,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    Setup,
    Playing,
    Finished,
}

fn side_name(side: Side) -> &'static str {
    side.label()
}

/// ("W05", "K7Q2M") for a pooled line: its stable id and drill hash.
fn line_id_and_hash(item: &PoolItem) -> (String, String) {
    line_of(item).map_or(("?".to_string(), String::new()), |l| (l.id(item.color).to_string(), l.hash(item.color)))
}

/// "14 lines left of 20" (and "1 line left of 20").
fn left_text(left: usize, size: usize) -> String {
    format!("{left} {} left of {size}", if left == 1 { "line" } else { "lines" })
}

/// The sentence shown once a run ends.
fn run_result_text(result: Option<RunResult>) -> String {
    match result {
        Some(RunResult::Removed) => {
            format!("✓ Clean run, the {}rd in a row: this line leaves the pool.", POOL_STREAK)
        }
        Some(RunResult::Clean(k)) => format!("✓ Clean run. Streak {k} of {POOL_STREAK}."),
        Some(RunResult::NotClean) => {
            "Line finished, but not clean (a wrong move or a hint): streak back to 0. It stays in the pool.".to_string()
        }
        None => String::new(),
    }
}

#[component]
pub fn PoolScreen(on_back: impl Fn() + 'static + Copy) -> impl IntoView {
    // Setup state
    let stage = RwSignal::new(Stage::Setup);
    let side = RwSignal::new(Side::White);
    let size_text = RwSignal::new("10".to_string());
    let available = Memo::new(move |_| collection(side.get()).len());

    // Session state
    let pool = RwSignal::new(Pool::new(Vec::new()));
    // The line being played: its nodes, how many are played, which side the learner plays.
    let run_nodes = RwSignal::new(Vec::<RepertoireNode>::new());
    let pos = RwSignal::new(0usize);
    let player = RwSignal::new(Color::White);
    let line_tag = RwSignal::new((String::new(), String::new())); // ("Line W05", "K7Q2M")
    let run_done = RwSignal::new(false);
    let run_result = RwSignal::new(Option::<String>::None);
    let game = RwSignal::new(GameState::new());
    let selected = RwSignal::new(Option::<Square>::None);
    let reachable = RwSignal::new(Vec::<Square>::new());
    let last_move = RwSignal::new(Option::<(Square, Square)>::None);
    let hint_active = RwSignal::new(false);
    let feedback = RwSignal::new(Option::<(bool, String)>::None); // (is_success, text)
    let feedback_fading = RwSignal::new(false);
    let feedback_gen = RwSignal::new(0u32);
    let opp_note = RwSignal::new(Option::<String>::None);
    let load_failed = RwSignal::new(false);
    let generation = RwSignal::new(0u32);
    let alive = Arc::new(AtomicBool::new(true));
    {
        let alive = Arc::clone(&alive);
        on_cleanup(move || alive.store(false, Ordering::SeqCst));
    }
    let alive_sv = StoredValue::new(alive);
    let back_sv = StoredValue::new_local(on_back);

    // The player's book move to play now (`None` on the opponent's turn or when the run is over).
    let expected = Memo::new(move |_| {
        if run_done.get() {
            return None;
        }
        let i = pos.get();
        run_nodes.with(|n| n.get(i).cloned()).filter(|n| n.color == player.get())
    });

    // The run reached the end of the line: count it, say how it went, wait for "Next line".
    let complete_run = move || {
        let mut result = None;
        pool.update(|p| result = p.finish_run());
        selected.set(None);
        reachable.set(Vec::new());
        hint_active.set(false);
        run_result.set(Some(run_result_text(result)));
        run_done.set(true);
    };

    // After the player's move (or at the start of a run): if the opponent replies next, play the
    // line's book move after a delay. Exactly one `await`, and a full guard set after it.
    let step = move || {
        let i = pos.get_untracked();
        let Some(node) = run_nodes.with_untracked(|n| n.get(i).cloned()) else { return };
        if node.color == player.get_untracked() {
            return;
        }
        let gen_snap = generation.get_untracked();
        let delay = opponent_delay_ms(feedback.get_untracked().is_some());
        let alive = alive_sv.get_value();
        spawn_local(async move {
            TimeoutFuture::new(delay).await;
            // Leaving the screen disposes the signals below: do nothing then.
            if !alive.load(Ordering::SeqCst) {
                return;
            }
            // Double-move guards: a restart, a second task or an already played move.
            if generation.try_get_untracked() != Some(gen_snap) {
                return;
            }
            if pos.try_get_untracked() != Some(i) {
                return;
            }
            let mut g = game.get_untracked();
            if g.turn() == player.get_untracked() || g.outcome() != Outcome::InProgress {
                return;
            }
            if g.apply_move(node.from, node.to) {
                last_move.set(Some((node.from, display_to(&node))));
                // A correct-move explanation fades by itself; only a wrong/hint banner is cleared.
                if feedback.with_untracked(|f| f.as_ref().is_some_and(|(ok, _)| !*ok)) {
                    feedback.set(None);
                }
                opp_note.set(Some(format!(
                    "{} plays {}: {}",
                    if node.color == Color::White { "White" } else { "Black" },
                    node.san,
                    node.what_trying
                )));
                game.set(g);
                pos.set(i + 1);
                if i + 1 >= run_nodes.with_untracked(|n| n.len()) {
                    complete_run();
                }
            } else {
                load_failed.set(true);
            }
        });
    };

    // Starts the next run (or finishes when the pool is empty).
    let ask_next = move || {
        generation.update(|g| *g += 1);
        selected.set(None);
        reachable.set(Vec::new());
        last_move.set(None);
        hint_active.set(false);
        feedback_gen.update(|g| *g += 1);
        feedback_fading.set(false);
        feedback.set(None);
        opp_note.set(None);
        run_result.set(None);
        run_done.set(false);
        let mut picked: Option<PoolItem> = None;
        pool.update(|p| {
            let mut rng = |n: usize| random_index(n);
            picked = p.next(&mut rng).map(|e| e.item);
        });
        let Some(item) = picked else {
            run_nodes.set(Vec::new());
            stage.set(Stage::Finished);
            return;
        };
        let Some(line) = line_of(&item).filter(|l| !l.nodes.is_empty()) else {
            run_nodes.set(Vec::new());
            load_failed.set(true);
            return;
        };
        let (id, hash) = line_id_and_hash(&item);
        line_tag.set((format!("Line {id}"), hash));
        player.set(item.color);
        game.set(GameState::new());
        pos.set(0);
        run_nodes.set(line.nodes);
        step();
    };

    let start = move || {
        let items = collection(side.get_untracked());
        let avail = items.len();
        let requested = size_text.get_untracked().trim().parse::<usize>().unwrap_or(10);
        let n = clamp_size(requested, avail);
        let mut rng = |k: usize| random_index(k);
        pool.set(Pool::draw(&items, n, &mut rng));
        load_failed.set(false);
        stage.set(Stage::Playing);
        ask_next();
    };

    // The correct book move was played by the player.
    let play_correct = move |state: GameState, target: RepertoireNode| {
        let mut g = state;
        g.apply_move(target.from, target.to);
        selected.set(None);
        reachable.set(Vec::new());
        hint_active.set(false);
        last_move.set(Some((target.from, display_to(&target))));
        opp_note.set(None);
        show_good_feedback(
            feedback,
            feedback_fading,
            feedback_gen,
            alive_sv.get_value(),
            format!("✓ Correct! {}", target.because),
        );
        game.set(g);
        let next = pos.get_untracked() + 1;
        pos.set(next);
        if next >= run_nodes.with_untracked(|n| n.len()) {
            complete_run();
        } else {
            step();
        }
    };

    let on_square_click = move |sq: Square| {
        if stage.get_untracked() != Stage::Playing {
            return;
        }
        let state = game.get_untracked();
        let Some(target) = expected.get_untracked() else { return };
        let color = target.color;
        if state.turn() != color || state.outcome() != Outcome::InProgress {
            return;
        }
        let is_own = |s: Square| matches!(state.piece_at(s), Some((c, _)) if c == color);
        let select = |s: Square| {
            selected.set(Some(s));
            reachable.set(display_targets(&state, s));
        };
        let deselect = || {
            selected.set(None);
            reachable.set(Vec::new());
        };

        let Some(from_sq) = selected.get_untracked() else {
            if is_own(sq) {
                select(sq);
            }
            return;
        };
        if from_sq == sq {
            deselect();
            return;
        }
        let to_sq = normalize_castle_target(&state, from_sq, sq);
        if !state.reachable_squares(from_sq).contains(&to_sq) {
            if is_own(sq) {
                select(sq);
            } else {
                deselect();
            }
            return;
        }

        if click_matches_node(&state, &target, from_sq, sq) {
            play_correct(state.clone(), target);
        } else {
            // Wrong: snap back, show the book move; the run goes on but is no longer clean.
            deselect();
            hint_active.set(true);
            pool.update(|p| p.miss());
            feedback.set(Some((
                false,
                format!(
                    "✗ Not the book move. Play {}: {} (This run is no longer clean; play the line on to the end.)",
                    target.san, target.because
                ),
            )));
        }
    };
    let on_square_click_sv = StoredValue::new_local(on_square_click);

    let on_hint = move || {
        if stage.get_untracked() != Stage::Playing {
            return;
        }
        let Some(target) = expected.get_untracked() else { return };
        if game.get_untracked().turn() != target.color {
            return;
        }
        hint_active.set(true);
        pool.update(|p| p.use_hint());
        feedback.set(Some((
            false,
            format!(
                "💡 Hint: Play {}. {} (This run is no longer clean; this line's streak is back to 0.)",
                target.san, target.because
            ),
        )));
    };

    // Squares: 64 fixed divs whose square follows the board orientation.
    let order = Memo::new(move |_| {
        display_order(player.get()).into_iter().map(|(f, r)| (coords_to_sq(f, r), is_light_square(f, r))).collect::<Vec<_>>()
    });
    let hint_squares = Memo::new(move |_| match expected.get() {
        Some(t) => (Some(t.from), Some(display_to(&t))),
        None => (None, None),
    });
    let make_squares = move || (0..64usize)
        .map(|i| {
            let sq = move || order.with(|o| o[i].0);
            let light = move || order.with(|o| o[i].1);
            let piece = move || game.with(|g| g.piece_at(sq()));
            let bg = move || {
                let s = sq();
                let (hint_from, hint_to) = hint_squares.get();
                let hint_on = hint_active.get();
                let is_lm = last_move.get().map_or(false, |(f, t)| f == s || t == s);
                if hint_on && hint_from == Some(s) {
                    HINT_FROM
                } else if hint_on && hint_to == Some(s) {
                    HINT_TO
                } else if selected.get() == Some(s) {
                    SELECTED
                } else if is_lm {
                    if light() { LAST_MOVE_TO } else { LAST_MOVE_FROM }
                } else if light() {
                    LIGHT_SQ
                } else {
                    DARK_SQ
                }
            };
            view! {
                <div
                    class="sc-sq"
                    role="button"
                    tabindex="0"
                    aria-label=move || format!(
                        "{}: {}",
                        sq(),
                        piece().map_or("empty".to_string(), |(c, r)| format!("{:?} {:?}", c, r))
                    )
                    aria-pressed=move || (selected.get() == Some(sq())).to_string()
                    style=move || format!(
                        "background:{};width:100%;height:100%;min-width:44px;min-height:44px;box-sizing:border-box;display:flex;align-items:center;justify-content:center;font-size:clamp(1.5rem, 5vw, 2.4rem);cursor:pointer;user-select:none;position:relative;",
                        bg()
                    )
                    on:click=move |_| on_square_click_sv.with_value(|cb| cb(sq()))
                    on:keydown=move |ev| {
                        let key = ev.key();
                        if key == "Enter" || key == " " {
                            ev.prevent_default();
                            on_square_click_sv.with_value(|cb| cb(sq()));
                        }
                    }
                >
                    {move || {
                        let p = piece();
                        if p.is_none() && reachable.with(|r| r.contains(&sq())) {
                            view! {
                                <div style="width:12px;height:12px;border-radius:50%;background:rgba(0,0,0,0.25);" />
                            }.into_any()
                        } else {
                            view! { <span>{p.map_or("", |(c, r)| piece_glyph(c, r))}</span> }.into_any()
                        }
                    }}
                </div>
            }
        })
        .collect_view();

    let heading = move || {
        view! {
            <div style="display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:12px;margin-bottom:1rem;">
                <button class="sc-btn" style=btn_style(false) on:click=move |_| back_sv.with_value(|cb| cb())>
                    "← Back"
                </button>
                <h1 style=format!("margin:0;color:{ACCENT};font-size:1.1rem;letter-spacing:0.1em;text-transform:uppercase;font-family:{FONT};")>
                    "Random pool"
                </h1>
            </div>
        }
    };

    // ── Views per stage ─────────────────────────────────────────────────────
    let setup_view = move || {
        let avail = available.get();
        let n_now = clamp_size(size_text.get().trim().parse::<usize>().unwrap_or(10), avail);
        view! {
            <section aria-label="Random pool setup" style="display:flex;flex-direction:column;gap:1rem;">
                <p style=format!("margin:0;color:{TEXT};font-size:0.85rem;")>
                    "Random whole opening lines from the repertoire. You play your side of a line from the start and the opponent answers with the book moves. A clean run is every move right with no hint. Three clean runs in a row remove a line from the pool; a wrong move or a hint ends the run as not clean and puts that line's streak back to 0. This mode does not change your Learn progress."
                </p>
                <div role="group" aria-label="Side" style="display:flex;gap:12px;flex-wrap:wrap;align-items:center;">
                    <span style=format!("color:{MUTED};font-size:0.8rem;text-transform:uppercase;letter-spacing:0.08em;")>"Side"</span>
                    {[Side::White, Side::Black, Side::Both].into_iter().map(|s| {
                        view! {
                            <button
                                class="sc-btn"
                                style=move || btn_style(side.get() == s)
                                aria-pressed=move || (side.get() == s).to_string()
                                on:click=move |_| side.set(s)
                            >
                                {side_name(s)}
                            </button>
                        }
                    }).collect_view()}
                </div>
                <div style="display:flex;gap:12px;flex-wrap:wrap;align-items:center;">
                    <label for="pool-size" style=format!("color:{MUTED};font-size:0.8rem;text-transform:uppercase;letter-spacing:0.08em;")>
                        "Pool size"
                    </label>
                    <input
                        id="pool-size"
                        type="number"
                        min="1"
                        inputmode="numeric"
                        prop:value=move || size_text.get()
                        on:input:target=move |ev| size_text.set(ev.target().value())
                        style=format!("width:5rem;min-height:44px;box-sizing:border-box;background:#1a0e0a;color:{TEXT};border:1px solid {BORDER};padding:0 0.5rem;font-size:1rem;")
                    />
                    {SIZE_PRESETS.into_iter().map(|n| {
                        view! {
                            <button
                                class="sc-btn"
                                style=btn_style(false)
                                on:click=move |_| size_text.set(n.to_string())
                            >
                                {n.to_string()}
                            </button>
                        }
                    }).collect_view()}
                    <button
                        class="sc-btn"
                        style=btn_style(false)
                        on:click=move |_| size_text.set(available.get_untracked().to_string())
                    >
                        "All"
                    </button>
                </div>
                <p role="status" style=format!("margin:0;color:{MUTED};font-size:0.8rem;")>
                    {format!("{avail} lines available. This pool: {n_now}.")}
                </p>
                <div>
                    <button
                        class="sc-btn"
                        style=btn_style(true)
                        disabled=move || available.get() == 0
                        on:click=move |_| start()
                    >
                        "▶ Start pool"
                    </button>
                </div>
            </section>
        }
    };

    let playing_view = move || {
        let squares = make_squares();
        view! {
            // Status: fixed height, so the board never moves.
            <div style="min-height:7.4rem;margin-bottom:0.6rem;">
                <div style="display:flex;justify-content:space-between;gap:12px;flex-wrap:wrap;font-size:0.9rem;margin-bottom:8px;">
                    <span data-testid="pool-left" style=format!("color:{TEXT};font-weight:bold;")>
                        {move || pool.with(|p| left_text(p.left(), p.size()))}
                    </span>
                    <span data-testid="pool-counts" style=format!("color:{ACCENT};")>
                        {move || pool.with(|p| format!("Clean {} · Not clean {}", p.clean, p.not_clean))}
                    </span>
                </div>
                <div
                    role="progressbar"
                    aria-label="Pool progress"
                    aria-valuemin="0"
                    aria-valuemax="100"
                    aria-valuenow=move || pool.with(|p| if p.size() == 0 { 0 } else { ((p.size() - p.left()) * 100 / p.size()) as u32 })
                    style=format!("background:#1a0e0a;height:10px;overflow:hidden;border:1px solid {BORDER};")
                >
                    <div style=move || {
                        let pct = pool.with(|p| if p.size() == 0 { 0 } else { (p.size() - p.left()) * 100 / p.size() });
                        format!("background:{ACCENT};height:100%;width:{pct}%;transition:width 0.3s ease;")
                    } />
                </div>
                <div style="display:flex;align-items:center;gap:0.5rem;margin-top:0.5rem;flex-wrap:wrap;">
                    <span style=format!("color:{MUTED};font-size:0.8rem;")>"Streak"</span>
                    <span role="img" aria-label=move || format!("Streak {} of {}", pool.with(|p| p.current_streak()), POOL_STREAK) style="display:inline-flex;gap:0.3rem;">
                        {(0..POOL_STREAK).map(|i| {
                            view! {
                                <span
                                    data-testid="pool-dot"
                                    data-filled=move || (pool.with(|p| p.current_streak()) > i).to_string()
                                    style=move || {
                                        let on = pool.with(|p| p.current_streak()) > i;
                                        format!(
                                            "display:inline-block;width:12px;height:12px;border-radius:50%;border:1px solid {ACCENT};background:{};",
                                            if on { ACCENT } else { "transparent" }
                                        )
                                    }
                                />
                            }
                        }).collect_view()}
                    </span>
                    <span data-testid="pool-streak" style=format!("color:{TEXT};font-size:0.8rem;")>
                        {move || format!("{} of {}", pool.with(|p| p.current_streak()), POOL_STREAK)}
                    </span>
                    <crate::trainer_view::LineTag
                        testid="pool-line-id"
                        label=Signal::derive(move || line_tag.with(|t| t.0.clone()))
                        hash=Signal::derive(move || line_tag.with(|t| t.1.clone()))
                    />
                </div>
                <p data-testid="pool-prompt" style=format!("margin:8px 0 0 0;color:{TEXT};font-size:0.9rem;")>
                    {move || {
                        if run_done.get() {
                            "Line finished.".to_string()
                        } else if expected.with(|e| e.is_some()) {
                            format!("{} to move: find the book move.", if player.get() == Color::White { "White" } else { "Black" })
                        } else {
                            format!("{} replies…", if player.get() == Color::White { "Black" } else { "White" })
                        }
                    }}
                </p>
            </div>

            // Reserved banner area (fixed height, scrolls inside).
            <div class="sc-banner-slot" style="height:9rem;overflow-y:auto;margin-bottom:12px;box-sizing:border-box;">
                {move || load_failed.get().then(|| view! {
                    <div role="alert" style="background:#491111;color:#ffccd5;border:1px solid #e63946;padding:12px 16px;font-size:0.9rem;">
                        "⚠ Could not load this line. Go back and start a new pool."
                    </div>
                })}
                <div role="status">
                    {move || opp_note.get().map(|msg| view! {
                        <div style=format!("background:#2a1f18;color:{MUTED};border-left:2px solid {ACCENT};padding:0.4rem 0.8rem;margin-bottom:8px;font-size:0.85rem;")>{msg}</div>
                    })}
                    {move || feedback.get().filter(|(ok, _)| *ok).map(|(_, msg)| view! {
                        <div class="sc-fade" data-testid="good-feedback" data-fading=move || if feedback_fading.get() { "true" } else { "false" } style="background:#1b4332;color:#d8f3dc;border:1px solid #52b788;padding:12px 16px;margin-bottom:8px;font-size:0.9rem;line-height:1.4;">{msg}</div>
                    })}
                    {move || run_result.get().map(|msg| view! {
                        <div data-testid="pool-run-result" style=format!("color:{ACCENT};border:1px solid {BORDER};padding:12px 16px;font-size:0.9rem;font-weight:bold;")>{msg}</div>
                    })}
                </div>
                <div role="alert">
                    {move || feedback.get().filter(|(ok, _)| !*ok).map(|(_, msg)| view! {
                        <div style="background:#491111;color:#ffccd5;border:1px solid #e63946;padding:12px 16px;font-size:0.9rem;line-height:1.4;">{msg}</div>
                    })}
                </div>
            </div>

            <div style="max-width:100%;overflow-x:auto;margin-bottom:1rem;">
                <div style=format!("width:fit-content;margin:0 auto;border:3px solid {BORDER};overflow:hidden;")>
                    // `data-book` is a hook for the e2e tests ("e2-e4"): the player's book move now,
                    // empty on the opponent's turn and after the line ends. `data-side` is the
                    // learner's colour.
                    <div
                        style=GRID_STYLE
                        data-testid="pool-board"
                        data-side=move || if player.get() == Color::White { "white" } else { "black" }
                        data-book=move || expected.with(|n| n.as_ref().map(|n| format!("{}-{}", n.from, display_to(n))).unwrap_or_default())
                    >
                        {squares}
                    </div>
                </div>
            </div>

            <div style="display:flex;gap:12px;justify-content:center;flex-wrap:wrap;align-items:center;">
                <button
                    class="sc-btn"
                    style=btn_style(false)
                    disabled=move || expected.with(|n| n.is_none()) || game.with(|g| g.turn() != player.get())
                    on:click=move |_| on_hint()
                >
                    "💡 Hint"
                </button>
                <button
                    class="sc-btn"
                    style=btn_style(true)
                    disabled=move || !run_done.get()
                    on:click=move |_| ask_next()
                >
                    {move || if pool.with(|p| p.is_finished()) { "See results ▶" } else { "Next line ▶" }}
                </button>
            </div>
            <CopyBoard ctx=move || {
                let mut c = crate::trainer::pool_export_ctx(
                    player.get_untracked(),
                    &run_nodes.get_untracked(),
                    pos.get_untracked(),
                );
                c.opening = format!("Random pool: {}", c.opening);
                c
            } />
        }
    };

    let finished_view = move || {
        let (size, clean, not_clean, runs, acc, hardest) = pool.with(|p| {
            let hardest: Vec<(String, u32, u32)> = p
                .hardest(3)
                .iter()
                .map(|e| {
                    let (id, hash) = line_id_and_hash(&e.item);
                    (format!("Line {id} · #{hash}"), e.runs, e.not_clean)
                })
                .collect();
            (p.size(), p.clean, p.not_clean, p.total_runs(), p.accuracy_percent(), hardest)
        });
        view! {
            <section aria-label="Pool finished" style="display:flex;flex-direction:column;gap:12px;">
                <div role="status">
                    <h2 style=format!("margin:0;color:{ACCENT};font-size:1rem;font-family:{FONT};")>"Pool complete"</h2>
                    <p data-testid="pool-summary" style=format!("margin:8px 0 0 0;color:{TEXT};font-size:0.9rem;")>
                        {format!("{size} {} cleared in {runs} runs. Clean {clean} · Not clean {not_clean} · Accuracy {acc}%.", if size == 1 { "line" } else { "lines" })}
                    </p>
                </div>
                {(!hardest.is_empty()).then(|| view! {
                    <div>
                        <h3 style=format!("margin:0 0 0.3rem 0;color:{MUTED};font-size:0.8rem;text-transform:uppercase;letter-spacing:0.08em;font-family:{FONT};")>
                            "Needed most runs"
                        </h3>
                        <ul data-testid="pool-hardest" style=format!("margin:0;padding-left:1.2rem;color:{TEXT};font-size:0.9rem;")>
                            {hardest.into_iter().map(|(label, runs, not_clean)| view! {
                                <li>{format!("{label}: {runs} runs, {not_clean} not clean")}</li>
                            }).collect_view()}
                        </ul>
                    </div>
                })}
                <div style="display:flex;gap:12px;flex-wrap:wrap;">
                    <button class="sc-btn" style=btn_style(true) on:click=move |_| stage.set(Stage::Setup)>"New pool"</button>
                    <button class="sc-btn" style=btn_style(false) on:click=move |_| back_sv.with_value(|cb| cb())>"Back"</button>
                </div>
            </section>
        }
    };

    view! {
        <style>{TRAINER_CSS}</style>
        <div style=format!("max-width:{PAGE_MAX_WIDTH};margin:0 auto;padding:{SCREEN_PAD};box-sizing:border-box;font-family:{FONT};")>
            {heading()}
            {move || match stage.get() {
                Stage::Setup => setup_view().into_any(),
                Stage::Playing => playing_view().into_any(),
                Stage::Finished => finished_view().into_any(),
            }}
        </div>
    }
}
