---
status: done
created: 2026-11-28
built-on: 4cb88dc160e4
---

# Book Scaffold and Config Implementation Plan

**Goal:** Erect the claude-only mdBook shell at `book/` with retitled config, kept mermaid assets, plus a SUMMARY covering all 25 chapter slots.

**Architecture:** Root-level `book/` beside `crates/` per the workspace rule; `book.toml` carries the retitle while the mermaid preprocessor block stays intact.

**Tech Stack:** mdBook 0.4.52, mdbook-mermaid 0.16.2, Markdown, JS assets.

**Content authority:** spec §4 (book shape), §2 source inventory [P1][P5][P6][P7].

---

## Files that change

```
book/book.toml        — create retitled config with kept mermaid pipeline
book/mermaid.min.js   — create copy of kept additional-js asset
book/mermaid-init.js  — create copy of kept additional-js asset
book/src/SUMMARY.md   — create claude-only summary listing the 25 entries
```

## Order of work

### Task 1 — Write the retitled book.toml

**Files:**
- Create `book/book.toml` — title, site-url, mermaid preprocessor, additional-js.

**Change:** New config sets `title = "The airsdk Book"` and `site-url = "/airsdk/"`, keeps the `[preprocessor.mermaid]` section verbatim so the 10 mermaid blocks in 8 files keep rendering [P4], and keeps `additional-js = ["mermaid.min.js", "mermaid-init.js"]` verbatim [P5]. No openrouter shelf, no second-provider part, no re-theming beyond the retitle (spec §12 non-goal).

**Proof:** written first, seen failing, then passing —
- `book_toml_retitle` — asserts title and site-url read the new values and no `/claudestacks/` string survives in the file (edge E6).
- `mermaid_pipeline_kept` — asserts the preprocessor section and both additional-js entries match the source keys [P5].

**Done when:** `grep -r claudestacks book/book.toml` exits nonzero and the stack's Definition of Done is green. Commit `docs(book): scaffold claude-only mdBook shell`.

### Task 2 — Move the mermaid JS assets

**Files:**
- Create `book/mermaid.min.js` — kept additional-js asset [P5].
- Create `book/mermaid-init.js` — kept additional-js asset [P5].

**Change:** Both files move beside `book.toml` byte-identical to the source pair; custom JS behaviour survives unchanged.

**Proof:** written first, seen failing, then passing —
- `js_assets_present` — asserts both files exist beside `book.toml` with names exactly matching the `additional-js` entries.

**Done when:** `ls book/mermaid.min.js book/mermaid-init.js` exits 0 and the stack's Definition of Done is green. Commit `docs(book): keep mermaid JS assets beside book.toml`.

### Task 3 — Write the claude-only SUMMARY

**Files:**
- Create `book/src/SUMMARY.md` — summary with the new crate heading and 25 entries.

**Change:** Summary drops the old `airsclaude` section heading name in favour of the new crate name [P6], lists exactly the moved 25 files' entries [P1], and adds no openrouter shelf and no second-provider part. Chapter files do not exist yet, so two-way link resolution is proven later by plan 05 gate 3; this task proves list fidelity only.

**Proof:** written first, seen failing, then passing —
- `summary_lists_all_25` — asserts every one of the 25 [P1] basenames appears exactly once and no entry points outside `claude/`.
- `summary_has_no_second_shelf` — asserts no openrouter or second-provider heading exists.

**Done when:** both checks pass and the stack's Definition of Done is green. Commit `docs(book): write claude-only SUMMARY for 25 chapters`.

---

## Risks

- SUMMARY entries are written before the chapter files land, so a filename deviation in plan 02 breaks link parity; plan 05 gate 3 is the backstop, and plan 02 must record any rename.
- A stale `site-url` or edit URL (edge E6) is a review failure, not a build failure; Task 1 names the exact grep that catches it.
- Not done here: chapter content (plan 02), doctest wiring (plan 03), pages deployment (plan 04), appendix refresh and the full gate run (plan 05).

## Proof

- `grep -rni claudestacks book/` returns zero matches.
- The 25 SUMMARY entries equal the [P1] basename set with no extras.
- `cargo make dod` and `cargo make deny` pass on toolchain 1.94.1 with workspace lints (`unsafe_code = "forbid"`, `unwrap_used` denied, pedantic + nursery clippy).

---

## Review findings

**Reviewer verdict: COMPLIANT, no blocking findings.** Execution started and finished in one run, so status moves approved → done directly.

**Gates re-run green by the reviewer (not trusted from coder reports):**
- `grep -r claudestacks book/book.toml` exits nonzero (zero matches) — Task 1 done-when met.
- `grep -rni claudestacks book/` returns zero matches (exit 1) — Proof gate met. The two preserved basenames containing `airsclaude` (`ch01-00-airsclaude-getting-started.md`, `ch04-00-airsclaude-under-the-hood.md`) do not violate this gate.
- SUMMARY entry count: exactly 25 `claude/...` links, basenames unique, none pointing outside `claude/`.
- `cmp` of the `book/mermaid.min.js` + `book/mermaid-init.js` pair against the source pair: IDENTICAL.
- `cargo make dod` green (fmt-check, clippy, rustdoc, tests, doctests pass).
- `cargo make deny` green (advisories/bans/licenses/sources ok).

**Reviewer handoff:** `.airsstack/handoff/20261128-170514-9403/08-reviewer-batch.md` (seq 08, same session).
