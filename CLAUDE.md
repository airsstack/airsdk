# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Status: pre-code

The repo was created on 2026-11-20. It now has a Cargo workspace whose only member,
`crates/airsdk-claude`, is an empty, unpublished library with no SDK code. The cargo-make gate
(`Makefile.toml`) and the cargo-deny policy (`deny.toml`) run against it. The code that will move
here still lives in its old homes:

```text
../claudestacks/crates/airsclaude/   ──► crates/airsdk-claude/      (airsclaude 0.2.0 is on crates.io)
../openrouter-rs/crates/openrouter-rs/ ─► crates/airsdk-openrouter/ (never published)
```

## What airsdk is

A collection of thin, provider-specific Rust SDKs, one crate per provider, named `airsdk-<provider>`.
Model providers come first. Cloud and infrastructure providers (for the factory's operate station)
come later.

## Invariants (do not break)

- **Thin clients, not a framework.** No cross-provider abstraction, router, or agent loop. Each
  crate is a typed client for one provider.
- **No *published* crate depends on another airsdk crate.** Shared code is copied until real
  duplication justifies a shared crate, and that is a decision to record first.
- **Add a provider only when real work needs it,** and never wrap a provider that already has a
  maintained Rust SDK (AWS, for one). Integrate with it instead.
- **Nothing is ambient.** A client reads only the keys and settings the caller passed or explicitly
  asked it to read from the environment.
- Never use the `aisdk-*` crate names: that family belongs to another project. `openrouter-rs` on
  crates.io belongs to someone else too.

## Moving the existing SDKs

- crates.io can't rename a crate. Publish `airsdk-claude` first, then deprecate or delete
  `airsclaude` (it has one owner, no reverse dependencies, and few downloads, so deletion is allowed).
- The airsclaude book chapters live in claudestacks (`book/` ch01–04 and appendix 02–04). They move
  here with the crate.
- `openrouter-rs` pins its toolchain exactly because its `trybuild` fixtures assert verbatim rustc
  diagnostics. Keep that pin and the `.stderr` fixtures when it moves.
- Archive claudestacks and openrouter-rs after the moves; never delete them.

## Commands

The workspace uses the airsstack gate shared by every Rust project
(`cargo install --locked cargo-make cargo-deny`):

```bash
cargo make dod                 # Definition of Done: fmt-check, clippy, rustdoc, tests, doctests (warnings = errors)
cargo make dod-crate <crate>   # the same steps scoped with -p
cargo make fmt                 # the only task that rewrites the tree
cargo make deny                # cargo-deny; deliberately not part of dod
cargo test -p <crate> <path::to::test> [-- --exact]   # one test
```

A run short of `cargo make dod` counts as iteration, not a green result. The source of truth for the
gate is the `claudestacks-guideline-rust:rust-guidelines` skill. Toolchain 1.94.1. Workspace lints:
`unsafe_code = "forbid"`, `unwrap_used` denied, pedantic + nursery clippy. These are libraries, so
no dist release is planned.

## How work is done

- **The main thread is for discussion only.** Use it to think, discuss and answer questions about
  progress. Delegate every concrete job — editing or writing files, running commands, probes,
  builds, reviews — to subagents, and report their outcome back in the main thread.
- Work goes through the `claudestacks-sdlc` chain (intent → design/spec → plan → execute), with
  files under `.claudestacks/sdlc/`. `/claudestacks-sdlc:status` shows the board. Read progress from
  the board, not from this file.
- Conventional Commits, `type(scope): summary`. The scope is the crate name, or `repo` for
  cross-cutting changes. Work on a branch or worktree, never on `main`.
- If this project's status, scope or lane changes, update `.github/profile/README.md` and the
  workspace `README.md` in the org root in the same change.
