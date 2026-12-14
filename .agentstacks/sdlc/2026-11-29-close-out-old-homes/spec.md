---
status: approved
created: 2026-11-29
built-on: a6ac5859f07e
---

# Spec: Close out the old homes

This spec settles the end state of the airsdk regroup across four file trees plus two
owner-side archive badges: both old homes read as retired with named successors, this
worktree and the org docs read as landed, and the chain closes only when both badges are
owner-confirmed (intent.md:7-27; intent.md:2 reads `status: approved`).

## 1. Scope and premises

- This spec covers all 6 milestone-goal clauses in one chain, not split across chains:
  `.claudestacks/sdlc/roadmaps/foundation/03-close-out.md:10-15` lists six (badges,
  successor READMEs, chapter removal, ready README, landed org docs, pre-move CLAUDE.md),
  restated at intent.md:22-27; this chain dir holds intent plus spec (`ls
  .claudestacks/sdlc/2026-11-29-close-out-old-homes/` → `intent.md`, `spec.md`)
  (author decision, task brief).
- This spec assumes no spec-skipped path: close-out spans multiple systems, so a skipped
  spec cannot carry it (author decision, task brief; artifact-chain §8: a spec-skipped
  chain cannot cite an ADR and goes straight to plan).
- This spec assumes no sibling chains overlap this close-out; any later overlap is a new
  chain, never an edit to this one (author decision, task brief).
- Stack guideline `guideline-rust-guidelines` is detected via the workspace marker
  (`Cargo.toml:1` reads `[workspace]`) and applies at design time, but its architecture
  rules (module hygiene, static dispatch, unit-test mandate, doc discipline) bear on Rust
  code and this spec changes no Rust code
  (`.agents/skills/guideline-rust-guidelines/SKILL.md:12`, "Definition of Done (the
  gate)"; the gate commands there are Rust build gates, `SKILL.md:20-21`, and §7 of this
  spec bars code changes).
- ADR-0001 (`0001-one-transport-copy-per-crate.md`, approved) decides one transport copy
  per crate and carries no archive, README, book-chapter, or org-doc clause, so it does
  not bear on close-out and `adrs` is omitted from this spec (`ls
  .claudestacks/sdlc/adrs/` → `0001-one-transport-copy-per-crate.md` plus an `evidence/`
  dir; `grep -in 'archive\|successor\|book-chapter\|org-doc\|profile'
  .claudestacks/sdlc/adrs/0001-one-transport-copy-per-crate.md` → no hits, observed
  this session).

## 2. Constraints

- Archiving is owner-gated: only the owner can flip the GitHub archive state, and the
  chain records owner confirmation of both archived badges, one per repo rather than a
  single "both archived" bit (intent.md:31; the live split is recorded in §3 criterion
  1: claudestacks `true` observed, openrouter-rs `false` observed, owner flip pending).
- Edits land in the repository that owns them — this worktree, the org-root repo, or the
  respective sibling repo — and text is never copied across repos as a substitute for
  editing the owning repo (intent.md:32; separate git repos: `git rev-parse
  --show-toplevel` → `/Users/hiraq/.herdr/worktrees/airsdk/foundation-03-close-out`
  here vs `/Users/hiraq/Projects/airsstack` at the org root, both observed this
  session).
- GitHub archive state is not verifiable from files in this worktree; file assertions
  cannot prove the badge (intent.md:33; the only accepted proof is the §6 badge rule
  below).
- Org-root file edits (`README.md`, `CLAUDE.md`, `.github/profile/README.md`) land as a
  separate commit in the `~/Projects/airsstack` repo with its own review, never bundled
  into the airsdk diff (author decision, task brief; toplevels as in the preceding row:
  this worktree vs `/Users/hiraq/Projects/airsstack`).
- Order of work: file edits ship now; archive badges are tracked per repo as
  owner-confirmed evidence, and the chain closes when both land — openrouter-rs is
  currently unarchived, so the chain stays open on that badge alone (author decision,
  task brief; `gh repo view airsstack/openrouter-rs --json isArchived` → `false`,
  re-verified live this session).
- Guard, not gate: no `.github/profile` page is created or claimed in this worktree (see
  §3 criterion 7). Org-profile content belongs to the org-root repo (intent.md:32: edits
  land in the repo that owns them), so its absence here is a standing constraint, not a
  closing gate.

## 3. Success criteria

Each criterion is a verifiable end state. Criteria 1–6 are closing gates — the chain
closes only when all six hold — and criterion 7 is a standing guard (already true), not
a seventh gate (author decision, task brief; intent.md:20-27).

1. Both old repositories show as archived, confirmed by the owner, with one recorded
   badge per repo: `gh repo view airsstack/claudestacks --json isArchived` → `true`
   and `gh repo view airsstack/openrouter-rs --json isArchived` → `true` (currently
   `false`, owner flip pending; both outputs re-verified live this session)
   (intent.md:22; badges are file-unprovable per intent.md:33 — proof is the §6 badge
   rule, one recorded output per repo).
