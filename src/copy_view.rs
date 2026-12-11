//! # copy_view.rs — the "Copy board" button
//!
//! One component for every screen. It sits right-aligned under the screen's button row, uses
//! the trainer button look, copies `export_text(build())` and says "Copied" in a fixed-width
//! `role=status` slot (so nothing jumps) for about 2 s. If both clipboard routes fail it shows
//! the text in a read-only box instead. It never scrolls the page.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use gloo_timers::future::TimeoutFuture;
use leptos::prelude::*;

use crate::export::{export_text, ExportCtx};
use crate::layout::{SP2, SP3};
use crate::trainer_view::{btn_style, MUTED};

/// How long "Copied" stays visible.
const CONFIRM_MS: u32 = 2000;

#[component]
pub fn CopyBoard(
    /// Builds the export context from the screen's current state (called on click, untracked).
    ctx: impl Fn() -> ExportCtx + 'static,
) -> impl IntoView {
    // 0 idle, 1 copied, 2 failed (text box shown)
    let state = RwSignal::new(0u8);
    let shown = RwSignal::new(String::new());
    let generation = RwSignal::new(0u32);
    let alive = Arc::new(AtomicBool::new(true));
    {
        let alive = Arc::clone(&alive);
        on_cleanup(move || alive.store(false, Ordering::SeqCst));
    }
    let build = StoredValue::new_local(ctx);

    let on_click = move |_| {
        let text = build.with_value(|b| export_text(&b()));
        let alive = Arc::clone(&alive);
        let my_gen = generation.get_untracked().wrapping_add(1);
        generation.set(my_gen);
        leptos::task::spawn_local(async move {
            let ok = crate::progress_io::copy_text(&text).await;
            if !alive.load(Ordering::SeqCst) {
                return;
            }
            let _ = shown.try_set(if ok { String::new() } else { text });
            let _ = state.try_set(if ok { 1 } else { 2 });
            if !ok {
                return;
            }
            TimeoutFuture::new(CONFIRM_MS).await;
            // Only the latest click may clear the confirmation.
            if alive.load(Ordering::SeqCst) && generation.try_get_untracked() == Some(my_gen) {
                let _ = state.try_set(0);
            }
        });
    };

    view! {
        <div
            data-testid="copy-board-row"
            style=format!(
                "display:flex;flex-direction:column;align-items:flex-end;gap:{SP2};width:100%;box-sizing:border-box;margin-top:{SP3};"
            )
        >
            <div style=format!("display:flex;align-items:center;justify-content:flex-end;gap:{SP2};")>
                <span
                    role="status"
                    data-testid="copy-board-status"
                    style=format!("display:inline-block;min-width:6rem;text-align:right;font-size:0.85rem;color:{MUTED};")
                >
                    {move || if state.get() == 1 { "Copied" } else { "" }}
                </span>
                <button
                    type="button"
                    class="sc-btn"
                    data-testid="copy-board"
                    aria-label="Copy board to clipboard"
                    title="Copy the opening, the moves, the FEN and a JSON of the board to ask an AI about it"
                    style=btn_style(false)
                    on:click=on_click
                >
                    "Copy board"
                </button>
            </div>
            {move || (state.get() == 2).then(|| view! {
                <textarea
                    readonly
                    aria-label="Board export (copy this text)"
                    data-testid="copy-board-text"
                    rows="8"
                    style=format!(
                        "width:100%;box-sizing:border-box;font-family:inherit;font-size:0.8rem;"
                    )
                    prop:value=move || shown.get()
                ></textarea>
            })}
        </div>
    }
}
