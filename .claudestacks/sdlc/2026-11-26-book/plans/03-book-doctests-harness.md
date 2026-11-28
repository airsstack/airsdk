---
status: done
created: 2026-11-28
depends-on: [02]
built-on: 4cb88dc160e4
---

# Book Doctests Harness Implementation Plan

**Goal:** Add the unpublished `book-doctests` crate compiling every one of the 46 Rust blocks.

**Architecture:** A test-only workspace member outside `book/` (so `mdbook build` never copies it) dev-depending on `airsdk-claude`; the 46 book blocks are its unit tests per the unit-test-mandate reading in spec §11.

**Tech Stack:** Rust 1.94.1, Cargo, `airsdk-claude` 0.1.0 as dev-dependency.

**Content authority:** spec §5 (book-doctests mechanics), §11 (unit-test-mandate) [P2][P3][P9], ADR 0001.

---

## Files that change

```
crates/book-doctests/Cargo.toml   — create unpublished crate manifest
crates/book-doctests/src/lib.rs   — create harness wiring the 46 blocks
```

## Order of work

### Task 1 — Create the unpublished crate manifest

**Files:**
- Create `crates/book-doctests/Cargo.toml` — manifest with `publish = false` and a dev-dependency on `airsdk-claude` 0.1.0.

**Change:** New manifest declares the crate unpublished and never published, dev-depending on `airsdk-claude` 0.1.0 [P9]. No root `Cargo.toml` edit is needed: workspace `members = ["crates/*"]` (root `Cargo.toml:3`) picks the crate up automatically. Per ADR 0001's narrowed invariant ("no *published* crate depends on another airsdk crate") this dependency is allowed only because `book-doctests` is unpublished.

**Proof:** written first, seen failing, then passing —
- `manifest_unpublished` — asserts `publish = false` is present and the dev-dependency names `airsdk-claude` 0.1.0.
- `workspace_picks_up_crate` — asserts `cargo metadata` lists `book-doctests` with no root manifest edit.

**Done when:** both checks pass and the stack's Definition of Done is green. Commit `test(book): add unpublished book-doctests crate manifest`.

### Task 2 — Wire all 46 blocks with marks kept as-is

**Files:**
- Create `crates/book-doctests/src/lib.rs` — harness compiling every Rust block from the moved chapters.

**Change:** The harness compiles all 46 Rust blocks [P2] by hand-transcribing them into `src/lib.rs` doc comments, preserving the 33 `no_run` / 13 plain fence marks exactly as they stand in the chapters: the 33 `no_run` blocks are compiled but not executed, and the 13 plain blocks are compiled and run keyless with 0 network [P3] (none of the 13 performs I/O against list L — asserted by auditing the 13 plain-block bodies against the 18-token list L, spec §5; the adjudicated non-network uses — `serde_json::Value::get` accessors, in-process channel send — stay untouched). No block is re-marked, split, or annotated to dodge a failure (edge E3); a failing block is fixed in the prose or the code it shows. The 46 blocks are this crate's colocated unit tests under the unit-test-mandate reading (spec §11).

**Proof:** written first, seen failing, then passing —
- `marks_unchanged_33_13` — asserts the chapter sources still fence exactly 33 `rust,no_run` and 13 plain `rust` blocks: nothing re-marked.
- `plain_13_run_keyless` — asserts `cargo test -p book-doctests` executes the 13 plain blocks with no credentials and no network (edge E3), with no-network asserted by the 18-token list-L audit (spec §5), not by sandboxing or inspection alone.
- `all_46_blocks_compiled` — asserts every block compiles; a compile failure fails the gate rather than earning a re-mark.

**Done when:** `cargo test -p book-doctests` passes keyless and the stack's Definition of Done is green. Commit `test(book): wire 46 Rust blocks into book-doctests`.

---

## Risks

- The keyless-CI property (edge E3) rests on the [P3] sweep of current sources; if plan 02's prose rewrite introduces a network call into a plain block, this plan's `plain_13_run_keyless` fails and the fix belongs in the prose, never in a re-mark.
- The harness must live outside `book/` (spec §4 layout); placing it under `book/` would leak it into the published site via `mdbook build`.
- Not done here: chapter content (plan 02), pages deployment (plan 04), appendix refresh and the full gate run (plan 05).

## Proof

- `cargo test -p book-doctests` compiles all 46 blocks [P2] and runs the 13 plain ones keyless with 0 network [P3] (spec gate 5).
- Fence counts remain exactly 33 `no_run` plus 13 plain: no block re-marked.
- `cargo make dod` and `cargo make deny` pass on toolchain 1.94.1 with workspace lints (`unsafe_code = "forbid"`, `unwrap_used` denied, pedantic + nursery clippy).

## Review findings

Reviewer verdict: COMPLIANT-WITH-AMENDMENTS. Full DoD green plus `cargo make deny` green
(re-ran by reviewer). Corroborated: 46 chapter blocks (33 `no_run` / 13 plain) vs 46 harness
blocks — 46/46 marks identical in order, 46/46 bodies byte-identical; 13 plain blocks run
keyless with zero network-token hits; `cargo test -p book-doctests` 46 passed / 0 failed.
Plan drift: manifest carries 6 extra workspace-pinned dev-deps (`tokio`, `futures-util`,
`futures-core`, `serde_json`, `async-trait`, `tempfile`) plus an explicit `[lib] path`
section beyond the plan text — functionally required to compile the transcribed blocks, no
code change needed. Non-blocking code notes per report: 1 yellow (throwaway proof checks
unguarded, nothing re-runs them) + 1 blue (explicit `[lib] path` nit, folded into the same
amendment). Reviewer handoff: `.airsstack/handoff/20261128-170514-9403/32-reviewer-03.md`.

## Deviations

### 2026-11-28 — Manifest scope amendment

Plan text named only `publish = false` + the `airsdk-claude` dev-dep; the shipped manifest
adds an explicit `[lib] path = "src/lib.rs"` section and 6 workspace-pinned dev-deps
(`tokio`, `futures-util`, `futures-core`, `serde_json`, `async-trait`, `tempfile`) required
to compile the transcribed blocks. Decided: keep, functionally required. No disproves.