2. Each old-home README names its airsdk crate as the successor in the canonical
   pattern (crate name + crates.io + book links):
   `~/Projects/airsstack/claudestacks/README.md:3-6` currently says "airsclaude stays
   here until it moves to airsdk" with no successor pointer, and
   `~/Projects/airsstack/openrouter-rs/README.md` names no airsdk successor at all
   (case-insensitive grep for airsdk/successor/archived/deprecated/moved hits only
   historical lines 43, 51 — both observed this session) (intent.md:23).
3. The airsclaude chapters are gone from the old claudestacks book: no `ch01-00`
   through `ch04-03` files under `~/Projects/airsstack/claudestacks/book/src/`
   (currently 21 files: getting-started, messages, agent, under-the-hood — `ls ...
   | grep -c '^ch0[1-4]'` → `21`, observed this session), no SUMMARY/toctree entries
   naming them, and no surviving inbound `airsclaude` chapter reference from claudevs
   chapters (intent.md:24; the exact passing search is §5 edge 4).
4. The airsdk README marks both crates as Ready rather than planned or moving, with one
   status vocabulary across banner, table, and diagram in the same change:
   `README.md:6-7` currently says "airsdk-openrouter still lives in its current repo
   until it moves", `README.md:12-16` reads "Moving here" plus a "Planned" `<next>`
   row, and `README.md:40-45` shows the openrouter arrow as "publish
   airsdk-openrouter" with no done marker (the airsclaude arrow at `:43` already reads
   done) — all observed as cited (intent.md:25).
5. The org profile, workspace README, and org CLAUDE.md describe the regroup as landed,
   via the separate org-root commit: `~/Projects/airsstack/README.md:55` ("have not"),
   `:62-63` (openrouter target unmarked done), `:94,103,108` (map/table rows still
   "moving in" / "still lives" / "Moving to airsdk"); `~/Projects/airsstack/CLAUDE.md:24`
   ("still hosts the airsclaude SDK until airsdk") and `:31-32` ("Until a move lands").
   The profile half already holds, so plan confirms it rather than edits it: `grep -c
   'moving\|in migration\|in-development'
   ~/Projects/airsstack/.github/profile/README.md` → `0` (214-line file, no hits —
   the migration wording is gone), and the profile now reads landed at `:134`
   (diagram shows `airsdk-claude 0.1.0<br/>airsdk-openrouter 0.1.0`), `:164` (airsdk
   row `Ready` with both crates 0.1.0), `:165` (openrouter-rs row: "superseded by
   `airsdk-openrouter`, archival pending"), `:187-188` (shipped list records both
   moves with only archival pending), with the `:190-195` "In development" list
   holding no SDK move (all observed this session) (intent.md:26).
6. The airsdk CLAUDE.md no longer describes the repository or the openrouter move as
   pre-move: `CLAUDE.md:8-9` currently says "airsdk-openrouter has not moved yet; that
   code still lives in its old home" and `CLAUDE.md:42` states "Archive claudestacks
   and openrouter-rs after the moves" as future work (both observed as cited)
   (intent.md:27).
7. (Guard, not a gate — see §2.) No `.github/profile` page is created or claimed in
   this worktree as part of close-out: `ls .github/` returns `workflows` only, and the
   same listing as control finds `.github/workflows/` holding `ci.yml` + `pages.yml`
   (both observed this session).

## 4. Successor-pointer pattern

- All four READMEs (airsdk README table, claudestacks README, openrouter-rs README,
  org-root map/table) name the successor with the same pattern: crate name plus
  crates.io plus book links (author decision, task brief; §5 edge 3: drift is detected
  by comparing each README against this pattern, not against each other).
- Each copy is owned per repo: the wording is fixed once, but every README is edited in
  its own repository — never copied across repos (author decision, task brief;
  intent.md:32).

## 5. Edge cases and resolutions

1. Partial archive (live now): claudestacks `isArchived=true`, openrouter-rs `false`
   (both `gh repo view` outputs re-verified live this session) — file edits ship first
   and each badge is recorded separately; the chain closes only when both read `true`
   (author decision, task brief; live split recorded in §3 criterion 1).
2. Archive-click failure (owner flip fails or stalls on permissions, 2FA, or network):
   the flip is retried out of band by the owner and each attempt/confirmation is
   recorded in the chain; landed file edits stand while a badge is still missing, and
   the missing badge alone keeps the chain open (§2 owner-gate constraint above,
   intent.md:31).
3. Successor-pointer wording drift across 2+ repos: the §4 canonical pattern is the
   single wording authority, and drift is detected by comparing each of the four
   READMEs against it rather than against each other (§4 above).
