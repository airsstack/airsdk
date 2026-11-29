---
status: done
created: 2026-11-29
built-on: 9061a37b7dba
---

# Old-Book Chapter Removal Implementation Plan

**Goal:** Remove the airsclaude ch01–ch04 chapters from the old claudestacks book while keeping appendix parity titles untouched.

**Architecture:** One delete pass over the enumerated chapter files plus SUMMARY entries, followed by delinking inbound references; appendix files stay, retitled never.

**Tech Stack:** Markdown docs in the claudestacks repo; no Rust code (guideline-rust-guidelines applies at design time only).

**Content authority:** spec §3 criterion 3, §5 edges 4 and 7, §6 chapter-removal check.

---

## Files that change

```
~/Projects/airsstack/claudestacks/book/src/ch01-*.md through ch04-*.md   — delete 21 chapter files
~/Projects/airsstack/claudestacks/book/src/SUMMARY.md                    — modify to drop ch01–ch04 entries
~/Projects/airsstack/claudestacks/book/src/introduction.md               — modify to delink chapters and rewrite airsclaude prose
~/Projects/airsstack/claudestacks/book/src/appendix-02-messages-parity.md   — modify to delink ch04-01 references without retitling
```

## Order of work

### Task 1 — Delete chapter files plus SUMMARY entries

**Files:**
- Modify `~/Projects/airsstack/claudestacks/book/src/` — delete the 21 `ch01` through `ch04` files enumerated in spec §3 criterion 3.
- Modify `~/Projects/airsstack/claudestacks/book/src/SUMMARY.md` — drop the ch01–ch04 entries (today lines 7–27), leaving the appendix block at `:64-68` untouched.

**Change:** The chapter files and their SUMMARY entries are gone; appendix parity titles stay exactly as they are.

**Proof:**
- `ls ~/Projects/airsstack/claudestacks/book/src/ | grep '^ch0[1-4]'` returns empty.
- `grep -n 'ch0[1-4]' ~/Projects/airsstack/claudestacks/book/src/SUMMARY.md` returns empty.

**Done when:** Both searches above return empty and the Rust Definition of Done stays green (docs-only change; no Rust files touched). Commit `docs: remove airsclaude ch01-ch04 chapters from book` in the claudestacks repo.

### Task 2 — Delink inbound chapter references without retitling appendices

**Files:**
- Modify `~/Projects/airsstack/claudestacks/book/src/introduction.md` — remove the three chapter links at `:39-41` and rewrite the surrounding airsclaude prose at `:6,20,25,27,75`.
- Modify `~/Projects/airsstack/claudestacks/book/src/appendix-02-messages-parity.md` — delink or repoint the two `ch04-01` links at `:77` and `:893` without retitling the appendix file.

**Change:** No surviving file carries a `ch0[1-4]` link target, and the appendix files keep their airsclaude-era titles.

**Proof:**
- `grep -n '](ch0[1-4]' ~/Projects/airsstack/claudestacks/book/src/introduction.md ~/Projects/airsstack/claudestacks/book/src/appendix-02-messages-parity.md` returns empty.
- A content sweep confirms no other surviving file carries a `ch0[1-4]` link target.

**Done when:** The link-target search above returns empty, the sweep confirms no other carrier, and the Rust Definition of Done stays green (docs-only change; no Rust files touched). Commit `docs: delink removed airsclaude chapters from book` in the claudestacks repo.

---

## Risks

- A bare `grep -rn airsclaude` under the old `book/` can never pass by design: edge 7 keeps appendix-00/02/03/04 and `ch14-00-journal-plugin.md:83` keeps a sample value, so only the exact three-part search counts.
- Retitling any appendix parity entry breaks the explicit out-of-scope rule; the appendix file itself stays, only its two chapter links change.

## Proof

- The exact three-part search from spec §5 edge 4 returns empty on all three parts.

## Review findings

- core-reviewer verdict: accept. Exact three-part search re-ran empty on all parts plus survivor sweep; appendix parity titles untouched.
- Committed per plan in claudestacks: `71b9798` (delete 21 files + SUMMARY entries), `5487c9d` (delink inbound references). No push.

## Deviations

- 2026-11-29: board at start read all six plans `approved` (clean); carried on per skill.
- 2026-11-29: removed the now-empty `# airsclaude` SUMMARY section header together with the ch01–ch04 entries (plan cited lines 7–27; header at line 5 went with its emptied section rather than leaving a dangling header).
- 2026-11-29: appendix-02's two `ch04-01` links were repointed (not bare-delinked) to Three Pillars in the airsdk book, where the chapter now lives — a "repoint" option the plan explicitly allows.
