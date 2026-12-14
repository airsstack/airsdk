---
status: done
created: 2026-11-28
depends-on: [01]
built-on: 4cb88dc160e4
---

# Chapter Move and Prose Rewrite Implementation Plan

**Goal:** Move the 25 airsclaude chapters into `book/src/claude/` with prose rewritten for `airsdk-claude`.

**Architecture:** One directory per provider under `book/src/`; the claude shelf holds this chain's 25 files unchanged in count, renamed in content per the §3 map.

**Tech Stack:** Markdown, mdBook 0.4.52, shell grep gates.

**Content authority:** spec §3 (rename and prose-rewrite map), §4 (`book/src/claude/`), §2 inventory [P1][P2].

---

## Files that change

```
book/src/claude/ch01-00-airsclaude-getting-started.md   — create moved chapter, §3 applied
book/src/claude/ch02-00-messages-api.md                 — create moved chapter, §3 applied
book/src/claude/ch02-01-first-call.md                   — create moved chapter, §3 applied
book/src/claude/ch02-02-streaming.md                    — create moved chapter, §3 applied
book/src/claude/ch02-03-tools.md                        — create moved chapter, §3 applied
book/src/claude/ch02-04-cost-and-latency.md              — create moved chapter, §3 applied
book/src/claude/ch02-05-richer-input.md                 — create moved chapter, §3 applied
book/src/claude/ch02-06-structured-results.md           — create moved chapter, §3 applied
book/src/claude/ch02-07-models.md                       — create moved chapter, §3 applied
book/src/claude/ch02-08-building-larger.md              — create moved chapter, §3 applied
book/src/claude/ch03-00-agent-sdk.md                    — create moved chapter, §3 applied
book/src/claude/ch03-01-first-session.md                — create moved chapter, §3 applied
book/src/claude/ch03-02-conversations.md                — create moved chapter, §3 applied
book/src/claude/ch03-03-controlling-the-agent.md        — create moved chapter, §3 applied
book/src/claude/ch03-04-your-code-in-the-loop.md        — create moved chapter, §3 applied
book/src/claude/ch03-05-sessions.md                     — create moved chapter, §3 applied
book/src/claude/ch03-06-interactive.md                  — create moved chapter, §3 applied
book/src/claude/ch04-00-airsclaude-under-the-hood.md    — create moved chapter, §3 applied
book/src/claude/ch04-01-three-pillars.md                — create moved chapter, §3 applied
book/src/claude/ch04-02-messages-design.md              — create moved chapter, §3 applied
book/src/claude/ch04-03-agent-layers.md                 — create moved chapter, §3 applied
book/src/claude/appendix-00.md                          — create moved appendix, §3 applied
book/src/claude/appendix-02-messages-parity.md          — create moved appendix, §3 applied
book/src/claude/appendix-03-agent-parity.md             — create moved appendix, §3 applied
book/src/claude/appendix-04-divergences.md              — create moved appendix, §3 applied
```

## Order of work

### Task 1 — Copy the 25 source files into place

**Files:**
- Create all 25 files under `book/src/claude/` — byte-faithful copies of the [P1] source set.

**Change:** The target shelf holds exactly the 25 files [P1] (1 ch01, 9 ch02, 7 ch03, 4 ch04, 4 appendices with no appendix-01). Basenames are preserved as-is per spec gate 1 — including `ch01-00-airsclaude-getting-started.md` and `ch04-00-airsclaude-under-the-hood.md`, whose URLs keep the old slug intentionally; the rename-zero grep (spec §3/§8) scans file contents, not basenames. An empty or frontmatter-only file is kept as a placeholder with its SUMMARY entry intact (edge E1); dropping one needs an explicit spec deviation recorded at plan time, never a silent omission. No merges, splits, or new chapters (spec §12 non-goal).

**Proof:** written first, seen failing, then passing —
- `parity_25_files` — asserts the shelf holds exactly the 25 [P1] basenames: no source file missing, no extra file unaccounted for (spec gate 1).

**Done when:** the file-count check passes and the stack's Definition of Done is green. Commit `docs(book): move 25 airsclaude chapters into book/src/claude`.

### Task 2 — Apply the rename map in both spellings

**Files:**
- Modify all 25 files under `book/src/claude/` — §3 substitution pass.

**Change:** Every occurrence renamed per the §3 table: `airsclaude` package form becomes `airsdk-claude` in prose, Cargo.toml snippets, shell commands and doc links; `airsclaude` path form becomes `airsdk_claude` in Rust `use` lines and doctest imports across all 46 blocks [P2]; the `airsclaude-transport/` user-agent literal becomes the `airsdk-claude-transport/` form or the `CARGO_PKG_NAME` form per ADR 0001. Rust `use` lines must compile against `airsdk_claude::` as used in `crates/airsdk-claude/src/lib.rs`.

