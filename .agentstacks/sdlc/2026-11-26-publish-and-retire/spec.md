---
status: approved
created: 2026-11-28
built-on: 44df708624b7
---

# Spec: Publish airsdk-claude 0.1.0 and retire airsclaude

Author decisions (2026-11-28, design): retire = yank then delete back-to-back in one owner sitting; publish = manual `cargo publish` by the owner from a clean tree; archiving is OUT of this spec, deferred until after milestone foundation/02 per CLAUDE.md.

## 1. Goal

Publish `airsdk-claude` 0.1.0 to crates.io, then yank all `airsclaude` versions and delete the `airsclaude` crate. Success = `airsdk-claude` 0.1.0 installable from crates.io, `airsclaude` gone. Non-goals: openrouter-rs move (milestone foundation/02), archiving any repo (deferred until after milestone foundation/02 per CLAUDE.md), any code change beyond the `publish` flag flip, book deployment (done in the book chain).

## 2. Ground facts (claim ledger)

- G1 `airsclaude` on crates.io is at max version 0.2.0 with versions [0.1.0, 0.2.0]. Proof: crates.io API probe, raw JSON saved during design, reported in handoff .airsstack/handoff/20261128-170514-9403/43-probe-cratesio.md (curl with explicit User-Agent; bare curl gets HTTP 403).
- G2 `airsclaude` has exactly 1 owner (`rstlix0x0`), 0 reverse dependencies, 25 total downloads (25 recent; 0.2.0: 11). Proof: same probe report 43-probe-cratesio.md. Deletion is therefore allowed (matches CLAUDE.md's one-owner/no-reverse-deps/few-downloads condition).
- G3 `airsdk-claude` does not exist on crates.io yet (API 404 + empty `cargo search`). Proof: same probe report.
- G4 The workspace blocker is `publish = false` at `crates/airsdk-claude/Cargo.toml:10`; all other crates.io metadata (description, license, repository) is complete. Proof: design-explorer handoff .airsstack/handoff/20261128-170514-9403/42-explore-publish.md.
- G5 No publish/release workflow exists in `.github/workflows/` and nothing in-repo depends on `airsclaude` (docs-only mentions). Proof: same explorer report.

## 3. Ordered steps

1. Flip `publish = false` → `true` (or remove) in `crates/airsdk-claude/Cargo.toml`; run gates §4.
2. Owner runs `cargo publish -p airsdk-claude` from the clean tree; confirm 0.1.0 visible on crates.io.
3. Owner yanks every `airsclaude` version (0.1.0, 0.2.0).
4. Owner deletes the `airsclaude` crate back-to-back in the same owner sitting (accepted: the freed name becomes reusable by anyone after 24h; yank-first gives ordering only, since the window is one sitting).

## 4. Gates (all must pass before step 2)

- `cargo make dod` exit 0 and `cargo make deny` exit 0 on the clean tree.
- `cargo publish --dry-run -p airsdk-claude` exit 0.
- Crate version reads `0.1.0`; step 2 publishes exactly that version.

## 5. Edge cases and risks

- F1 Partial yank: if yank of 0.1.0 succeeds but 0.2.0 fails, retry the failed yank to completion. Never delete until every `airsclaude` version (0.1.0, 0.2.0) is yanked. Yank is reversible (`/tmp/cargo-yank.txt:177-178`: "`--undo`: Undo a yank, putting a version back into the index"), so a half-yanked state is recoverable by retry or un-yank.
- F2 Delete fails after full yank: the crate sits yanked-but-present. That is a safe, acceptable end state — yanked versions stay downloadable via existing lockfiles (`/tmp/cargo-yank.txt:48-49`: "This command does not delete any data, and the crate will still be available for download via the registry's download link"). Retry the delete later in another owner sitting; do not un-yank to "recover".
- F3 Publish timeout (publish returned ok but 0.1.0 never visible): confirm 0.1.0 visible via the crates.io API (`GET /api/v1/crates/airsdk-claude` shows the version) before any yank. Until visibility confirms, `airsclaude` stays untouched; retry or re-run step 2, never proceed to step 3 blind.
- F4 Gates fail after the flag flip: revert the `publish` flip (`git checkout -- crates/airsdk-claude/Cargo.toml`) and stop with a clean tree. Step 2 requires the clean tree; a gate failure never proceeds to publish.
- E2 Freed-name reuse: anyone may claim `airsclaude` once `available_at` passes after deletion. Proof: `/tmp/cratesio-delete.rs:24` (`const AVAILABLE_AFTER: TimeDelta = TimeDelta::hours(24);`, recorded as `available_at = deleted_at + 24h` at `:125`) and `/tmp/cratesio-publish.rs:175` (publish of a recently deleted name is rejected with "A crate with the name `{}` was recently deleted. Reuse of this name will be available after {}."). Accepted by the author (delete-at-once decision); no mitigation.
- E3 Archiving is OUT of this spec: deferred until after milestone foundation/02 per CLAUDE.md ("Archive claudestacks and openrouter-rs after the moves"). Deferral is safe: openrouter-rs sources live in a different repo (`../openrouter-rs`), so nothing this spec does strands the milestone-02 move.
- E4 Deletion is irreversible and owner-gated. Owner conditions, `/tmp/cratesio-policies-page.svelte:134-136`: "Crate owners can delete their crates under certain conditions: the crate has been published for less than 72 hours, or the crate only has a single owner, the crate has been downloaded less than 1000 times for each month it has been published, and the crate is not depended upon by any other crate on crates.io." Owner-initiated deletion is a hard delete with no restore path — `/tmp/cratesio-delete.rs:120` (`diesel::delete(crates::table.find(krate.id))` plus `DeleteCrateFromStorage`), with no un-delete endpoint or undo flag (contrast yank's `--undo`); team moderation deletions are likewise "permanent and there is no basis to reverse" (`/tmp/cratesio-policies-page.svelte:203-204`), and only full-rights owners may delete (`/tmp/cratesio-delete.rs:81-85`: "team members don't have permission to delete crates" / "only owners have permission to delete crates"). The owner account must therefore hold the credentials at run time.
- No code, no new components, no Rust architecture change: the only tree edit is the `publish` flag. Rust guideline pack applies to that one-line manifest edit at plan time (workspace lints unaffected).

## 6. Claim ledger map

Every behaviour/fact sentence above cites its proof inline (G1–G5 probe/explorer handoffs; F1–F4 failure rules and E2–E4 policy citations recorded in §5). No unproven claims remain. No open edge cases.
