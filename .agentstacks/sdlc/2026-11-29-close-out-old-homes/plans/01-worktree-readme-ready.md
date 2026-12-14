---
status: done
created: 2026-11-29
built-on: 9061a37b7dba
---

# Worktree README Ready Vocabulary Implementation Plan

**Goal:** Mark both airsdk crates Ready with one status vocabulary across the worktree README banner, table, diagram.

**Architecture:** Single worktree-local edit touching the three drifted zones together so banner, table, diagram share one vocabulary; the canonical successor pattern comes from the spec, not from sibling files.

**Tech Stack:** Markdown docs in this worktree; no Rust code (guideline-rust-guidelines applies at design time only).

**Content authority:** spec §3 criterion 4, §4, §5 edge 6, §6 breakable rule.

---

## Files that change

```
README.md   — modify banner, crate table, move diagram to Ready vocabulary
```

## Order of work

### Task 1 — Rewrite banner, table, diagram with one Ready vocabulary

**Files:**
- Modify `README.md` — banner `:6-7` drops "still lives in its current repo until it moves"; table `:12-16` replaces "Moving here" plus the "Planned" `<next>` row with Ready rows for both crates; diagram `:40-45` marks the openrouter arrow done like the airsclaude arrow at `:43`.

**Change:** The README describes both crates as landed using the `Ready` vocabulary in all three zones, each crate row naming its successor per the §4 canonical pattern (crate name plus crates.io plus book links).

**Proof:**
- `grep -rn "Moving here" README.md` returns empty.
- Every crate row in `README.md:12-16` uses the `Ready` vocabulary.

**Done when:** `grep -rn "Moving here" README.md` returns empty and the Rust Definition of Done stays green (docs-only change; no Rust files touched). Commit `docs(repo): mark both crates Ready in README`.

---

## Risks

- Editing only one zone reintroduces banner/table/diagram drift; all three ship in the same change.
- Copying wording from a sibling repo instead of the spec pattern causes drift; the spec §4 pattern is the single authority.

## Proof

- Breakable rule from spec §6 holds: the `grep` above is empty and every crate row reads `Ready`.
- Guard from spec §3 criterion 7 holds: `ls .github/` returns `workflows` only, so no profile page was created in this worktree.

## Review findings

- core-reviewer verdict: accept. All plan proofs re-ran green (grep "Moving here" empty, both crate rows Ready, `<next>` row gone, banner/diagram landed).
- `cargo make dod` green in worktree (161s, 119 doctests passed, 0 failed); no `.rs` files touched.

## Deviations

- 2026-11-29: board at start read all six plans `approved` (clean); carried on per skill.
- 2026-11-29: crates.io existence of `airsdk-openrouter` 0.1.0 not independently verifiable from here (`curl https://crates.io/crates/airsdk-openrouter` → 403, network-blocked); Ready row uses the crates.io link pattern per spec §4 with the in-tree 0.1.0 version.
