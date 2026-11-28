---
status: done
created: 2026-11-28
depends-on: [01]
built-on: 076f129e8f20
---

# Source Copy and Rename Implementation Plan

**Goal:** Bring the 132-file source tree over under the new crate identity.

**Architecture:** Verbatim copy first, mechanical rename second; file boundaries preserved 1:1 with no merges or splits (R1), no new or duplicate types (R2), generic-bound transport design untouched with no new `dyn` surface (R3); colocated `#[cfg(test)]` blocks move inside their files (R5).

**Tech Stack:** Rust 1.94.1, `grep -rni` parity checks, `cargo make dod-crate airsdk-claude`.

**Content authority:** spec §2 (src set), §3 (rename map), §8 (empty inputs, rename collisions, env/config surface, unix-only code); R1, R2, R3, R5.

---

## Files that change

```
crates/airsdk-claude/src/   — create: verbatim copy of the 132 .rs files (lib.rs, client.rs, config.rs, error.rs, builder.rs, auth.rs, headers.rs, retry.rs, prelude.rs, wire_helpers.rs, test_support.rs, src/bin/, agent/ messages/ models/ types/ transport/) [P1]
crates/airsdk-claude/src/bin/airsdk-claude-agent-testchild.rs   — create: renamed integration-test stand-in binary, still excluded from the package [P2]
crates/airsdk-claude/src/ (50 files containing airsclaude)   — modify: mechanical rename per the §3 spelling table (package, path, bin-name spellings; provider env names such as ANTHROPIC_API_KEY untouched) [P3, P9]
```

## Order of work

### Task 1 — Prove the rename surface is empty, then copy verbatim

**Files:**
- Test `crates/airsdk-claude/src/` — precondition: `grep -rni 'airsdk.claude'` over the target tree returns empty (stub has no items, so the rename cannot collide with existing text) [P14]; case-insensitive pass covers `AirsClaude`/`AIRSCLAUDE` stragglers (§8).

**Change:** Copy the 132 `.rs` files byte-exact, preserving `src/bin/`, all subdirs, `cfg(unix)` gates on `nix`-backed process/session code, and `#![forbid(unsafe_code)]` at `src/lib.rs:41` [P1, P12]; `config.rs` defaults and provider env names stay byte-identical [§8].

**Proof:**
- `src_file_count_is_132` — `find src -name '*.rs' | wc -l` prints `132` and `ls src/` shows the §2 top-level set [P1].
- `no_empty_dir_passes_silently` — every `src/<dir>/` from the source exists; a missing dir fails this task, never passes silently (§8).

**Done when:** `cargo make dod-crate airsdk-claude` passes (stub manifest from plan 01 plus copied sources) and the stack's Definition of Done is green (plus `cargo make deny`, `cargo tree -d`). Commit `feat(airsdk-claude): copy airsclaude 0.2.0 source tree verbatim`.

### Task 2 — Apply the mechanical rename

**Files:**
- Modify the 50 `src/` files containing `airsclaude` [P9] — rewrite every spelling by the §3 table: `airsclaude::`/`airsclaude_` paths (including doctest `use` lines) → `airsdk_claude::`/`airsdk_claude_`; `airsclaude-agent-testchild` → `airsdk-claude-agent-testchild` in the `[[bin]]` name, `exclude` entry, and test-spawn references [P2]; the `airsclaude-transport/` UA literal and its doc line are NOT plain-renamed here (plan 03 replaces them with the ADR 0001 canonical form) [P7].

**Change:** Identity strings only; no API, feature, or behaviour change of any kind (§1, A2); the type-state `Config`/`Builder` API is unchanged so trybuild fixtures keep pinning the same contracts (§8).

**Proof:**
- `no_airsclaude_stragglers` — `grep -rni 'airsclaude'` over the moved tree returns nothing and a second `grep -ri 'openrouter'` pass also returns nothing (control: the same greps over the source tree return the §2/§3 hits) [P1, P2, P9].
- `forbid_unsafe_survives` — `src/lib.rs` still carries `#![forbid(unsafe_code)]` [P12].

**Done when:** `cargo make dod-crate airsdk-claude` passes and the stack's Definition of Done is green (plus `cargo make deny`, `cargo tree -d`, `cargo metadata --format-version 1`). Commit `feat(airsdk-claude): rename crate identity to airsdk-claude`.

---

## Risks

- Riskiest step is Task 2 touching doctest `use` lines: a missed path breaks the `--doc` gate step, which is exactly why the grep-zero checks run before the gate.
- Copy-then-rename keeps rename noise distinguishable from content (§9); hand-porting file by file was rejected for inviting transcription drift the parity check could not separate from rename noise.
- Transport files copy here with a plain rename and are corrected to the canonical text in plan 03; the interim literal is never shipped because plan 03 is in the same set with a hard dependency.

## Proof

- `find src -name '*.rs' | wc -l` → `132`; `grep -rni 'airsclaude'` and `grep -ri 'openrouter'` over the moved tree both empty with the source-tree control hits reproduced; `cargo make dod-crate airsdk-claude` exits 0.

---

## Review findings

- Verdict PASS, no blocking issues (report `.airsstack/handoff/20261128-143347-fc41/16-core-reviewer-p2.md`): 132 files, `airsclaude` only at the two carved plan-03 UA lines (`reqwest_impl.rs:49,55`), new-identity spellings in doctests and bin name, `forbid(unsafe_code)` at `lib.rs:41` and `cfg(unix)` gates intact, no duplicate types.
- Task evidence: baseline 125 hits/50 files → post-rename grep-zero except the two carved lines; `openrouter` empty; `diff -r` vs source shows zero non-rename changed lines; bin/config byte-identical (report `13-core-coder-t1.md`, `15-core-coder-t2.md`). Driver-corroborated: straggler grep hits only the two carved lines, file count 132, bin renamed, forbid line present.
- Gate state after Task 2: rustfmt, clippy `-D warnings`, rustdoc `-D warnings`, 772 unit tests, 83 doctests, `cargo make deny`, `cargo tree -d` all green; `cargo make dod-crate` red only on the 25 missing example mains (plan 05 scope).
- Non-blocking reviewer caveat: parity/R3 spot-judged without the reviewer's own source-tree diff — covered instead by the coder's `diff -r IDENTICAL` evidence at copy time plus driver count corroboration; no action.
- No fix round needed (no blocking set); no second review per the skill.

## Deviations

- 2026-11-28: No per-task commits were made. Parent instruction for this run forbids commit/merge/push; all plan changes are uncommitted in the worktree. Plan "Commit ..." lines are intentionally unfulfilled.
- 2026-11-28: Plan Task 2 "Done when" requires a green `cargo make dod-crate airsdk-claude`. Still red after the rename, solely on the 25 `[[example]]` mains that first land in plan 05 (`cargo fmt -p` "file does not exist" × 25; the testchild bin mismatch cleared as specified once Task 2 renamed the file). Everything else in the gate is green (fmt/clippy/rustdoc/tests/doctests/deny/tree). Same root cause as the plan-01 deviation; gate goes green no earlier than plan 05. No spec/intent/ADR claim disproved.
