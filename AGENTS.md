# AGENTS.md

This file provides guidance for any coding agent when working with code in this repository.

## Status: active — `airsdk-claude` 0.1.0 published on crates.io

`crates/airsdk-claude` is a published library (Messages API + Agent SDK client) with its book under
`book/`. The old `airsclaude` crate is retired and deleted. `crates/airsdk-openrouter` is the
moved OpenRouter SDK (chat · models), published as `airsdk-openrouter` 0.1.0; only archival of the
old homes is pending:

```text
../openrouter-rs/crates/openrouter-rs/ ─► crates/airsdk-openrouter/ (never published; the
`openrouter-rs` name on crates.io belongs to someone else)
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

- crates.io can't rename a crate, so `airsdk-claude` 0.1.0 was published first, then the old
  `airsclaude` was retired and deleted (done).
- The airsclaude book chapters moved here with the crate (`book/`).
- `openrouter-rs` pins its toolchain exactly because its `trybuild` fixtures assert verbatim rustc
  diagnostics. Keep that pin and the `.stderr` fixtures when it moves.
- claudestacks is archived and openrouter-rs archival is pending; never delete them.

## Commands

The workspace builds and gates through buildl
(`cargo install --locked buildl-cli cargo-deny`; CI pins buildl-cli to 0.3.1):

```bash
buildl test                  # Definition of Done: fmt-check, clippy, rustdoc, tests, doctests (warnings = errors), plus transport-drift
buildl test //:clippy        # a single gate step
buildl build                 # artifacts: book.tgz and the packaged crates
buildl plan                  # what a build would run, and why (runs nothing)
cargo fmt --all              # rewrite formatting in place (the only step that mutates the tree; buildl cannot)
cargo deny check             # supply-chain checks; deliberately not part of the gate
cargo test -p <crate> <path::to::test> [-- --exact]   # one test
```

A run short of `buildl test` counts as iteration, not a green result. The source of truth for the
gate is the `guideline-rust-guidelines` skill. Toolchain 1.94.1. Workspace lints:
`unsafe_code = "forbid"`, `unwrap_used` denied, pedantic + nursery clippy. These are libraries, so
no dist release is planned.

## How work is done

- **The main thread is for discussion only.** Use it to think, discuss and answer questions about
  progress. Delegate every concrete job — editing or writing files, running commands, probes,
  builds, reviews — to subagents, and report their outcome back in the main thread.
- Work goes through the `sdlc-*` chain (intent → design/spec → plan → execute), with
  files under `.agentstacks/sdlc/`. `/sdlc-status` shows the board. Read progress from
  the board, not from this file.
- Conventional Commits, `type(scope): summary`. The scope is the crate name, or `repo` for
  cross-cutting changes. Work on a branch or worktree, never on `main`.
- If this project's status, scope or lane changes, update `.github/profile/README.md` and the
  workspace `README.md` in the org root in the same change.
