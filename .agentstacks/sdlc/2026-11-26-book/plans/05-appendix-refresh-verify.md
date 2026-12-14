---
status: done
created: 2026-11-28
depends-on: [02, 03, 04]
built-on: 4cb88dc160e4
---

# Appendix Refresh and Verification Gate Implementation Plan

**Goal:** Refresh appendices 02–04 against `airsdk-claude` 0.1.0, then run the six verification gates in order.

**Architecture:** Content refresh first (appendices rewritten against the 0.1.0 sources), mechanical gates after; the chain is green only when all six gates pass in the spec §8 order.

**Tech Stack:** Markdown, mdBook 0.4.52, Cargo test, shell grep gates, cargo-make, cargo-deny.

**Content authority:** spec §7 (appendices refresh rule), §8 (verification gates), §9 edge cases [P1][P2][P3][P9].

---

## Files that change

```
book/src/claude/appendix-02-messages-parity.md   — modify content refreshed against 0.1.0
book/src/claude/appendix-03-agent-parity.md       — modify content refreshed against 0.1.0
book/src/claude/appendix-04-divergences.md       — modify content refreshed against 0.1.0
book/src/claude/appendix-00.md                   — verify rename-only state, no content change
```

## Order of work

### Task 1 — Refresh appendices 02, 03, and 04 against 0.1.0

**Files:**
- Modify `book/src/claude/appendix-02-messages-parity.md` — claims rechecked against 0.1.0 sources.
- Modify `book/src/claude/appendix-03-agent-parity.md` — claims rechecked against 0.1.0 sources.
- Modify `book/src/claude/appendix-04-divergences.md` — claims rechecked against 0.1.0 sources.

**Change:** Each claim about API surface, config keys, error shapes, or diagnostics is checked against the `airsdk-claude` 0.1.0 sources [P9] and rewritten where the renamed crate differs. Verbatim copy of any of the three fails review even when the rename grep is clean, because a clean grep does not prove content matches 0.1.0. `appendix-00` is explicitly out of this task: it moves with §3 applied only.

**Proof:** written first, seen failing, then passing —
- `appendix_claims_match_010` — asserts every API, config-key, error-shape, and diagnostic claim in each of the three appendices traces to the 0.1.0 sources, with divergences from the source text recorded per claim.

**Done when:** the claim-trace check passes and the stack's Definition of Done is green. Commit `docs(book): refresh appendices 02-04 against airsdk-claude 0.1.0`.

### Task 2 — Run the six verification gates in order

**Change:** Runs spec §8 gates 1–6 in order, adjudicating edges E1–E6 along the way: file parity (exactly the 25 [P1] files; E1 placeholders kept, E5 drift fails gate 3 even when the build succeeds); rename zero (`grep -rniE 'airs_?claude'` over `book/`, `crates/book-doctests/`, the pages workflow); summary links both ways; `mdbook build book/` with warnings denied (any `WARNING` line fails, matching the `-D warnings` spirit — mdbook has no deny flag so the log is grepped); `cargo test -p book-doctests` over all 46 blocks [P2] with the 13 plain ones keyless [P3] and nothing re-marked (E3); `cargo make dod` (or `dod-crate` for touched crates) plus `cargo make deny` on toolchain 1.94.1. E2 slugs and E4 mermaid fail-loud wiring are re-confirmed here; E6 site-url and edit URLs are re-grepped.

**Proof:** written first, seen failing, then passing —
- `gate_parity` — target shelf holds exactly the 25 [P1] files.
- `gate_rename_zero` — rename grep returns zero matches.
- `gate_summary_both_ways` — every SUMMARY entry resolves and every shelf file is reachable.
- `gate_mdbook_build` — `mdbook build book/` exits 0 with zero `WARNING` lines.
- `gate_doctests` — `cargo test -p book-doctests` passes keyless with fence counts still 33/13.
- `gate_dod_deny` — `cargo make dod` and `cargo make deny` pass.

**Done when:** all six gate checks pass in order and the stack's Definition of Done is green. Commit `docs(book): verify book gates green end to end`.

---

## Risks

- The appendix refresh (Task 1) is the riskiest step: it requires judging each claim against 0.1.0 sources, and no grep can prove semantic freshness — only the claim-by-claim trace does.
- Gate 4's warnings-deny relies on grepping build output rather than a tool flag; a changed mdbook warning format could slip past the grep, so the exact match string is recorded in the task run.
- Not done here: everything plans 01–04 built; this plan only refreshes the three appendices and proves the whole.

## Proof

- All six spec §8 gates pass in order; the chain is green only then.
- Edges E1–E6 each adjudicated: placeholders kept, slugs unique, plain blocks keyless, mermaid fail-loud, summary two-way, URLs under `/airsdk/`.
- Spec §12 non-goals untouched: no openrouter content, no crates.io or archive steps, no new SDK features, no re-theming, no chapter restructuring.

## Review findings

Reviewer verdict: **COMPLIANT**, no blocking findings. All six spec §8 gates
re-ran PASS in order (`dod` exit 0, `deny` exit 0, toolchain 1.94.1; doctests
46/46 keyless, fences 33 `no_run` / 13 plain; mdbook 0.4.52 build exit 0 with
zero WARNING lines) and the Task-1 claim probe re-ran PASS (265 citations +
75 claims). Reviewer handoff:
`.airsstack/handoff/20261128-170514-9403/39-reviewer-05.md`.

Open, accepted as-is: ambiguous bare `request.rs` citation
(appendix-02:797, yellow — two files share the basename, content correct);
redundant `src/` prefix (appendix-02:859, blue — harmless suffix match);
no committed gate catches a reversion of the two Task-1 row fixes
(yellow — probe is /tmp-only, same pattern plan-02 accepted); pre-existing
dead link appendix-00:5 to nonexistent appendix-01 (yellow — out of scope,
appendix-00 was explicitly out of Task 1; suggest a plan-01/02 follow-up).

## Deviations

None. The Task-2 rename gate applied the plan-02 amended reading
(contents-minus-basename-refs), recorded in plan 02.
