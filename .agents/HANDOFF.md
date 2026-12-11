# HANDOFF (Claude escalation, branch agent/chess-ux4-c)

The ticket was an implementation task (no review findings existed), so I implemented all four parts.

## Changes
- **Part 1** `trainer_view.rs`: `level_row` helper; each Learn card shows the current level (`current-level`) plus an "All levels (N)" disclosure (`all-levels-toggle`, aria-expanded/controls, collapsed by default, state kept across progress re-renders). `helpers.ts` gets `expandLevels` / `allLevelsToggle`; `trainer.spec.ts` updated plus a new dropdown test.
- **Part 2** `tutorial_view.rs`: screenshots at 375x800, 390x844, 360x740, 844x390 (kept in `.agents/shots/tour/`, not committed). Found: on a landscape phone the card covered the heading of a tall target and could scroll inside itself. Fixed: tall-target-near-top puts the card at the bottom, compact card padding / max-height under 500px tall, safe-area-aware width, count line 0.8rem. Desktop unchanged. New "Tour on a phone" tests at the four viewports (card inside viewport, buttons >= 44px, no inner scroll, no horizontal scroll, target top not hidden).
- **Part 3** Request flow works. `request-flow.spec.ts` covers: POST body, success, 2/week limit blocks the 3rd, old entries expire, 500 and network error show an alert, keep the button and do NOT consume a slot, free-text request. Closed paths (`REQUESTS_OPEN=false`, unset endpoint) share `queue_closed()`, unit-tested natively (cannot be built into the same e2e bundle). No bug found.
- **Part 4** `GOOD_FEEDBACK_HOLD_MS=7500`, `FEEDBACK_FADE_MS=600`, `good_feedback_phase` (unit-tested), `show_good_feedback` (drill + pool), `.sc-fade` opacity fade, reduced-motion instant. Opponent timing unchanged (1050 ms with a banner, 450 otherwise, one await, guards kept); the opponent move no longer clears a correct explanation (still clears wrong/hint). `feedback-fade.spec.ts` uses page.clock: visible at 7 s, fading at 7.7 s, gone at 8.2 s, replaced instantly by the next move (stale timer does not clear it), board top and scrollY within 1px.
- `CLAUDE.md` updated (levels dropdown, tutorial phone rules, feedback constants, request checks).

## Verify
- `cargo test`: 176 passed.
- `FORMSPREE_ENDPOINT=http://127.0.0.1:9/f/tour-test trunk build --release`: ok.
- `PORT=8321 python3 serve.py`; `BASE_URL=http://127.0.0.1:8321 npx playwright test --retries=0`: 283 passed, twice.

## Notes
- Not tested: the fade's real-time CSS opacity animation (the fake clock does not drive CSS transitions); only the `data-fading` state and DOM removal are asserted.
- `e2e/node_modules` was installed in this worktree (gitignored).

STATUS: fixed
