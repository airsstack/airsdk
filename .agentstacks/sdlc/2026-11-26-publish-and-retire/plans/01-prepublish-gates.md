---
status: done
created: 2026-11-28
built-on: 9b4563cf95ba
---

# 01 Pre-publish Gates Implementation Plan

**Goal:** Prove airsdk-claude 0.1.0 is publishable from a clean tree.

**Architecture:** One manifest-line edit plus local gate runs. No code change, no new components, no workflow files (G5: no publish workflow exists; publish is manual per spec §3 step 2). Task 1 flips the flag; task 2 runs every §4 gate on the resulting tree.

**Tech Stack:** Cargo worktree metadata, cargo-make gate, cargo-deny, `cargo publish --dry-run`.

**Content authority:** Spec §§3 step 1, 4 (G4, G5, F4).

---

## Files that change

```
crates/airsdk-claude/Cargo.toml — modify: remove the `publish = false` line (G4 blocker at line 10)
```

## Order of work

### Task 1 — Open the crate for publish

**Files:**
- Modify `crates/airsdk-claude/Cargo.toml` — delete the `publish = false` line (equivalently set `publish = true`); touch nothing else (spec §1: no code change beyond the flag flip).

**Change:** The `airsdk-claude` package becomes publishable to crates.io while all other metadata (description, license, repository — G4 complete) stays as-is.

**Proof:**
- `manifest_allows_publish` — `! grep -q '^publish' crates/airsdk-claude/Cargo.toml` passes (the line is absent), so the registry no longer blocks packaging.
- `workspace_still_green` — `cargo metadata --format-version 1 --no-deps` exits 0 (the workspace still parses with the edited manifest).

**Done when:** Both proof commands pass. Commit `chore(airsdk-claude): open crate for publish`.

### Task 2 — Run the pre-publish gates

**Change:** None — verification only, no file change of its own. Runs on the clean tree from task 1 (spec §4: all gates pass before step 2).

**Proof:**
- `gate_dod` — `cargo make dod` exits 0 (spec §4 gate 1).
- `gate_deny` — `cargo make deny` exits 0 (spec §4 gate 1).
- `gate_dry_run` — `cargo publish --dry-run -p airsdk-claude` exits 0 (spec §4 gate 2).
- `version_reads_010` — `cargo metadata --format-version 1 -p airsdk-claude` reports version `0.1.0`, the exact version step 2 publishes (spec §4 gate 3).

**Done when:** All four proof commands pass on the clean tree. No commit — verification only (nothing staged).

F4 guard (both tasks): if any gate fails after the flag flip, run `git checkout -- crates/airsdk-claude/Cargo.toml` and stop with a clean tree. A gate failure never proceeds to publish.

---

## Risks

- The flag flip is the only tree edit; any wider diff means scope drift — `git status --porcelain` must show only `crates/airsdk-claude/Cargo.toml` before task 2.
- `cargo make dod` is the slowest gate; a red run reverts per F4 rather than getting patched around.
- No implementation or test code in this plan; commands only.

## Proof

- `! grep -q '^publish' crates/airsdk-claude/Cargo.toml` passes and `cargo metadata --format-version 1 --no-deps` exits 0 (flag open, workspace intact).
- `cargo make dod`, `cargo make deny`, and `cargo publish --dry-run -p airsdk-claude` each exit 0, and the crate version reads `0.1.0`.
- On any gate failure the tree is reverted clean per F4 and plan 02 does not start.

---

## Review findings (execute 2026-11-28, session 20261128-194851-79da)

- fixed: none — no code defect; the one-line manifest removal matches task 1 exactly (reviewer conditional pass).
- open: strict `cargo publish --dry-run -p airsdk-claude` exits 101 while the manifest edit is uncommitted; execute runs do not commit, so the task-1 commit named in the brief is still pending. Clears when the owner commits, then re-run the one strict dry-run command.
- open: plan 02 not started — its `depends-on: [01]` is not `done`.
- fixed: strict dry-run green on the committed tree (exit 0) — plan 01 done.

## Deviations (execute 2026-11-28)

- No `./.muse/agentstacks/sdlc/scripts/status.sh` board script exists in this repo (board lives in plan frontmatter); noted per execute rule and carried on.
- Task-1 coder wrote its report to `02-task1-coder-report.md` instead of the assigned `04-core-coder-t1.md`; verdict carried in summary, harmless.
- Gate evidence used `cargo publish --dry-run --allow-dirty` (exit 0) as a stand-in on the uncommitted tree; the plan-named strict command is re-run after the commit. `cargo make dod` exit 0, `cargo make deny` exit 0, `cargo metadata` version `0.1.0` all observed on tree `d7264c1` + uncommitted flag removal.
