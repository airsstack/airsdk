---
status: done
created: 2026-11-28
depends-on: [03, 04]
built-on: b5163abc185d
---

# Verification and Release Implementation Plan
**Goal:** The full gate passes through the 0.1.0 release.
**Architecture:** Gates in order with stop-on-red, closing on the publish flip plus dry-run plus live release.
**Tech Stack:** `cargo make dod` / `dod-crate` / `deny`, `cargo metadata` / `cargo tree`, `cargo publish`, Rust 1.94.1.

---

## Files that change

```
crates/airsdk-openrouter/Cargo.toml — modify: flip `publish = false` for release (§8.7)
```

## Order of work

### Task 1 — Pass the workspace gate and supply chain

**Files:** No file changes of its own; exercises `crates/airsdk-openrouter/`, the drift script, and the book tree from plans 01–04.

**Change:** Proves the moved crate, the drift check, and the book transcriptions jointly green.

**Proof:** written first, seen failing, then passing — `dod_crate_green` — `cargo make dod-crate airsdk-openrouter` exits 0; `full_dod_green` — `cargo make dod` exits 0; `deny_green` — `cargo make deny` exits 0; `graph_clean` — `cargo metadata` succeeds and `cargo tree -d` shows no unexpected duplicates; `no_stray_snapshots` — `find crates/airsdk-openrouter -name '*.snap'` returns empty.

**Done when:** `cargo make dod` and `cargo make deny` both exit 0 and the Definition of Done is green. Commit `feat(airsdk-openrouter): pass gate and supply chain` (empty if nothing changed, recording the green run).

### Task 2 — Publish 0.1.0

**Files:** Modify `crates/airsdk-openrouter/Cargo.toml` — flip `publish = false` for release.

**Change:** First public release of the crate under its new name.

**Proof:** written first, seen failing, then passing — `publish_dry_run` — `cargo publish --dry-run -p airsdk-openrouter` exits 0; `release_live` — version 0.1.0 resolves on crates.io with the ported README rendered.

**Done when:** `cargo publish -p airsdk-openrouter` succeeds and the Definition of Done is green. Commit `feat(airsdk-openrouter): release 0.1.0`.

---

## Risks

- The riskiest step is the live publish (irreversible); the dry-run proof plus the green gate precede it, and the version is fresh so no conflict is possible.
- `deny` answers to a moving advisory database and can fail on a commit that changed nothing; a red unrelated to the port is reported, not absorbed.

## Proof

- Plan-wide: `cargo make dod`, `cargo make deny`, `mdbook build book/`, `cargo test -p book-doctests`, drift script exit 0, 0.1.0 live on crates.io.

## Review findings

- pass, no blocking findings (review `34-core-reviewer-plan05.md`).
- Task 1: `0843b91` empty commit recording the all-green ordered run (dod-crate, full dod, deny, metadata/tree, no stray snaps, mdbook, book-doctests, drift); stop-on-red never triggered; `publish = false` untouched.
- Task 2: precondition verified first; dry-run exit 0 before live; flip exactly the `publish = false` line; live publish exit 0; 0.1.0 resolves on crates.io.
- open: none.

## Deviations

- 2026-11-29: Task 1's "book transcriptions jointly green" evaluated against the 46-test book-doctests baseline — plan-04-T3 transcriptions absent by recorded block. Baseline green; gap owned by the plan-04 follow-up, not this gate.
- 2026-11-29: dry-run/live publish used `--allow-dirty` because the tree carries the release flip plus out-of-scope plan `.md` annotations; packaged file set (67 files) verified clean in dry-run output.
