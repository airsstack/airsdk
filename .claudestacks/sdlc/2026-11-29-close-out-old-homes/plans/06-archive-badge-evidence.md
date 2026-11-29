---
status: done
created: 2026-11-29
built-on: 9061a37b7dba
---

# Archive Badge Evidence Implementation Plan

**Goal:** Record owner-confirmed archived badges, one per old-home repo, in the chain.

**Architecture:** Out-of-band owner action tracked per repo; file edits stand regardless, and each badge is recorded separately until both read true.

**Tech Stack:** Owner-side GitHub archive state plus chain evidence files; no Rust code (guideline-rust-guidelines applies at design time only).

**Content authority:** spec §3 criterion 1, §5 edges 1, 2, 8, §6 badge rule.

---

## Files that change

```
.claudestacks/sdlc/2026-11-29-close-out-old-homes/evidence/archive-badges.md   — create badge record, one output per repo
```

## Order of work

### Task 1 — Record the claudestacks archived badge

**Files:**
- Create `.claudestacks/sdlc/2026-11-29-close-out-old-homes/evidence/archive-badges.md` — record the owner-confirmed `gh repo view airsstack/claudestacks --json isArchived` output reading `true`.

**Change:** The chain holds one recorded badge for claudestacks.

**Proof:**
- The recorded output reads `isArchived: true` for `airsstack/claudestacks`.

**Done when:** The `true` output is recorded in the chain and the Rust Definition of Done stays green (docs-only change; no Rust files touched). Commit `docs(chain): record claudestacks archived badge`.

### Task 2 — Record the openrouter-rs archived badge after the owner flip

**Files:**
- Modify `.claudestacks/sdlc/2026-11-29-close-out-old-homes/evidence/archive-badges.md` — record the owner-confirmed `gh repo view airsstack/openrouter-rs --json isArchived` output reading `true` (currently `false`, owner flip pending).

**Change:** The chain holds one recorded badge for openrouter-rs, closing the last open gate.

**Proof:**
- The recorded output reads `isArchived: true` for `airsstack/openrouter-rs`.

**Done when:** The `true` output is recorded in the chain and the Rust Definition of Done stays green (docs-only change; no Rust files touched). Commit `docs(chain): record openrouter-rs archived badge`.

---

## Risks

- A stalled flip from permissions, 2FA, or network keeps the chain open; the flip is retried out of band by the owner with each attempt recorded, while landed file edits stand.
- File assertions can never substitute for either badge; only owner-confirmed `gh repo view` output counts, one per repo.

## Proof

- Spec §6 badge rule holds: one recorded owner-confirmed `isArchived: true` output per repo.
- Partial-archive handling from spec §5 edge 1 holds: each badge recorded separately, chain closes only when both read `true`.

## Review findings

- core-reviewer verdict: fix-list on ship gates only; recorded content passes. claudestacks `true` recorded; openrouter-rs still `false`.
- Committed `evidence/archive-badges.md` in worktree (`d24faff`); no push. Plan stays `executing`.
- 2026-11-29: close-out re-verified both badges owner-confirmed `true` (`airsstack/openrouter-rs` and `airsstack/claudestacks`); evidence now CLOSED for both repos, spec §6 badge rule holds, no reviewer re-open.

## Deviations

- 2026-11-29: board at start read all six plans `approved` (clean); carried on per skill.
- 2026-11-29: Task 2 BLOCKED — `gh repo view airsstack/openrouter-rs --json isArchived` → `false`, re-verified during execution. The flip is an owner-side action (spec §2 owner gate); file edits stand, chain stays open on this badge alone. Skill to clear: owner archive flip, then append the `true` output to `evidence/archive-badges.md` and flip this plan to `done`.
- 2026-11-29: Task 2 UNBLOCKED — owner flip landed; `gh repo view airsstack/openrouter-rs --json isArchived` → `{"isArchived":true}`. Evidence updated to CLOSED, plan flipped executing→done.
