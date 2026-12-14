---
status: done
created: 2026-11-28
depends-on: [02]
built-on: 076f129e8f20
---

# Transport Canonical Text Implementation Plan

**Goal:** Hold the moved transport copy to ADR 0001's canonical text.

**Architecture:** One transport copy per crate (ADR 0001 option 1): `Transport` stays the single canonical trait with no shared abstraction (R2), the generic-bound `Transport`/`HttpTransport` design and `ReqwestTransport` handle move unchanged with no new `dyn` surface (R3); no drift check lands here since one copy has nothing to compare (ADR term 2, arrives with `foundation/02`).

**Tech Stack:** Rust 1.94.1, `diff -ru`, `cargo make dod-crate airsdk-claude`.

**Content authority:** spec §4; ADR 0001 Decision terms 1–3 [adrs/0001:49-68]; P7, P15.

---

## Files that change

```
crates/airsdk-claude/src/transport/contract.rs, collect.rs, http_transport.rs   — already exact under rename (plan 02); no further edit, asserted here only
crates/airsdk-claude/src/transport/mod.rs   — modify: take openrouter-rs's "carried in-tree" module-doc sentence
crates/airsdk-claude/src/transport/body.rs, error.rs   — modify: doctest use-line path forms only
crates/airsdk-claude/src/transport/reqwest_impl.rs   — modify: my-app/1.0.0 try_new_with_user_agent prose, try_new doc, CARGO_PKG_NAME-built UA, neutral test literal, default_user_agent_names_this_crate test with the docs/reference comment re-pointed per §4 item 2
```

## Order of work

### Task 1 — Swap the differing lines to the canonical text

**Files:**
- Modify `crates/airsdk-claude/src/transport/mod.rs` — module-doc sentence → the "carried in-tree" form.
- Modify `crates/airsdk-claude/src/transport/body.rs`, `error.rs`, `reqwest_impl.rs` — doctest `use` lines → path form only (`airsdk_claude`).
- Modify `crates/airsdk-claude/src/transport/reqwest_impl.rs` — `try_new_with_user_agent` prose → the `my-app/1.0.0` form; `try_new` doc → canonical; UA construction → `CARGO_PKG_NAME` form (replacing the `airsclaude-transport/` literal at old `:55` [P7]); test literal → neutral; add `default_user_agent_names_this_crate` with its comment re-pointed so "The default UA is built from `CARGO_PKG_NAME`, so it cannot go stale on a rename. This pins the other half — that the name it produces is the one `try_new`'s doc comment promises a caller will see on the wire." [adrs/0001:53-61, P7, P15].

**Change:** The recorded differing lines only; `contract.rs`, `collect.rs`, `http_transport.rs` differ from openrouter-rs's in nothing and are asserted untouched [P7].

**Proof:**
- `default_user_agent_names_this_crate` — asserts the default UA is `airsdk-claude-transport/0.1.0` (probe-built and observed [P7]).
- `constructors_build_a_client` — asserts construction with the neutral literal (P7, openrouter-rs `:240` form).

**Done when:** `cargo make dod-crate airsdk-claude` passes (unit tests plus doctests under the `--doc` step) and the stack's Definition of Done is green (plus `cargo make deny`, `cargo tree -d`). Commit `feat(airsdk-claude): hold transport to ADR 0001 canonical text`.

### Task 2 — Prove only the two name spellings differ

**Files:** none of its own (read-only check over `crates/airsdk-claude/src/transport/` against `/Users/hiraq/Projects/airsstack/openrouter-rs/crates/openrouter-rs/src/transport/` [P15]).

**Change:** No edit; the check from §7 step 2.

**Proof:**
- `transport_diff_is_names_only` — `diff -ru` between the two `src/transport/` dirs shows only the path form (`airsdk_claude`) in doctest `use` lines and the package form (`airsdk-claude`) in the `try_new` doc and UA test assertion (§4 item 3).

**Done when:** the `diff -ru` shows only the two name spellings and the stack's Definition of Done is green (`cargo make dod-crate airsdk-claude`, `cargo make deny`, `cargo tree -d`). No commit (nothing changed).

---

## Risks

- Riskiest step is the comment re-pointing in Task 1: the source comment's `docs/reference/client-and-config.md` clause names an openrouter-rs-only doc path the moved crate has no `docs/reference/` for [P15], so a verbatim carry would be a dangling reference; the §4 item 2 replacement wording is exact and reviewed line by line.
- A body drift beyond the recorded lines fails Task 2's diff rather than being `--accept`ed or normalised; any insta-style body drift is a real behavioural difference (same rule as §6 for snapshots).

## Proof

- `diff -ru` over both `src/transport/` dirs shows only the two name spellings; the UA probe expectation `airsdk-claude-transport/0.1.0` holds [P7]; transport unit tests and doctests pass under the gate.

---

## Review findings

- Verdict PASS, no blocking issues (report `.airsstack/handoff/20261128-143347-fc41/22-core-reviewer-p3.md`): `diff -ru` vs the openrouter-rs reference holds only plan-recorded lines (mod.rs in-tree sentence zero-delta; reqwest_impl.rs my-app prose, `try_new` doc name, `CARGO_PKG_NAME` UA, neutral `test-agent/0.0.0` literal, new UA test with re-pointed comment); `contract.rs`, `collect.rs`, `http_transport.rs` byte-identical upstream; `body.rs`/`error.rs` differ only by the recorded doctest use-line renames (they already had path form after plan 02, so no edit was needed there).
- Task evidence: TDD baseline recorded first (`default_user_agent_names_this_crate` absent, 0 tests run; `constructors_build_a_client` passing on the non-canonical literal), then swap, then both named tests pass; lib tests 769/769, 4 transport doctests, clippy/rustfmt clean, deny + tree green (report `19-core-coder-t1.md`). Task 2 diff check: 7 hunks, all allowed (4 path-form use lines, 2 package-form lines, 1 re-pointed comment); file parity 7/7 (report `21-core-coder-t2.md`). Driver-corroborated the re-pointed-comment hunk and the 7-hunk count.
- Gate state: all green except `cargo make dod-crate`, red only on the 25 missing example mains (plan 05 scope).
- No fix round needed (no blocking set); no second review per the skill.

## Deviations

- 2026-11-28: No per-task commit was made. Parent instruction for this run forbids commit/merge/push; the change is uncommitted in the worktree. The plan "Commit ..." line is intentionally unfulfilled.
- 2026-11-28: Plan Task 1 "Done when" requires a green `cargo make dod-crate airsdk-claude`. Still red after the swap, solely on the 25 `[[example]]` mains that first land in plan 05 (`cargo fmt -p` "file does not exist" × 25). All transport tests/doctests, deny, and tree are green. Same root cause as the plan-01/02 deviations; gate goes green no earlier than plan 05. No spec/intent/ADR claim disproved.
- 2026-11-28: Plan lists `body.rs`/`error.rs` doctest use-line edits under Task 1, but the plan-02 rename had already produced the canonical path forms, so those two files needed no edit (verified: their only diff-vs-upstream hunks are the recorded renames). Fewer edits than listed, same end state; no claim disproved.
