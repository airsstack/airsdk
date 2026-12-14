---
status: approved
created: 2026-11-26
sealed: ec36c49651d9
---

# ADR 0001: One transport copy per crate

## Context

Both SDKs moving into airsdk carry their own `transport` module, the HTTP seam: the `Transport`
contract, the `HttpTransport` marker sub-trait (blanket-implemented), a body stream type, a
collector, `TransportError`, and the `reqwest`-backed `ReqwestTransport`. The two copies were
compared with `diff -ru` (claudestacks `6e3a47d`, openrouter-rs `632256a`; raw output in
`evidence/0001/transport.diff`):

| File | Difference |
|---|---|
| `contract.rs`, `collect.rs`, `http_transport.rs` | none |
| `body.rs`, `error.rs` | crate path in one doctest `use` line |
| `mod.rs` | one module-doc sentence: airsclaude says it was vendored from `airs-transport`; openrouter-rs says it is carried in-tree so the crate owns its stack |
| `reqwest_impl.rs` | crate path in two doctest `use` lines; `try_new_with_user_agent` doc prose (airsclaude's names itself as the example UA, openrouter-rs's uses `my-app/1.0.0`); `try_new` doc names the default UA; `try_new` builds the UA from a literal `"airsclaude-transport/"` in airsclaude and from `CARGO_PKG_NAME` in openrouter-rs; the test literal in `constructors_build_a_client`; openrouter-rs alone has the test `default_user_agent_names_this_crate` |

`CLAUDE.md` currently reads: "No crate depends on another airsdk crate. Shared code is copied until
real duplication justifies a shared crate, and that is a decision to record first." The author has
agreed to narrow it to "No *published* crate depends on another airsdk crate", so that the
unpublished `book-doctests` crate of milestone `foundation/01` can dev-depend on every SDK; that
edit lands in the workspace-skeleton chain. Milestone `foundation/01` moves airsclaude now and
`foundation/02` moves openrouter-rs next, so the choice has to be made before the first move fixes
the shape.

## Options considered

1. **Keep one copy per crate.** Each SDK owns `src/transport/`. No new crate, no cross-crate
   dependency, each crate versions on its own. Cost: a fix lands twice, and the copies drift
   unless something checks them. A caller using both SDKs gets two distinct `Transport` traits and
   cannot share one implementation between them.
2. **Extract a published `airsdk-transport` crate.** One copy, one place to fix, one trait for
   callers using both SDKs. Cost: breaks the invariant in its current and its narrowed wording (a
   published SDK would depend on another airsdk crate), adds a third crate to version and release
   in lockstep, and puts a semver promise on a seam that only two crates use today.
3. **One source in the repo, copied into each crate by a script.** One file to edit, no
   dependency. Cost: generated code checked in, a script every contributor must remember, and
   edits made in the wrong copy are silently overwritten. Pointing both crates at one shared file
   with `include!` instead does not work: with cargo 1.94.1 such a crate builds, but
   `cargo package` fails with ``couldn't read `src/../../../shared/x.rs` `` and `failed to verify
   package tarball` (probe and raw output in `evidence/0001/probe-include-outside/`).

## Decision

Option 1, keep one copy per crate, on three terms:

1. **One canonical text.** During the move, airsdk-claude's `src/transport/` takes openrouter-rs's
   text for every differing line: the `mod.rs` sentence, the `try_new_with_user_agent` prose, the
   `CARGO_PKG_NAME`-built default User-Agent, the neutral test literal, and the
   `default_user_agent_names_this_crate` test (its comment loses the openrouter-rs-specific doc
   path). With cargo 1.94.1, a package named `airsdk-claude` at 0.1.0 builds that UA as
   `airsdk-claude-transport/0.1.0` (probe and raw output in `evidence/0001/probe-ua/`). After that,
   the copies differ only in the crate's own name, in two spellings: the path form
   (`airsdk_claude`) in doctest `use` lines, and the package form (`airsdk-claude`) in the
   `try_new` doc and the UA test's assertion.
2. **A drift check.** A CI check compares the two `src/transport/` directories file by file after
   replacing each crate's path form and package form with one placeholder. Any other difference,
   or a file present in only one copy, fails the check. It arrives with the second copy (milestone
   `foundation/02`); with one copy there is nothing to compare.
3. **When to revisit.** Revisit this decision when a third SDK needs the transport, or when two
   separate fixes have each had to be made in both copies. Revisiting means a new ADR that
   supersedes this one.

## Consequences

- No SDK gains an airsdk dependency; the invariant holds in both its current and its narrowed
  wording.
- Every transport fix is made twice, in the same change, and the drift check enforces it.
- airsclaude's literal default User-Agent (`airsclaude-transport/<ver>`) is replaced by the
  `CARGO_PKG_NAME` form; the wire value changes anyway because the crate is renamed.
- Callers using both SDKs implement a custom transport once per SDK.
- The drift check is one more CI step to maintain, and its placeholder rule covers exactly the two
  name spellings, so that it does not hide real differences.
