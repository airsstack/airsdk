---
status: done
created: 2026-11-26
depends-on: [01]
built-on: ceb6c87f6888
---

# CLAUDE.md Implementation Plan

**Goal:** `CLAUDE.md` describes the workspace as it now is.

**Architecture:** A docs-only change to three places in the project `CLAUDE.md`: the status
section's body, one invariant, and the Commands section's lead-in. Everything else is unchanged:
the title and preamble, "What airsdk is", the other invariants, "Moving the existing SDKs", the
Commands block and the paragraph after it, and the whole "How work is done" section. The status
heading `## Status: pre-code` stays: no SDK code moves in this chain, and the intent's last
Non-goal says the project's status does not change here. The text claims nothing has moved; the
move diagram stays as it is.

Excluded by the intent: the org profile (`.github/profile/README.md`) and the workspace
`README.md` in the org root are not touched (Non-goal 5). The "How work is done" rule to update
them (`CLAUDE.md:73-74`) fires on a change of status, scope or lane, and the intent says none
changes.

**Tech Stack:** Markdown.

**Content authority:** `intent.md` (spec skipped) — Desired outcome 5, Affected systems
(`CLAUDE.md` bullet), Non-goal 5.

---

## Files that change

```
CLAUDE.md   — modify  status section body, the cross-crate dependency invariant, Commands lead-in
```

## Order of work

### Task 1 — Bring the status section, the invariant and the Commands lead-in up to date

