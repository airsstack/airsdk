---
status: done
created: 2026-11-28
depends-on: [01]
built-on: 9b4563cf95ba
---

# 02 Release and Retire Implementation Plan

**Goal:** Make airsdk-claude 0.1.0 installable from crates.io while retiring airsclaude.

**Architecture:** Owner-gated manual sequence from the clean green tree plan 01 leaves behind: publish, then yank, then delete, back-to-back in one owner sitting (spec §3 steps 2–4). The crates.io API is the visibility gate between publish and yank (F3); yanked-before-delete is the ordering guard (F1, F2). No tree edit anywhere in this plan.

**Tech Stack:** `cargo publish`, `cargo yank`, crates.io REST API via `curl` with an explicit `User-Agent` (bare `curl` gets HTTP 403 per G1).

**Content authority:** Spec §§3 steps 2–4, 4, 5 (G1, G2, G3, F1, F2, F3, F4, E2, E4).

---

## Files that change

None — commands only. No tree edit in any task.

## Order of work

### Task 1 — Publish airsdk-claude 0.1.0 (owner)

**Change:** None in the tree; registry-side effect only. Preconditions: plan 01 green, `git status --porcelain` empty (clean tree per spec §3 step 2 and F4), crate version `0.1.0` (spec §4 gate 3). The owner account must hold the credentials at run time (E4: only full-rights owners may delete; publish likewise needs the owner token).

**Proof:**
- `publish_accepted` — `cargo publish -p airsdk-claude` exits 0.
- `api_visibility_010` — `GET /api/v1/crates/airsdk-claude` shows version `0.1.0` (G3: the name is currently free, so 0.1.0 must appear).

F3 rule: until visibility confirms, `airsclaude` stays untouched. On timeout (publish returned ok but 0.1.0 never visible), retry or re-run this task; never proceed to task 2 blind.

**Done when:** `cargo publish -p airsdk-claude` exits 0 and the API shows 0.1.0. No commit (no tree change; registry-side effect only).

### Task 2 — Yank every airsclaude version (owner)

**Change:** None in the tree; registry-side effect only. Precondition: task 1 visibility proof (F3). Scope is exactly versions [0.1.0, 0.2.0] (G1).

**Proof:**
- `yank_010_done` — `cargo yank --vers 0.1.0 airsclaude` exits 0 and the `GET /api/v1/crates/airsclaude` versions payload shows the per-version `yanked` flag true for 0.1.0.
- `yank_020_done` — `cargo yank --vers 0.2.0 airsclaude` exits 0 and the `GET /api/v1/crates/airsclaude` versions payload shows the per-version `yanked` flag true for 0.2.0.

F1 rule: if one yank succeeds but the other fails, retry the failed yank to completion. Never start task 3 until both versions report yanked. Yank is reversible (`--undo`), so a half-yanked state recovers by retry or un-yank.

**Done when:** Both 0.1.0 and 0.2.0 report the per-version `yanked` flag true in the `GET /api/v1/crates/airsclaude` versions payload. No commit (no tree change; registry-side effect only).

### Task 3 — Delete the airsclaude crate (owner, same sitting)

**Change:** None in the tree; registry-side effect only. Preconditions: both versions yanked (per-version `yanked` flag true in the `GET /api/v1/crates/airsclaude` versions payload, F1), deletion allowed — exactly 1 owner, 0 reverse dependencies, few downloads (G2 matches the spec and CLAUDE.md condition). The owner deletes the crate back-to-back in the same sitting (spec §3 step 4); only full-rights owners may delete and deletion is irreversible (E4).

**Proof:**
- `delete_done` — `GET /api/v1/crates/airsclaude` returns 404 (G1/G2 name now gone; success = `airsclaude` gone per spec §1).

F2 rule and fallback: if the delete fails after the full yank, the crate sits yanked-but-present — a safe, acceptable end state (yanked versions stay downloadable via existing lockfiles). Retry the delete later in another owner sitting; do not un-yank to "recover". E2 noted and accepted: the freed name becomes reusable by anyone after 24h.

**Done when:** The API returns 404 for `airsclaude`. No commit (no tree change; registry-side effect only).

---

## Risks

- Every task is owner-gated and irreversible from task 2 on (E4: no un-delete endpoint); the F3 visibility gate and the F1 yank-before-delete ordering are what keep a partial run safe.
- Plan-wide F4 guard: this plan runs only on the clean green tree plan 01 leaves behind. Before any registry command the owner re-runs plan 01 Task 2's proof list: `git status --porcelain` empty, crate version reads `0.1.0`, plus `cargo make dod`, `cargo make deny`, and `cargo publish --dry-run -p airsdk-claude` each exit 0. If the tree is dirty or any gate re-check fails, stop and restore the clean tree before any registry command.
- Archiving is out of scope (deferred per spec E3); nothing here strands the milestone-02 openrouter-rs move.
- No implementation or test code in this plan; commands only.

## Proof

- `GET /api/v1/crates/airsdk-claude` shows 0.1.0 installable; `GET /api/v1/crates/airsclaude` returns 404.
- Per-version yank proofs (`yank_010_done`, `yank_020_done`) both held before the delete ran (F1); visibility proof (`api_visibility_010`) held before any yank (F3).
- On a failed delete the end state is yanked-but-present with a later retry scheduled, never an un-yank (F2); on any pre-publish gate failure the tree is reverted clean and no registry command runs (F4).

## Review findings

- Task 1 — `cargo publish -p airsdk-claude` exited 0 (owner run); fresh API showed airsdk-claude 0.1.0 live, published 2026-11-28T14:22:48Z by rstlix0x0.
- Task 2 — airsclaude 0.1.0 and 0.2.0 both reported yanked:true, yank actions 2026-11-28T14:24Z by rstlix0x0.
- Task 3 — fresh `curl -A airsdk-verification/1.0 https://crates.io/api/v1/crates/airsclaude` returns HTTP 404 (delete confirmed).

## Deviations

- An earlier fetch of the airsclaude API hit a stale cache; the delete confirmation above comes from a fresh fetch with an explicit `User-Agent` (`airsdk-verification/1.0`).
- No board status.sh script exists in this repo, so no board script was updated; chain status is recorded via these frontmatter flips only.
