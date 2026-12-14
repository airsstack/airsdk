---
status: done
created: 2026-11-28
depends-on: [02]
built-on: b5163abc185d
---

# Transport and Drift Check Implementation Plan
**Goal:** The moved transport stands under ADR 0001 canonical text with drift-check guard.
**Architecture:** Rename-only transport copy verified by placeholder diff; a repo script plus CI plus make task enforces future parity.
**Tech Stack:** Rust 1.94.1, `diff` with placeholder substitution, cargo-make task, CI workflow.

---

## Files that change

```
crates/airsdk-openrouter/src/transport/ — modify: doctest use re-pathing, UA test assertion re-point (§4)
scripts/check-transport-drift.sh         — create: placeholder diff of both transport dirs (§4)
Makefile.toml                            — modify: drift-check task wiring (§4)
.github/workflows/ci.yml                — modify: run the drift check in CI (§4)
```

## Order of work

### Task 1 — Re-point the transport identity lines

**Files:** Modify `crates/airsdk-openrouter/src/transport/reqwest_impl.rs` — doctest `use` lines to `airsdk_openrouter::`, `try_new` doc to the `airsdk-openrouter-transport/<version>` form, `default_user_agent_names_this_crate` assertion to the new package form.

**Change:** Transport carries the new crate name through the ADR 0001 `CARGO_PKG_NAME` mechanism; expected wire value `airsdk-openrouter-transport/0.1.0`.

**Proof:** written first, seen failing, then passing — `default_user_agent_names_this_crate` — asserts the default UA starts with `airsdk-openrouter-transport/`; `placeholder_diff_clean` — the two transport dirs diff to nothing after substituting both name spellings.

**Done when:** `cargo test -p airsdk-openrouter transport::` passes and the Definition of Done is green. Commit `feat(airsdk-openrouter): re-point transport identity lines`.

### Task 2 — Add the drift check to script, make, and CI

**Files:** Create `scripts/check-transport-drift.sh` — file-by-file diff of both `src/transport/` dirs after placeholder substitution, failing on any other difference or file-set mismatch. Modify `Makefile.toml` (new task) and `.github/workflows/ci.yml` (run it).

**Change:** Every future transport fix must land in both copies; the check is the enforcer ADR 0001 term 2 requires.

**Proof:** written first, seen failing, then passing — `drift_check_green` — the script exits 0 on the current tree; `drift_check_catches_divergence` — a scratch divergent line in one copy (reverted after) makes it exit non-zero.

**Done when:** `cargo make transport-drift` exits 0 and the Definition of Done is green. Commit `feat(repo): add transport drift check`.

---

## Risks

- Placeholder rule too broad would hide real differences; it covers exactly the two name spellings (§4), and the scratch-divergence proof pins the sensitivity.
- CI workflow edits are easy to typo; the make task lets the same check run locally first.

## Proof

- Placeholder diff of both transport dirs is empty; `default_user_agent_names_this_crate` passes.
- Drift script exits 0 clean and non-zero on injected divergence; CI config parses (workflow runs it).

## Review findings

- approve, blocking: none (review `20-core-reviewer-plan03.md`; reviewer reproduced all proofs first-hand).
- identity re-point: only doc comment + UA-test assertion changed; `concat!(env!("CARGO_PKG_NAME"), ...)` intact, wire value `airsdk-openrouter-transport/0.1.0`.
- drift script covers exactly the two name spellings, fails on other diffs and file-set mismatch; make task + CI step wired.
- open: none.

## Deviations

- none.
