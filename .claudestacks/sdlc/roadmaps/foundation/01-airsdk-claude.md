---
status: done
created: 2026-11-26
---

# Milestone: Workspace and airsdk-claude

## Goal

airsdk has a Cargo workspace that runs the shared airsstack gate (`cargo make dod`, `dod-crate`,
`fmt`, `deny`) locally and in CI, with the shared lint policy and the 1.94.1 toolchain pin. The
airsclaude code lives in `crates/airsdk-claude` under its new name, with its tests, trybuild and
insta fixtures, examples and test-child binary passing the gate. Whether the transport code stays
copied per crate or becomes a shared crate is recorded in an ADR.

The airsclaude book chapters live in `book/src/claude/` of a root mdBook. An unpublished
`book-doctests` crate compiles every Rust block in the book, and a pages workflow publishes the
book. `airsdk-claude` is published on crates.io. `airsclaude` is deprecated or deleted there, and
its README points to the new crate.

## Non-goals

- `airsdk-openrouter` and any openrouter-rs code or docs.
- Archiving claudestacks.
- Messages API or Agent SDK features that airsclaude 0.2.0 does not already have.

## Chains complete

All four foundation/01 chains closed with intent `done` and every plan `done`:
workspace-skeleton, move-airsdk-claude, book, and publish-and-retire (last closed
2026-11-28: airsdk-claude 0.1.0 published, airsclaude 0.1.0/0.2.0 yanked then
deleted — API 404 confirmed).
