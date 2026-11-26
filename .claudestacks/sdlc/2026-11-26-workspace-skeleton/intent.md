---
status: approved
created: 2026-11-26
spec: skipped
milestone: foundation/01
---

# Intent: Workspace skeleton

## Problem

airsdk has a README, a CLAUDE.md and an approved roadmap, but no Cargo workspace. No chain in
`foundation/01` can produce code that passes the airsstack Definition of Done, because there is
nothing to run `cargo make dod` against, and CI has nothing to gate. The move of airsclaude, the
book and the release would otherwise set up the workspace shape as a side effect of their own
work, mixing infrastructure decisions into the move diff.

A workspace with no member crate does not help: with cargo 1.94.1, every `dod` step fails with
`failed to read crates/*/Cargo.toml` (probe manifest and raw output: `probes/empty-ws.Cargo.toml`,
`probes/empty-ws.out.txt`, recorded 2026-11-26). The skeleton therefore needs one member, and the
author chose an empty `airsdk-claude` stub.

Spec skipped: this copies the workspace shape that claudestacks already runs (same gate, lints,
toolchain and CI pattern) and makes no new design decision.

## Affected systems

- airsdk repository root: workspace manifest, toolchain, formatting, lint policy, cargo-make tasks,
  cargo-deny config, CI workflow.
- New crate `crates/airsdk-claude`, empty.
- `CLAUDE.md`: the Commands section ("None work yet"), the status section's claim that there is no
  Cargo workspace or `Makefile.toml`, and the invariant "No crate depends on another airsdk crate".
- Reference only, not changed: `../claudestacks` (`Cargo.toml`, `Makefile.toml`, `deny.toml`,
  `rust-toolchain.toml`, `rustfmt.toml`, `.github/workflows/ci.yml`) and the agentstacks workspace
  built the same way.

## Desired outcome

- `cargo make dod` and `cargo make dod-crate airsdk-claude` pass on a clean checkout, locally and in
  CI on push to `main` and on pull requests.
- `cargo make fmt` and `cargo make deny` exist and behave as in the other airsstack Rust projects;
  `deny` stays outside `dod`.
- The workspace enforces the shared lint policy (`unsafe_code = "forbid"`, `unwrap_used` denied,
  pedantic + nursery clippy), edition 2024, resolver 3, and the toolchain pinned exactly to 1.94.1
  with `rust-version = "1.94"`, matching claudestacks.
- `crates/airsdk-claude` exists as an empty library with `publish = false`, holding only a crate
  doc comment. The move chain fills it.
- `CLAUDE.md` Commands describes what now runs, with no "none work yet" caveat; its status section
  no longer says there is no workspace; the invariant reads "No *published* crate depends on another
  airsdk crate".

## Constraints

- `Makefile.toml` must agree with the `claudestacks-guideline-rust:rust-guidelines` skill. Where
  they differ, the skill wins.
- Tasks are copied only where airsdk uses them; no claudestacks-specific tasks (plugins, corpus,
  install, book) come across.
- Nothing is published and no crate name is reserved. No `aisdk-*` names.
- No code is copied from airsclaude; that belongs to the move chain (fresh copy, no history).
- Work on a branch; Conventional Commits with crate names or `repo` as scope.

## Non-goals

- Copying airsclaude's code, tests, examples or test-child binary into `airsdk-claude`.
- The transport drift check from ADR 0001; it arrives with the second copy (milestone
  `foundation/02`).
- `book/`, `book-doctests` and the pages workflow; the book chain owns them.
- crates.io publishing and the release workflow; the publish-and-retire chain owns them.
- Updating the org profile and workspace README; the project's status and lane do not change here.
