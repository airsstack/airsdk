---
status: done
created: 2026-11-29
built-on: 9061a37b7dba
---

# Worktree CLAUDE.md Moved Wording Implementation Plan

**Goal:** Rewrite the worktree CLAUDE.md so the regroup reads as landed rather than pre-move.

**Architecture:** Single worktree-local edit to the two stale passages; successor naming follows the spec §4 pattern.

**Tech Stack:** Markdown docs in this worktree; no Rust code (guideline-rust-guidelines applies at design time only).

**Content authority:** spec §3 criterion 6.

---

## Files that change

```
CLAUDE.md   — modify openrouter move status and post-move archiving passages
```

## Order of work

### Task 1 — Replace pre-move wording with landed wording

**Files:**
- Modify `CLAUDE.md` — `:8-9` drops "airsdk-openrouter has not moved yet; that code still lives in its old home" for landed wording naming the moved crate; `:42` recasts "Archive claudestacks and openrouter-rs after the moves" from future work to landed state with archival pending.

**Change:** The worktree CLAUDE.md no longer describes the repository or the openrouter move as pre-move.

**Proof:**
- `grep -n "has not moved yet\|still lives in its old home\|after the moves" CLAUDE.md` returns empty.
- The file names `airsdk-openrouter` as moved, with only archival pending.

**Done when:** The `grep` above returns empty and the Rust Definition of Done stays green (docs-only change; no Rust files touched). Commit `docs(repo): mark regroup landed in CLAUDE.md`.

---

## Risks

- Leaving either passage stale keeps the file self-contradictory; both ship in the same change.
- Rewording toward a sibling repo's text instead of the spec pattern causes drift; the spec §4 pattern governs.

## Proof

- Spec §3 criterion 6 holds: neither cited pre-move sentence survives.
- Guard from spec §3 criterion 7 holds: `ls .github/` returns `workflows` only, so no profile page was created in this worktree.

## Review findings

- core-reviewer verdict: accept. Cited grep returns empty; file names `airsdk-openrouter` as moved with only archival pending.
- `cargo make dod` green in worktree; no `.rs` files touched.

## Deviations

- 2026-11-29: board at start read all six plans `approved` (clean); carried on per skill.
