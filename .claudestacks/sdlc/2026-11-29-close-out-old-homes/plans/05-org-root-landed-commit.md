---
status: done
created: 2026-11-29
built-on: 9061a37b7dba
---

# Org-Root Landed Commit Implementation Plan

**Goal:** Land the regroup wording in the org-root README, CLAUDE.md through a separate reviewed commit in that repo.

**Architecture:** One commit in the org-root repo only, holding workspace README plus org CLAUDE.md edits; the profile half is confirmed read-only since it already reads landed.

**Tech Stack:** Markdown docs in the org-root repo; no Rust code (guideline-rust-guidelines applies at design time only).

**Content authority:** spec §3 criterion 5, §5 edge 5.

---

## Files that change

```
~/Projects/airsstack/README.md    — modify regroup passages to landed wording
~/Projects/airsstack/CLAUDE.md    — modify pre-move passages to landed wording
```

## Order of work

### Task 1 — Rewrite org-root README passages as landed

**Files:**
- Modify `~/Projects/airsstack/README.md` — `:55` drops "have not", `:62-63` marks the openrouter target done, `:94,103,108` replace "moving in" / "still lives" / "Moving to airsdk" with landed wording using the §4 successor pattern.

**Change:** The workspace README describes the regroup as landed.

**Proof:**
- `sed -n '55p;62,63p;94p;103p;108p' ~/Projects/airsstack/README.md | grep -n "have not\|moving in\|still lives\|Moving to airsdk"` returns empty (pass authority: the spec §6 sentence list `:55,62-63,94,103,108`).
- The openrouter target reads done.

**Done when:** The cited in-progress sentences no longer survive and the Rust Definition of Done stays green (docs-only change; no Rust files touched). Commit `docs: mark regroup landed in workspace README and org CLAUDE.md` in the org-root repo (single commit covering Tasks 1-2, one review).

### Task 2 — Rewrite org CLAUDE.md passages as landed

**Files:**
- Modify `~/Projects/airsstack/CLAUDE.md` — `:24` drops "still hosts the airsclaude SDK until airsdk", `:31-32` drops "Until a move lands" for landed wording.

**Change:** The org CLAUDE.md describes the regroup as landed.

**Proof:**
- `grep -n "still hosts the airsclaude SDK until airsdk\|Until a move lands" ~/Projects/airsstack/CLAUDE.md` returns empty.

**Done when:** The cited in-progress sentences no longer survive and the Rust Definition of Done stays green (docs-only change; no Rust files touched). Commit `docs: mark regroup landed in workspace README and org CLAUDE.md` in the org-root repo (single commit covering Tasks 1-2, one review).

### Task 3 — Confirm the org profile already reads landed

**Change:** The plan records confirmation that the profile needs no edit.

**Proof:**
- `grep -c 'moving\|in migration\|in-development' ~/Projects/airsstack/.github/profile/README.md` returns `0`.
- Landed wording observed at `:134` (diagram shows both crates 0.1.0), `:164-165` (airsdk row `Ready`, openrouter-rs row superseded with archival pending), `:187-188` (shipped list, only archival pending), with no SDK move in the `:190-195` "In development" list.

**Done when:** The grep count is `0` with the landed lines observed, recorded in the chain; no commit, since nothing changes.

---

## Risks

- Bundling these edits into the airsdk diff breaks per-repo ownership; they ship as a separate commit in `~/Projects/airsstack` with its own review.
- Editing the profile file "while there" breaks the confirm-only finding; the profile is read, never written.

## Proof

- Spec §3 criterion 5 holds: none of the cited in-progress sentences survives in the org-root repo, and the profile confirmation is recorded.
- Review evidence for the separate org-root commit is recorded in the chain.

## Review findings

- core-reviewer verdict: content passes. README `sed/grep` empty, CLAUDE.md grep empty, profile `grep -c` = 0, profile untouched; org-root edits separate from airsdk diff.
- Committed per plan in `~/Projects/airsstack` as single commit `6909986`; no push. Profile confirmation (Task 3) recorded here, no commit.

## Deviations

- 2026-11-29: board at start read all six plans `approved` (clean); carried on per skill.
- 2026-11-29: profile landed-line numbers drifted from spec §3 criterion 5: the openrouter-rs "superseded … archival pending" row reads at `:187` (shipped list `:185-187`), not `:164-165`; "In development" list at `:190-195` holds no SDK move as specified. Confirmation still holds (migration-wording grep count `0`).
