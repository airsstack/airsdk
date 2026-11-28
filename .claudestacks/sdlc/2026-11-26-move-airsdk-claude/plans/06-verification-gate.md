---
status: done
created: 2026-11-28
depends-on: [01, 02, 03, 04, 05]
built-on: 076f129e8f20
---

# Verification Gate Implementation Plan

**Goal:** Prove file-set parity with a fully green gate.

**Architecture:** Verification runs last and changes nothing: each §7 step is a gate in order (stop on red), mapping one-to-one to the plans that produced the state (01 manifests, 02 sources, 03 transport, 04 tests, 05 examples/docs); full `cargo make dod` runs once before this plan's checks per §7 step 3.

**Tech Stack:** Rust 1.94.1, `grep`, `diff -ru`, `cargo make dod-crate airsdk-claude`, `cargo make deny`, `cargo tree -d`, `cargo metadata`.

**Content authority:** spec §7 (all five steps), §8 (edge cases); P1, P2, P4, P5, P9, P15; R4.

---

## Files that change

```
(none - verification only; every check is read-only except running the test suites)
```

## Order of work

### Task 1 — Prove file-set parity and rename completeness

**Change:** No edit; run §7 step 1: `src/` holds 132 `.rs` files; `tests/` holds the §2 set (17 `.rs`, `compile_fail/` 3×2, `compile_pass/full_builder.rs`, exactly the 2 named snaps); 25 `[[example]]` targets resolve; `grep -rni 'airsclaude'` over the moved tree returns nothing and `grep -ri 'openrouter'` returns nothing (no §4 straggler survives); control: the same greps over the source tree return the §2/§3 hits [P1, P2, P4, P5, P9].

**Proof:**
- `parity_counts_hold` — the three counts (132 / §2 test set / 25 examples) and both empty greps with the source-tree control reproduced (written first as the assertion list, seen failing on any drift, then passing).

**Done when:** all §7 step 1 checks pass and the stack's Definition of Done is green. No commit (nothing changed).

### Task 2 — Prove the transport canonical text and run the full gate

**Change:** No edit; run §7 steps 2–5 in order, stopping on red: `diff -ru` of both `src/transport/` dirs shows only the two name spellings and the `airsdk-claude-transport/0.1.0` UA expectation holds [P7, P15]; `cargo make dod-crate airsdk-claude` exits 0 (fmt-check, clippy `--all-targets --all-features -D warnings`, rustdoc with `RUSTDOCFLAGS="-D warnings"`, tests, doctests) after a full `cargo make dod` [Makefile.toml]; `cargo make deny` exits 0 [deny.toml]; `cargo tree -d` shows no unexpected duplicates and `cargo metadata --format-version 1` succeeds (workspace-DoD additions) [R4].

**Proof:**
- `full_gate_green` — `cargo make dod-crate airsdk-claude` exits 0; zero warnings is enforced by the gate itself (clippy `--all-targets --all-features -D warnings`, rustdoc `RUSTDOCFLAGS="-D warnings"`), so exit 0 asserts fmt, clippy, rustdoc, tests, and doctests all green with no warnings.
- `deny_and_tree_clean` — `cargo make deny` exits 0; `cargo tree -d` reports no unexpected duplicates; `cargo metadata --format-version 1` succeeds.

**Done when:** `cargo make dod-crate airsdk-claude` and `cargo make deny` both pass with `cargo tree -d` / `cargo metadata` clean, and the stack's Definition of Done is green. No commit (nothing changed).

---

## Risks

- This plan's only risk is order: it must run after plans 01–05 complete, which `depends-on` enforces; running it earlier produces failures that prove nothing about the move.
- CI still runs `ubuntu-latest` as today (`.github/workflows/ci.yml:28,64` [P14]); the unix-only `nix` path is exercised there, not on other runners — a platform-specific failure is reported, not normalised.
- Non-goals re-asserted: book move, `airsdk-openrouter`, publish/deprecate/archive, new shared crates, and the `CLAUDE.md` invariant rewording are each owned elsewhere (§1, N, skeleton chain plan 03) and nothing here touches them.

## Proof

- §7 steps 1–5 all green in order; every §8 edge case (empty inputs, duplicate registration, rename collisions, env/config surface, unix-only code, book links, packaging) traced to its owning plan's checks above.

## Review findings

- core-reviewer re-ran every check independently: PASS, `blocking:` none — no fix round. Task 1 parity counts reproduced (132 `src/` `.rs`; 17 tests `.rs`; `compile_fail/` 3×2; `compile_pass/full_builder.rs`; exactly the 2 named snaps; 25 examples; empty `airsclaude`/`openrouter` greps over the moved tree with a non-empty source-tree control). Task 2: full `cargo make dod` exit 0, `cargo make deny` exit 0, `cargo tree -d` / `cargo metadata` clean, `default_user_agent_names_this_crate` green.
- `cargo tree -d` duplicate lines are the pre-existing plan-01 manifest dev-dependency duplicates (wiremock/insta/ratatui families); `deny` is green — not a finding against this plan.
- Nothing in this plan's scope was touched by the review (verification-only, no files changed).

## Deviations

- 2026-11-28: Task 2's shorthand (`diff -ru` of both `src/transport/` dirs "shows only the two name spellings") is stale next to the built reality: the diff additionally carries the ADR-0001 canonical text recorded and reviewed PASS under done plan 03 (mod.rs "carried in-tree" sentence, `my-app/1.0.0` prose, `CARGO_PKG_NAME`-built UA, neutral `test-agent/0.0.0` literal, new `default_user_agent_names_this_crate` test) and specified in spec §4. Command + output: `diff -ru /Users/hiraq/Projects/airsstack/claudestacks/crates/airsclaude/src/transport crates/airsdk-claude/src/transport` (116 lines, hunks listed in the run record). What stands instead: nothing changed — the code is as plan 03 built and reviewed it, and the UA expectation holds (`default_user_agent_names_this_crate` asserts `airsdk-claude-transport/`, passing). No `disproves` set: the spec (§4) agrees with the built code; only this plan's shorthand was stale.