**Files:**
- Modify `CLAUDE.md` —
  - Status section (heading `CLAUDE.md:5`, body `:7-9` up to the diagram). The heading is kept
    word for word. The two sentences at `:7-8` ("so far holds `README.md`, `LICENSE` and a Rust
    `.gitignore`. There is no Cargo workspace, no `Makefile.toml`, and no `.claudestacks/sdlc/`
    chain yet.") are rewritten so they no longer say there is no workspace. The new text states
    that there is now a Cargo workspace whose only member, `crates/airsdk-claude`, is an empty,
    unpublished library with no SDK code, and that the cargo-make gate (`Makefile.toml`) and the
    cargo-deny policy (`deny.toml`) run against it. It is not a file inventory: it does not
    claim to list everything the repository holds, so it stays true when plan 02 adds the CI
    workflow, which this plan does not mention because it depends only on plan 01. The
    "no `.claudestacks/sdlc/` chain yet" clause is dropped because it is already false
    (`git ls-files` at commit `1576349` lists
    `.claudestacks/sdlc/2026-11-26-workspace-skeleton/intent.md`). The sentence "The code that
    will move here still lives in its old homes:" (`:8-9`) and the diagram (`:11-14`) are kept
    unchanged.
  - Invariants (`:26-27`). The bold lead "**No crate depends on another airsdk crate.**" becomes
    "**No *published* crate depends on another airsdk crate.**" The second sentence, "Shared code
    is copied until real duplication justifies a shared crate, and that is a decision to record
    first.", is kept word for word. The bullet is rewrapped at the file's 100-column width to
    exactly these two lines (92 and 79 characters):
    - line 26: `- **No *published* crate depends on another airsdk crate.** Shared code is copied until real`
    - line 27: two spaces, then `duplication justifies a shared crate, and that is a decision to record first.`
    No other invariant changes.
  - Commands (heading `:45`, lead-in `:47-48`). "None work yet. When the workspace exists, it uses
    the airsstack gate shared by every Rust project (`cargo install --locked cargo-make
    cargo-deny`):" becomes a present-tense statement that the workspace uses that gate, keeping
    the install command in parentheses and the trailing colon. The command block (`:50-56`) and
    the paragraph after it (`:58-61`) are kept unchanged; `cargo make fmt`'s comment, "the only
    task that rewrites the tree", stays true because plan 01 Task 2 leaves `clippy-fix` out.
  - Not touched: "How work is done" (`:63-74`), the other sections listed under Architecture.

**Change:** No reader of `CLAUDE.md` is told the workspace or its commands do not exist, and the
cross-crate invariant permits an unpublished crate to depend on airsdk crates.

**Proof:** No Rust test (docs only). Each check is named with its state before and after the edit:
- `grep -nE 'None work yet|There is no Cargo workspace|chain yet' CLAUDE.md` — before, prints
  lines 8 and 47; after, prints nothing (exit 1).
- `grep -c 'No \*published\* crate depends on another airsdk crate\.' CLAUDE.md` — `0` before,
  `1` after.
- `grep -cxF -e '- **No crate depends on another airsdk crate.** Shared code is copied until real duplication' CLAUDE.md`
  — `1` before (the current line 26, matched whole), `0` after.
- `grep -cxF -e '- **No *published* crate depends on another airsdk crate.** Shared code is copied until real' CLAUDE.md`
  — `0` before, `1` after.
- `grep -cxF -e '  duplication justifies a shared crate, and that is a decision to record first.' CLAUDE.md`
  — `0` before, `1` after. Together with the line above, this proves the second sentence is
  kept word for word, whatever the old wrap was: the old line 27,
  `  justifies a shared crate, and that is a decision to record first.`, matched whole, prints
  `1` before and `0` after under the same `grep -cxF -e` form.
- `grep -n '^## Status: pre-code$' CLAUDE.md` — prints one line before and after.
- `diff <(git show 1576349:CLAUDE.md | sed -n '/^## How work is done/,$p') <(sed -n '/^## How work is done/,$p' CLAUDE.md)`
  — exits 0 after: the section is byte-identical to the base commit.
- Each `cargo make` command the Commands block lists runs on the branch: `cargo make dod` exits
  0, `cargo make dod-crate airsdk-claude` exits 0, `cargo make fmt` followed by
  `git diff --exit-code -- crates` exits 0 (fmt rewrote no committed source; `git status` is not
  used because the `CLAUDE.md` edit is still uncommitted when this runs), `cargo make deny`
  exits 0.

**Done when:** the checks above hold and `cargo make dod` (the stack's Definition of Done:
fmt-check, clippy, doc, test, test-doc) exits 0 with zero warnings. Commit on branch
`setup-workspace-skeleton`: `docs(repo): describe the workspace in CLAUDE.md`.

---

## Risks

- Over-editing: rewriting sections that are still accurate, or the "How work is done" section the
  author excluded. Only the three named places change, and the `diff` check guards the excluded
  section.
- Keeping the `pre-code` heading beside a body that lists a workspace could read as a
  contradiction. The body states the one member holds no SDK code, which is what `pre-code` means
  here; changing the heading would change the project's status, which the intent rules out.
- Options not taken: a line saying CI runs `cargo make dod` (would make this plan depend on
  plan 02); updating the org profile or workspace `README.md` (Non-goal 5).

## Proof

- `CLAUDE.md` agrees with `git ls-files` on the branch: every file it says exists is tracked, and
  every `cargo make` command its Commands block lists exits 0. (The block's
  `cargo test -p <crate> <path::to::test>` line is a template with no test to fill it yet.)

## Review findings

Reviewer, one round. `cargo make dod`, `cargo make dod-crate airsdk-claude`, `cargo make deny` re-run → exit 0. Proof greps: stale phrases → none; `published` invariant → 1; new line 26 → 1; new line 27 → 1; old lines → 0 and 0; `5:## Status: pre-code`; "How work is done" diff against `1576349` → exit 0. Every claim in the new text checked true against the working tree. No 🔴, no 🟡.

- 🔵 `CLAUDE.md:7-8` — "whose only member, `crates/airsdk-claude`" holds only while `crates/*` matches one directory; nothing checks it. **Open** — the plan says the text is not a file inventory.
- 🔵 `CLAUDE.md:48-49` — after the rewrap line 48 is 66 columns with the install command alone on line 49. **Open** — joining them exceeds 100 columns.
- 🔵 whole change — reverting the three edits would fail nothing in the DoD or CI. **Open** — docs-only; the plan says "No Rust test".
- 🔵 Task 1 Proof — `cargo make fmt` then `git diff --exit-code -- crates` proves nothing while `crates/` is untracked. **Addressed** by the coder's added checksum comparison (see Deviations); `fmt-check` in the passing dod also covers it.
- 🔵 Task 1 — the plan cites the invariant at `:26-27`; after the status text grew by one line it sits at `CLAUDE.md:27-28`. **Open** — cosmetic; the greps quote the text, not the line.

## Deviations

- 2026-11-26 — No commits in this run: the execute instruction did not ask for them; the task's "Commit …" line was not executed. The plan's closing agreement with `git ls-files` can only hold after the author commits plan 01's files.
- 2026-11-26 — `cargo make fmt` then `git diff --exit-code -- crates` is vacuous with `crates/` untracked. Added: `find crates -type f -exec shasum {} + | sort` before and after `cargo make fmt` — identical.
