//! # pool_view.rs — "Random pool" practice mode (UI)
//!
//! Three stages in one screen: **Setup** (side, pool size, Start), **Playing** (one stand-alone
//! position at a time, the player makes the book move) and **Finished** (totals, accuracy, the
//! positions that took most attempts, "New pool" / "Back").
//!
//! The rules live in `pool.rs`. This mode never changes the Learn progress: the session is
//! in-memory only.
//!
//! Safety nets copied from the drill: an `alive` flag cleared in `on_cleanup`, a generation
//! counter checked after the single `await` (the feedback hold), and input that is ignored while
//! the hold runs, so a correct answer can never advance two questions.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use gloo_timers::future::TimeoutFuture;
use leptos::prelude::*;
use leptos::task::spawn_local;
use shakmaty::{Color, Square};

use crate::layout::{PAGE_MAX_WIDTH, SCREEN_PAD};
use crate::board::FONT;
use crate::game::{GameState, Outcome};
use crate::pool::{collection, clamp_size, AnswerResult, Pool, PoolItem, Side, POOL_STREAK, SIZE_PRESETS};
use crate::repertoire::{repertoire_for_color, RepertoireNode};
use crate::setup::random_index;
use crate::trainer::{
    click_matches_node, node_path_hash, display_targets, display_to, line_badge_text, line_ids_through,
    normalize_castle_target,
};
use crate::trainer_view::{
    btn_style, coords_to_sq, display_order, is_light_square, opponent_delay_ms, piece_glyph, ACCENT,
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

/// "Line W05" badge text for a pooled position.
fn line_badge_for(item: &PoolItem) -> String {
    line_badge_text(&line_ids_through(item.color, Some(&item.node_id)))
}

#[component]
pub fn PoolScreen(on_back: impl Fn() + 'static + Copy) -> impl IntoView {
    let rep_white = StoredValue::new(repertoire_for_color(Color::White));
    let rep_black = StoredValue::new(repertoire_for_color(Color::Black));
    let find_node = move |item: &PoolItem| -> Option<RepertoireNode> {
        let find = |r: &crate::repertoire::Repertoire| r.roots.iter().find_map(|n| n.find_node(&item.node_id).cloned());
        if item.color == Color::White {
            rep_white.with_value(find)
        } else {
            rep_black.with_value(find)
        }
    };

    // Setup state
    let stage = RwSignal::new(Stage::Setup);
    let side = RwSignal::new(Side::White);
    let size_text = RwSignal::new("10".to_string());
    let available = Memo::new(move |_| collection(side.get()).len());

    // Session state
    let pool = RwSignal::new(Pool::new(Vec::new()));
    let node = RwSignal::new(Option::<RepertoireNode>::None);
    let orient = RwSignal::new(Color::White);
    let game = RwSignal::new(GameState::new());
    let selected = RwSignal::new(Option::<Square>::None);
    let reachable = RwSignal::new(Vec::<Square>::new());
    let last_move = RwSignal::new(Option::<(Square, Square)>::None);
    let hint_active = RwSignal::new(false);
    let feedback = RwSignal::new(Option::<(bool, String)>::None); // (is_success, text)
    // True while the correct-answer banner is held; input is ignored then.
    let busy = RwSignal::new(false);
    let load_failed = RwSignal::new(false);
    let generation = RwSignal::new(0u32);
    let alive = Arc::new(AtomicBool::new(true));
    {
        let alive = Arc::clone(&alive);
        on_cleanup(move || alive.store(false, Ordering::SeqCst));
    }
    let back_sv = StoredValue::new_local(on_back);

    // Draws the next question (or finishes when the pool is empty).
    let ask_next = move || {
        generation.update(|g| *g += 1);
        busy.set(false);
        selected.set(None);
        reachable.set(Vec::new());
        last_move.set(None);
        hint_active.set(false);
        feedback.set(None);
        let mut picked: Option<PoolItem> = None;
        pool.update(|p| {
            let mut rng = |n: usize| random_index(n);
            picked = p.next(&mut rng).map(|e| e.item.clone());
        });
        let Some(item) = picked else {
            node.set(None);
            stage.set(Stage::Finished);
            return;
        };
        let loaded = find_node(&item).and_then(|n| GameState::from_fen(&n.fen_before).map(|g| (n, g)));
        match loaded {
            Some((n, g)) => {
                orient.set(item.color);
                game.set(g);
                node.set(Some(n));
            }
            None => {
                node.set(None);
                load_failed.set(true);
            }
        }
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

    // The correct move was played.
    let play_correct = move |state: GameState, target: RepertoireNode| {
        let mut g = state;
        g.apply_move(target.from, target.to);
        let mut result = None;
        pool.update(|p| result = p.answer_correct());
        selected.set(None);
        reachable.set(Vec::new());
        hint_active.set(false);
        last_move.set(Some((target.from, display_to(&target))));
        let text = match result {
            Some(AnswerResult::Uncredited) => format!(
                "✓ Correct. (No streak credit: you missed or used a hint on this one.) {}",
                target.because
            ),
            Some(AnswerResult::Removed) => {
                format!("✓ Correct! That was the third in a row: this position leaves the pool. {}", target.because)
            }
            _ => format!("✓ Correct! {}", target.because),
        };
        feedback.set(Some((true, text)));
        game.set(g);
        busy.set(true);

        // One await, one guard point: hold the banner, then move on.
        let gen_snap = generation.get_untracked();
        let alive = Arc::clone(&alive);
        spawn_local(async move {
            TimeoutFuture::new(opponent_delay_ms(true)).await;
            if !alive.load(Ordering::SeqCst) {
                return;
            }
            if generation.try_get_untracked() != Some(gen_snap) {
                return;
            }
            ask_next();
        });
    };

    let on_square_click = move |sq: Square| {
        if stage.get_untracked() != Stage::Playing || busy.get_untracked() {
            return;
        }
        let state = game.get_untracked();
        let Some(target) = node.get_untracked() else { return };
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
            // Wrong: snap back, show the book move, reset this position's streak.
            deselect();
            hint_active.set(true);
            pool.update(|p| p.answer_wrong());
            feedback.set(Some((
                false,
                format!("✗ Not the book move. Play {}: {}", target.san, target.because),
            )));
        }
    };
    let on_square_click_sv = StoredValue::new_local(on_square_click);

    let on_hint = move || {
        if stage.get_untracked() != Stage::Playing || busy.get_untracked() {
            return;
        }
        let Some(target) = node.get_untracked() else { return };
        hint_active.set(true);
        pool.update(|p| p.use_hint());
        feedback.set(Some((
            false,
            format!("💡 Hint: Play {}. {} (This resets the streak for this position.)", target.san, target.because),
        )));
    };

    // Squares: 64 fixed divs whose square follows the board orientation.
    let order = Memo::new(move |_| {
        display_order(orient.get()).into_iter().map(|(f, r)| (coords_to_sq(f, r), is_light_square(f, r))).collect::<Vec<_>>()
    });
    let hint_squares = Memo::new(move |_| match node.get() {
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
                    "Random positions from the repertoire. Play the book move three times in a row to remove a position from the pool. A wrong move or a hint puts its streak back to 0. This mode does not change your Learn progress."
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
                    {format!("{avail} positions available. This pool: {n_now}.")}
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
            <div style="min-height:6.2rem;margin-bottom:0.6rem;">
                <div style="display:flex;justify-content:space-between;gap:12px;flex-wrap:wrap;font-size:0.9rem;margin-bottom:8px;">
                    <span data-testid="pool-left" style=format!("color:{TEXT};font-weight:bold;")>
                        {move || pool.with(|p| format!("{} left of {}", p.left(), p.size()))}
                    </span>
                    <span data-testid="pool-counts" style=format!("color:{ACCENT};")>
                        {move || pool.with(|p| format!("Correct {} · Wrong {}", p.correct, p.wrong))}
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
                        label=Signal::derive(move || pool.with(|p| p.current().map(|e| line_badge_for(&e.item)).unwrap_or_default()))
                        hash=Signal::derive(move || pool.with(|p| {
                            p.current().and_then(|e| node_path_hash(e.item.color, &e.item.node_id)).unwrap_or_default()
                        }))
                    />
                </div>
                <p style=format!("margin:8px 0 0 0;color:{TEXT};font-size:0.9rem;")>
                    {move || {
                        node.get().map_or(String::new(), |n| {
                            format!("{} to move: find the book move.", if n.color == Color::White { "White" } else { "Black" })
                        })
                    }}
                </p>
            </div>

            // Reserved banner area (fixed height, scrolls inside).
            <div class="sc-banner-slot" style="height:9rem;overflow-y:auto;margin-bottom:12px;box-sizing:border-box;">
                {move || load_failed.get().then(|| view! {
                    <div role="alert" style="background:#491111;color:#ffccd5;border:1px solid #e63946;padding:12px 16px;font-size:0.9rem;">
                        "⚠ Could not load this position. Go back and start a new pool."
                    </div>
                })}
                <div role="status">
                    {move || feedback.get().filter(|(ok, _)| *ok).map(|(_, msg)| view! {
                        <div style="background:#1b4332;color:#d8f3dc;border:1px solid #52b788;padding:12px 16px;font-size:0.9rem;line-height:1.4;">{msg}</div>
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
                    // `data-book` is a hook for the e2e tests ("e2-e4"); the Hint button shows the same.
                    <div
                        style=GRID_STYLE
                        data-testid="pool-board"
                        data-book=move || node.with(|n| n.as_ref().map(|n| format!("{}-{}", n.from, display_to(n))).unwrap_or_default())
                    >
                        {squares}
                    </div>
                </div>
            </div>

            <div style="display:flex;gap:12px;justify-content:center;flex-wrap:wrap;align-items:center;">
                <button
                    class="sc-btn"
                    style=btn_style(false)
                    disabled=move || busy.get() || node.with(|n| n.is_none())
                    on:click=move |_| on_hint()
                >
                    "💡 Hint"
                </button>
            </div>
        }
    };

    let finished_view = move || {
        let (size, correct, wrong, asked, acc, hardest) = pool.with(|p| {
            let hardest: Vec<(String, u32, u32)> = p
                .hardest(3)
                .iter()
                .map(|e| {
                    let n = find_node(&e.item);
                    let mv = n.map_or("?".to_string(), |n| {
                        let num = (n.ply + 1) / 2;
                        if n.color == Color::White { format!("{num}.{}", n.san) } else { format!("{num}...{}", n.san) }
                    });
                    (format!("{} · {}", line_badge_for(&e.item), mv), e.asked, e.misses)
                })
                .collect();
            (p.size(), p.correct, p.wrong, p.total_asked(), p.accuracy_percent(), hardest)
        });
        view! {
            <section aria-label="Pool finished" style="display:flex;flex-direction:column;gap:12px;">
                <div role="status">
                    <h2 style=format!("margin:0;color:{ACCENT};font-size:1rem;font-family:{FONT};")>"Pool complete"</h2>
                    <p data-testid="pool-summary" style=format!("margin:8px 0 0 0;color:{TEXT};font-size:0.9rem;")>
                        {format!("{size} positions cleared in {asked} questions. Correct {correct} · Wrong {wrong} · Accuracy {acc}%.")}
                    </p>
                </div>
                {(!hardest.is_empty()).then(|| view! {
                    <div>
                        <h3 style=format!("margin:0 0 0.3rem 0;color:{MUTED};font-size:0.8rem;text-transform:uppercase;letter-spacing:0.08em;font-family:{FONT};")>
                            "Took most attempts"
                        </h3>
                        <ul data-testid="pool-hardest" style=format!("margin:0;padding-left:1.2rem;color:{TEXT};font-size:0.9rem;")>
                            {hardest.into_iter().map(|(label, asked, misses)| view! {
                                <li>{format!("{label}: asked {asked} times, {misses} missed")}</li>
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
