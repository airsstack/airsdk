---
status: approved
created: 2026-11-26
---

# Roadmap: airsdk foundation

## Vision

The two Rust SDKs that airsstack already ships live in one repository, under the `airsdk-<provider>`
names, behind the shared airsstack gate. `airsclaude` becomes `airsdk-claude` and `openrouter-rs`
becomes `airsdk-openrouter`. Each crate passes `cargo make dod`, is published on crates.io under its
new name, and is documented in one mdBook at the repository root with a part per SDK, whose code
blocks compile against the real crates.

The moves preserve behaviour. What changes is what the rename forces: crate paths, User-Agent
strings, environment variable and binary names, test fixtures, and links. After the moves, the old
homes (claudestacks and openrouter-rs) are archived, never deleted. The org docs then describe
airsdk as the one place for provider SDKs, so the next provider has a clear home and shape to
follow.

## Non-goals

- A cross-provider abstraction, router, agent loop, or any shared "one API for every model" layer.
- New providers (`airsdk-<next>`), including cloud and infrastructure providers. Each one comes when
  real work needs it, under a roadmap or chain of its own.
- New API coverage or behaviour in either SDK beyond what the rename forces.
- Framework bridges (DSPy, LangGraph, Python bindings).
- Deleting claudestacks or openrouter-rs.
