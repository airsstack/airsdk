---
status: done
created: 2026-11-28
depends-on: [02]
built-on: 076f129e8f20
---

# Tests and Fixtures Implementation Plan

**Goal:** Move the integration suite with byte-exact fixtures re-blessed under the rename.

**Architecture:** `tests/` integration files complement but never replace the colocated `#[cfg(test)]` blocks that moved inside their `src/` files (R5); trybuild pins the unchanged type-state `Config`/`Builder` contracts under the new path; the toolchain pin stays `1.94.1` because fixtures assert verbatim rustc diagnostics.

**Tech Stack:** Rust 1.94.1, trybuild (`builder_compile` driver, `TRYBUILD=overwrite`), insta (`messages_snapshot`), tokio full+test-util, mockall, wiremock.

**Content authority:** spec §2 (tests set), §6 (toolchain, trybuild, fixtures), §8 (empty inputs); P4, P2b, P10.

---

## Files that change

```
crates/airsdk-claude/tests/   — create: 17 integration .rs files (16 test files plus the trybuild driver builder_compile.rs), compile_fail/ (3 cases x .rs/.stderr), compile_pass/full_builder.rs [P4]
crates/airsdk-claude/tests/compile_fail/*.stderr (3 files)   — create then re-bless: move byte-exact first, then TRYBUILD=overwrite under the rename since type-state diagnostics name the crate [P10]
crates/airsdk-claude/tests/snapshots/messages_snapshot__snapshot_minimal_request.snap, messages_snapshot__snapshot_request_with_optional_params.snap   — create: bodies byte-identical, only each file's source: metadata line re-pathed (crates/airsclaude/... to crates/airsdk-claude/...) [P2b]
```

## Order of work

### Task 1 — Copy the tests and apply the rename

**Files:**
- Create `crates/airsdk-claude/tests/` — the full §2 set: 20 entries, 17 `.rs`, `compile_fail/` 3×`.rs`/`.stderr`, `compile_pass/full_builder.rs`, `snapshots/` exactly the 2 named snaps (an empty `snapshots/` or a missing fixture fails verification step 1, never passes silently — §8) [P4].
- Modify created test files — mechanical rename including doctest-adjacent `use` lines and the test-spawn references to the renamed `airsdk-claude-agent-testchild` binary [P2].

**Change:** Test placement only; the driver still pins the same 4 cases (two `compile_fail` builder cases, one `compile_fail` request case each for model/max-tokens, one `compile_pass`) [P4].

**Proof:**
- `builder_compile_pins_four_cases` — trybuild driver asserts the 4 recorded cases pass/fail as pinned (written first, seen failing on stale `.stderr`, then passing after re-bless).

**Done when:** `cargo test -p airsdk-claude --test builder_compile` passes and the stack's Definition of Done is green (`cargo make dod-crate airsdk-claude`, `cargo make deny`, `cargo tree -d`). Commit `feat(airsdk-claude): move integration tests and trybuild fixtures`.

### Task 2 — Re-bless the stderr fixtures and re-path the insta metadata

**Files:**
- Modify `crates/airsdk-claude/tests/compile_fail/*.stderr` (3 files) — re-bless with `TRYBUILD=overwrite cargo test -p airsdk-claude --test builder_compile`, then read every resulting diff line by line: a changed message beyond the rename is a user-visible change and fails the move [P10]; `compile_pass/full_builder.rs` moves unchanged [P4].
- Modify `crates/airsdk-claude/tests/snapshots/*.snap` (2 files) — bodies byte-identical, only the `source:` line re-pathed; any body drift is a real behavioural difference and fails the move, never an `--accept` [P4, P2b].

**Change:** Fixture bytes only; no test logic, no API, no behaviour change.

**Proof:**
- `messages_snapshot__snapshot_minimal_request` — asserts the minimal-request body byte-identical to the recorded snap.
- `messages_snapshot__snapshot_request_with_optional_params` — asserts the optional-params body byte-identical to the recorded snap.

**Done when:** `cargo test -p airsdk-claude --test messages_snapshot` passes with unmodified bodies and the stack's Definition of Done is green (`cargo make dod-crate airsdk-claude`, `cargo make deny`, `cargo tree -d`). Commit `feat(airsdk-claude): re-bless trybuild and insta fixtures for the rename`.

---

## Risks

- Riskiest step is the `.stderr` re-bless: `TRYBUILD=overwrite` can launder a real diagnostic change into an accepted fixture, so the line-by-line diff read is the gate, not the overwrite itself; the pin comment in both source toolchains exists because these fixtures assert verbatim rustc diagnostics [P10].
- `rust-toolchain.toml` already pins `1.94.1` identically in this workspace and needs no change; running the re-bless under any other toolchain silently rewrites diagnostics and is forbidden [P10].

## Proof

- trybuild driver passes all 4 pinned cases; both insta snaps pass with byte-identical bodies; `snapshots/` holds exactly the 2 named files; the full `--all-targets` test run is green.

## Review findings

- core-reviewer over the 04+05 diff: PASS, `blocking:` empty — no fix round. Reviewer re-ran `cargo make dod-crate airsdk-claude` (exit 0) and `cargo make deny` (exit 0) plus `builder_compile`/`messages_snapshot` targeted runs, all green.
- `tests/` holds 17 top-level `.rs` files with the trybuild driver pinning the 4 planned cases; `.stderr` diagnostics name `airsdk_claude::` paths; zero `airsclaude` occurrences under `crates/airsdk-claude/`.
- `cargo tree -d` duplicate lines (base64/hashbrown/libc/unicode-width/zerovec families) come from the plan-01 manifest dev-dependencies (wiremock/insta/ratatui) and pre-date this plan; `cargo make deny` is green — not flagged as a finding against this plan.

## Deviations

- 2026-11-28: board row at start read `plan 04 approved` (clean); carried on per the execute rule. No commits created: the `feat(airsdk-claude): ...` commits named in Tasks 1–2 were skipped per the run instruction (do not commit/push); changes stay uncommitted in the working tree.
- 2026-11-28: handoff paths passed on spawn did not reach the child briefs, so briefer/coder/reviewer reports landed at agent-chosen paths (session tree and temp paths) and routed via inline summaries per the protocol's error handling; no content was lost.
