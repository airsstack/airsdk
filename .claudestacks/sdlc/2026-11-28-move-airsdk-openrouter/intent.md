---
status: approved
created: 2026-11-28
milestone: foundation/02
---

# Intent: Move openrouter-rs into airsdk-openrouter

## Problem

Move the openrouter-rs crate from openrouter-rs into crates/airsdk-openrouter as a fresh copy with no git history, restarting at version 0.1.0, with its transport held to ADR 0001's terms.

## Affected systems

New `crates/airsdk-openrouter` (from `~/Projects/airsstack/openrouter-rs/crates/openrouter-rs`); root `Cargo.toml`/`Cargo.lock`; `book/src/openrouter/` plus `crates/book-doctests`; transport drift check per ADR 0001; crates.io release.

## Desired outcome

`crates/airsdk-openrouter` 0.1.0 carries the openrouter-rs code under its new name with no old-name occurrences; `cargo make dod` and lints green; transport follows ADR 0001 with the drift check; guides live in `book/src/openrouter/` and compile through `book-doctests`; first release published on crates.io.

## Constraints

Rename-only move: no behavior or API changes beyond what the rename forces; thin client, no cross-provider abstraction; no published airsdk cross-crate deps; toolchain stays pinned at 1.94.1 (trybuild `.stderr` fixtures); workspace gate (`cargo make dod`, clippy pedantic/nursery, `unwrap_used` denied) stays green.

## Non-goals

No `openrouter-cli` or any binary; no endpoints beyond chat completions and models; no archiving of the openrouter-rs repository; no new providers or shared abstractions.
