---
status: approved
created: 2026-11-29
milestone: foundation/03
---

# Intent: Close out the old homes

## Problem

Both SDKs have moved into this repository and released, yet the old homes still read as live: READMEs still point at the old code, the airsclaude chapters still sit in the claudestacks book, and the airsdk README and CLAUDE.md plus the org docs still describe the regroup as in progress rather than landed.

## Affected systems

- This worktree `README.md:6-7` (status banner), crate table, and move diagram; `CLAUDE.md:8-9` (openrouter move status) and `CLAUDE.md:39-42` (post-move archiving). `book/` already carries both the claude and openrouter parts, so no change there.
- Org root (`~/Projects/airsstack/`): `README.md`, `CLAUDE.md`, and `.github/profile/README.md`, which still describe the regroup as in progress.
- Sibling old homes: `~/Projects/airsstack/claudestacks/` (README plus `book/src` airsclaude chapters ch01–ch04) and `~/Projects/airsstack/openrouter-rs/` (README, `crates/openrouter-rs`).
- GitHub archive state of both sibling repositories, changed by owner action outside any file tree.

## Desired outcome

- Both old repositories show as archived, confirmed by the owner.
- Each old-home README names its airsdk crate as the successor.
- The airsclaude chapters are gone from the old claudestacks book.
- The airsdk README marks both crates as ready rather than planned or moving.
- The org profile, workspace README, and org CLAUDE.md describe the regroup as landed.
- The airsdk CLAUDE.md no longer describes the repository or the openrouter move as pre-move.

## Constraints

- Archiving is owner-gated: only the owner can flip the GitHub archive state, and the chain records owner confirmation of both archived badges.
- Edits land in the repository that owns them: this worktree, the org-root repo, or the respective sibling repo — never copied across.
- GitHub archive state is not verifiable from files in this worktree.

## Non-goals

- Any code change to either SDK.
- Rewriting the history of the old repositories.
