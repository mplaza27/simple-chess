# HANDOFF: chess-tour-opt (implemented by Claude, escalation tier)

Finding: no REVIEW files existed; this was an implementation ticket, so I implemented TASK.md.

## Decisions
- Tour never auto-starts (removed the `tutorial_seen()` Effect in `app.rs`). Also removed the `simple-chess.tutorial.v1` flag, `tutorial_seen`/`mark_tutorial_seen`, the storage helpers and their test: nothing needs "seen" any more.
- "❓ How it works" now toggles an inline panel in `setup.rs` (`#sc-howto-panel`, `aria-expanded`/`aria-controls`, 3-line summary `HOW_IT_WORKS_LINES`, button "Start the guided tour", 44px, square corners, `BORDER`, SP spacing). Starting closes the panel and starts the unchanged tour. Escape closes the panel and refocuses the button; Escape/Done in the tour still return focus to How it works.
- Last tour step text now says "Start the tour again from How it works."
- e2e: removed `seedTutorial`/`tutorialSeen` fixture, `seedTutorialSeen`, `TUTORIAL_KEY` (incl. `shots.spec.ts`). `tutorial.spec.ts`: `open()` goes via the panel; new tests for fresh visit (no overlay, not inert, interactive), panel open/Escape/Enter/aria/44px, reload stays quiet; phone specs (375x800, 390x844, 360x740, 844x390) also check the panel fits.
- CLAUDE.md "Guided Tutorial" updated. README has no tour mention.
- Extra owner request: the drill's bottom `line-done` LineTag (ID, hash, Copy ID) is now the plain text "Finished line" next to "Next Drill Line" (muted 0.85rem, 44px row height, no new reserved space). Top tag and pool tag unchanged. trainer.spec.ts asserts the text and that only one copy-id exists; CLAUDE.md updated.

## Verify
- `cargo test`: 187 passed.
- `FORMSPREE_ENDPOINT=http://127.0.0.1:9/f/tour-test trunk build --release`: ok.
- Playwright (`serve.py` on port 18473, `--retries=0`, full suite) run twice: 270 passed, 270 passed.
- Note: `e2e/node_modules` was missing in this worktree; ran `npm ci` (gitignored).

STATUS: fixed