4. Old-book chapter removal misses files: the delete list is the full enumeration in
   §3 criterion 3 (21 chapter files + SUMMARY/toctree entries + inbound chapter
   links), and the closing check is the exact three-part search below — a naive
   `grep -rn airsclaude` under the old `book/` can never pass, because edge 7 keeps
   `appendix-00/02/03/04` (all contain the string) and
   `ch14-00-journal-plugin.md:83` keeps a `project: airsclaude` frontmatter sample
   value (all observed this session):
   - `ls ~/Projects/airsstack/claudestacks/book/src/ | grep '^ch0[1-4]'` → empty
     (21 hits today);
   - `grep -n 'ch0[1-4]' ~/Projects/airsstack/claudestacks/book/src/SUMMARY.md` →
     empty (today lines 7–27; a content sweep this session confirms these are the only
     SUMMARY hits);
   - `grep -n '](ch0[1-4]' ~/Projects/airsstack/claudestacks/book/src/introduction.md
     ~/Projects/airsstack/claudestacks/book/src/appendix-02-messages-parity.md` →
     empty (today `introduction.md:39-41` holds three chapter links; `appendix-02:77`
     and `:893` link `ch04-01`, a file in the delete set — the appendix file itself
     stays per edge 7, so plan delinks or repoints those two without retitling).
   A content sweep this session confirms no other surviving file carries a `ch0[1-4]`
   link target; `introduction.md` also carries airsclaude prose (`:6,20,25,27,75`)
   around the deleted-section links, which plan rewrites as part of removing the
   inbound references.
5. Org-root edits land in a different git repo (`/Users/hiraq/Projects/airsstack`, own
   toplevel per `git rev-parse --show-toplevel`, observed this session) — they ship as
   a separate commit there with its own review, and the airsdk diff never contains
   them (author decision, task brief).
6. README table vs banner inconsistency: `README.md:6-7` (banner), `:12-16` (table),
   and `:40-45` (diagram) are updated in the same change with one status vocabulary
   (`Ready`, never planned/moving) — today they drift independently, with the banner
   saying "until it moves" while the table says "Moving here" (`:15`) and the diagram
   marking the airsclaude arrow done (`:43`) but not the openrouter arrow (`:44`).
7. Book appendix parity references
   (`~/Projects/airsstack/claudestacks/book/src/SUMMARY.md:64-68`: appendix-00 plus
   the parity/divergence entries appendix-02/03/04 with airsclaude-era titles) are
   explicitly out of scope: the titles stay untouched and no plan may retitle them
   (author decision, task brief; §7 below). (This is the old-home book, not this
   worktree's `book/src/SUMMARY.md` — whose own appendix block at `:56-61` needs no
   change per intent.md:15.)
8. Non-verifiability of archive state from files (intent.md:33): the only accepted
   proof is owner-confirmed `gh repo view --json isArchived` output recorded in the
   chain, one per repo — file assertions never substitute (§6 below).

## 6. Verification

- Archive badges are verified out of band only: owner-confirmed `gh repo view --json
  isArchived` output recorded in the chain, one per repo (claudestacks `true`
  observed; openrouter-rs `false` observed, flip pending — both re-verified live this
  session) — no file in any tree proves either badge (intent.md:33; §5 edge 8).
- Breakable rule (fails now, passes when done): `grep -rn "Moving here" README.md`
  returns empty AND every crate row in `README.md:12-16` uses the `Ready` vocabulary
  — currently broken because `README.md:15` reads "Moving here" (observed this
  session).
- Chapter-removal check: the exact three-part search in §5 edge 4 — all three return
  empty (today: 21 files, SUMMARY `:7-27`, introduction/appendix-02 links). A bare
  `grep -rn airsclaude` under the old `book/` is NOT the check: it returns hits by
  design (edge 7 keeps the appendix files; `ch14-00:83` keeps a sample value).
- Successor-pointer check: each of the four READMEs matches the §4 canonical pattern
  (crate name + crates.io + book links) — currently fails in all four locations named
  in §3 criteria 2, 4, and 5.
- Org-doc check: none of the in-progress sentences listed in §3 criterion 5 survives
  in the org-root repo (`README.md:55,62-63,94,103,108`, `CLAUDE.md:24,31-32`); the
  profile half already holds (§3 criterion 5: migration-wording grep count `0`,
  landed wording at `:134,164-165,187-188`) — plan confirms the profile, and edits
  only the workspace README + org CLAUDE.md via the separate org-root commit.

## 7. Non-goals

- Any code change to either SDK. (intent.md:37, verbatim)
- Rewriting the history of the old repositories. (intent.md:38, verbatim)
- Retitling the book appendix parity/divergence titles
  (`~/Projects/airsstack/claudestacks/book/src/SUMMARY.md:64-68`): explicitly out of
  scope, titles stay untouched (author decision, task brief; §5 edge 7).
