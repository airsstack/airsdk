---
status: done
created: 2026-11-29
built-on: 9061a37b7dba
---

# Old-Home Successor Pointers Implementation Plan

**Goal:** Point each old-home README at its airsdk successor using the canonical crate-name, crates.io, book-link pattern.

**Architecture:** Two per-repo edits, each landing in its owning repo; the spec §4 pattern is the single wording authority, compared per README rather than across READMEs.

**Tech Stack:** Markdown docs in the sibling repos; no Rust code (guideline-rust-guidelines applies at design time only).

**Content authority:** spec §3 criterion 2, §4, §5 edge 3.

---

## Files that change

```
~/Projects/airsstack/claudestacks/README.md      — modify pre-move notice into successor pointer
~/Projects/airsstack/openrouter-rs/README.md     — modify to add airsdk successor pointer
```

## Order of work

### Task 1 — Retire the claudestacks README with its successor pointer

**Files:**
- Modify `~/Projects/airsstack/claudestacks/README.md` — replace the `:3-6` "airsclaude stays here until it moves to airsdk" notice with a retired notice naming `airsdk-claude` plus its crates.io plus book links.

**Change:** The claudestacks README reads as retired with its airsdk crate named as successor in the canonical pattern.

**Proof:**
- `grep -qi "airsdk-claude" ~/Projects/airsstack/claudestacks/README.md && grep -qi "crates.io" ~/Projects/airsstack/claudestacks/README.md && grep -qi "book" ~/Projects/airsstack/claudestacks/README.md && ! grep -qi "stays here until it moves" ~/Projects/airsstack/claudestacks/README.md && echo PASS` returns `PASS`.

**Done when:** The done-check grep returns `PASS` and the Rust Definition of Done stays green (docs-only change; no Rust files touched). Commit `docs: retire README with airsdk-claude successor pointer` in the claudestacks repo.

### Task 2 — Retire the openrouter-rs README with its successor pointer

**Files:**
- Modify `~/Projects/airsstack/openrouter-rs/README.md` — add a retired notice naming `airsdk-openrouter` plus its crates.io plus book links.

**Change:** The openrouter-rs README reads as retired with its airsdk crate named as successor in the canonical pattern.

**Proof:**
- `grep -qi "airsdk-openrouter" ~/Projects/airsstack/openrouter-rs/README.md && grep -qi "crates.io" ~/Projects/airsstack/openrouter-rs/README.md && grep -qi "book" ~/Projects/airsstack/openrouter-rs/README.md && echo PASS` returns `PASS`.

**Done when:** The done-check grep returns `PASS` and the Rust Definition of Done stays green (docs-only change; no Rust files touched). Commit `docs: retire README with airsdk-openrouter successor pointer` in the openrouter-rs repo.

---

## Risks

- Comparing the two READMEs against each other instead of the spec pattern hides drift; each is checked against §4.
- Copying text across repos instead of editing the owning repo violates the per-repo ownership rule; each task commits in its own repo.

## Proof

- Spec §3 criterion 2 holds: both old-home READMEs match the §4 canonical pattern, checked one README at a time.

## Review findings

- core-reviewer verdict: accept. Both done-check greps re-ran PASS in the owning repos.
- Committed per plan in the owning repos: `863a4ff` (claudestacks README), `c9ed16f` (openrouter-rs README). No pushes.

## Deviations

- 2026-11-29: board at start read all six plans `approved` (clean); carried on per skill.
