---
status: approved
created: 2026-11-26
---

# Milestone: airsdk-openrouter

## Goal

The openrouter-rs code lives in `crates/airsdk-openrouter` under its new name, and every occurrence
of the old name is gone: crate paths, the User-Agent literals and the test that asserts them, the
trybuild `.stderr` fixtures, doctests and examples. It passes `cargo make dod` with the workspace
gate and lints, and follows the transport ADR from milestone 01. Its guides live in
`book/src/openrouter/` and compile through `book-doctests`. `airsdk-openrouter` has its first
release on crates.io.

## Non-goals

- `openrouter-cli` or any binary.
- Endpoints beyond chat completions and models.
- Archiving the openrouter-rs repository.