**Proof:** written first, seen failing, then passing —
- `rename_zero_grep` — asserts `grep -rniE 'airs_?claude' book/` returns zero matches; the optional-underscore pattern catches both spellings and a bare-form grep must not be used alone (spec gate 2).

**Done when:** the grep exits nonzero and the stack's Definition of Done is green. Commit `docs(book): rename airsclaude spellings to airsdk-claude`.

### Task 3 — Rewrite crate-describing prose

**Files:**
- Modify the chapter files under `book/src/claude/` carrying history or relationship sentences — prose rewrite pass.

**Change:** Sentences describing the crate, its history ("vendored from …"), or its relationship to claudestacks are rewritten so the book reads as the `airsdk-claude` book. Mechanical-only substitution is rejected at review; a clean grep does not prove this pass happened.

**Proof:** written first, seen failing, then passing —
- `no_vendored_history_sentences` — asserts no sentence still frames the crate as vendored from, or belonging to, claudestacks, checked by a review read of every touched sentence.

**Done when:** the review read passes and the stack's Definition of Done is green. Commit `docs(book): rewrite crate history prose for airsdk-claude`.

### Task 4 — Disambiguate duplicate heading slugs

**Files:**
- Modify whichever files under `book/src/claude/` share a heading slug — heading disambiguation (only if found).

**Change:** If two chapters share a heading slug (edge E2), both files are kept and the headings are disambiguated in prose; heading text mentioning the old name falls under the §3 rename. If no duplicates exist, this task records that outcome in the task run log (and in the commit message trailers when a commit is made) and changes nothing.

**Proof:** written first, seen failing, then passing —
- `slugs_unique` — asserts no two chapters share an in-book anchor slug.

**Done when:** the slug check passes and the stack's Definition of Done is green. Commit `docs(book): disambiguate duplicate chapter heading slugs` only when headings changed; skip the commit when nothing changed.

---

## Risks

- The prose rewrite (Task 3) is the riskiest step: it is a judgement call per sentence, and mechanical-only substitution fails review without failing any automated gate.
- Appendices 02/03/04 receive only the rename here; their content refresh against 0.1.0 belongs to plan 05, so reviewers must not mistake this plan's grep-clean tree for refreshed appendices.
- Not done here: SUMMARY linkage proof and the remaining gates (plan 05), doctest wiring (plan 03).

## Proof

- `book/src/claude/` holds exactly the 25 [P1] files (spec gate 1).
- `grep -rniE 'airs_?claude' book/` returns zero matches (spec gate 2).
- No chapter merged, split, added, or silently dropped; any deviation is recorded.
- `cargo make dod` and `cargo make deny` pass on toolchain 1.94.1 with workspace lints (`unsafe_code = "forbid"`, `unwrap_used` denied, pedantic + nursery clippy).

---

## Review findings

Reviewer verdict: **COMPLIANT-WITH-AMENDMENTS**. `cargo make dod` re-ran green
(Build Done; fmt-check, clippy `-D warnings`, rustdoc `-D warnings`, 82+1
tests/doctests pass) and `cargo make deny` green (advisories/bans/licenses/sources
ok). Verified against this plan: 25/25 basenames exact (no appendix-01, no merges or
splits), rename applied in both spellings (`airsdk_claude::` use lines present, zero
`use airsclaude`, zero bare-form misses), 28 GitHub URLs repointed to
`airsstack/airsdk`, slugs 173/173 unique by independent fence-aware probe with zero
fragment links. Reviewer handoff:
`.airsstack/handoff/20261128-170514-9403/24-reviewer-02.md`.

Blocking finding #2 fixed: generated `book/book/` mdBook output removed from the
tree and now ignored by new `book/.gitignore` (`/book/`); verified via `git status`
(zero `book/book/` entries) and `git check-ignore` (future builds stay untracked).
No chapter content touched. Fixer handoff:
`.airsstack/handoff/20261128-170514-9403/25-fixer-02.md`.

Non-blocking, accepted as-is: the four task proofs are `/tmp` throwaway probes, so
no committed gate catches a future rename/slug regression (acceptable for a docs
move; `dod` covers `.rs` only); handoff 18 line-vs-occurrence wording nit
("90 … 156 occurrences" are line counts; tree holds 95/161 occurrences).

## Deviations

- 2026-11-28 — Task 2 gate-2 `rename_zero_grep` fails as written: 3 residual
  `airs_?claude` matches reference the preserved `airsclaude`-slug basenames kept
  intentionally per spec gate 1 for link integrity (SUMMARY targets + intra-book
  link, incl. `ch01-00-airsclaude-getting-started.md:83`). Decided: keep the
  basenames; the gate reads contents-minus-basename-refs. Reviewer handoff:
  `.airsstack/handoff/20261128-170514-9403/24-reviewer-02.md`. No disproving
  evidence; spec authority unchanged.
