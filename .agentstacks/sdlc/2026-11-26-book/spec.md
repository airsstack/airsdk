---
status: approved
created: 2026-11-28
built-on: 349fc53ceeda
adrs: [0001]
---

# Spec: Root book for airsdk-claude

Moves the airsclaude book chapters from claudestacks into one root mdBook at
`book/` with sources under `src/claude/`, renames `airsclaude` to
`airsdk-claude` in prose as well as code [P1], compiles every Rust block through
an unpublished `book-doctests` crate that keeps the existing doctest marks [P2],
and publishes the book with a pages workflow [P5][P8].

## 1. Premises and scope

The milestone `foundation/01` owns this chain: the airsclaude book chapters move
to `book/src/claude/`, an unpublished `book-doctests` crate compiles every Rust
block, and a pages workflow publishes the book [P9 — milestone text, no probe].

Authority note: the milestone `foundation/01` (`roadmaps/foundation/01-airsdk-claude.md`,
status `approved`, created 2026-11-26) owns the three deliverables named in the
intent (approved 2026-11-26): chapters at `book/src/claude/`, an unpublished
`book-doctests` crate compiling every Rust block, and a pages workflow. The
roadmap (`roadmaps/foundation/roadmap.md`, approved 2026-11-26) confirms one
mdBook at the repository root with a part per SDK. The finer decisions below
(prose rewrite vs mechanical swap, claude-only shape, keeping the 33/13 marks,
keeping mermaid/JS, refreshing appendices 02/03/04) have no recorded author
dialogue date in this chain: they are recorded here as author-proposed and must
pass the spec approval gate before plans build on them.

Author-proposed decisions (not revisited by plans or execute once approved):

- Rename means rewriting prose too, not a mechanical identifier swap only.
- Shape is claude-only now; there is no openrouter shelf in this book.
- Doctests keep the existing 33 `no_run` + 13 plain marks as-is, with 0 network
  proven for the plain blocks [P2][P3].
- Pages keeps `mdbook-mermaid` plus the custom JS [P5].
- Appendices 02/03/04 are refreshed in content against `airsdk-claude` 0.1.0,
  not copied verbatim [P9].

In scope: `book/book.toml`, `book/src/SUMMARY.md`, the 25 moved chapter files
[P1], the `book-doctests` crate, and the pages workflow. Out of scope: everything
listed in `## N. Non-goals`.

ADR 0001 (one transport copy per crate) is cited because `book-doctests`
dev-depends on the SDK, which the ADR's narrowed invariant ("no *published*
crate depends on another airsdk crate") permits: `book-doctests` is unpublished
[P9 — ADR text, no probe].

## 2. Source inventory

The source book contributes exactly 25 markdown files [P1]:

- `ch01-00` (1 file: book front matter / part opener).
- `ch02-00` through `ch02-08` (9 files).
- `ch03-00` through `ch03-06` (7 files).
- `ch04-00` through `ch04-03` (4 files).
- `appendix-00`, `appendix-02`, `appendix-03`, `appendix-04` (4 files; there is
  no `appendix-01` in the source set) [P1].

The source `book/book.toml` carries `title = "The claudestacks Book"`,
`site-url = "/claudestacks/"`, a `[preprocessor.mermaid]` section, and
`additional-js = ["mermaid.min.js", "mermaid-init.js"]` entries [P5]. The source `SUMMARY.md` carries one `airsclaude`
section listing these chapters [P6].

The target tree has no `book/` directory [P7] and exactly one workflow file,
`.github/workflows/ci.yml` [P8]. `crates/airsdk-claude` exists at version
`0.1.0` with `publish = false` [P9].

## 3. Rename and prose-rewrite map

Every occurrence of the old crate name is renamed, in both spellings, wherever
it appears in the moved text [P1 — source file list]:

| Old | New | Where it applies |
|---|---|---|
| `airsclaude` (package form) | `airsdk-claude` | prose, `Cargo.toml` snippets, shell commands, `book.toml` if named, doc links |
| `airsclaude` (path form) | `airsdk_claude` | Rust `use` lines and doctest imports in all 46 blocks [P2] (the underscore form is the only one that matches `use airsclaude::…`; verified against `crates/airsdk-claude/src/lib.rs`, which uses `airsdk_claude::`) |
| `airsclaude-transport/` UA literal | `airsdk-claude-transport/` or the `CARGO_PKG_NAME` form per ADR 0001 | any transport prose/examples carried by the book |

Prose rewrite (not mechanical only): sentences that describe the crate, its
history ("vendored from …"), or its relationship to claudestacks are rewritten
so the book reads as the `airsdk-claude` book, not as a find-and-replace of the
airsclaude book. Mechanical-only substitution is rejected at review.

Acceptance: after the move, `grep -rniE 'airs_?claude' book/
crates/book-doctests/ <workflow>` returns zero matches. The optional-underscore
pattern catches both spellings; a bare `airsclaude` grep would miss the
`airsclaude` path form, so it must not be used alone. Any match fails the
gate.

## 4. Book shape (`book.toml`, `SUMMARY.md`, `src/claude/`)

Target layout:

```text
book/
├── book.toml          # title "The airsdk Book", site-url "/airsdk/"
├── src/
│   ├── SUMMARY.md     # claude-only summary (this section)
│   └── claude/        # the 25 moved files [P1], renamed content per §3
├── mermaid.min.js     # kept additional-js asset [P5]
└── mermaid-init.js    # kept additional-js asset [P5]
```

`book/book.toml` [P5 — source keys] (author-proposed values for the approval
gate; plans implement them as stated, they do not choose them):

- `title = "The airsdk Book"` (source: `title = "The claudestacks Book"`).
- `site-url = "/airsdk/"` (source: `site-url = "/claudestacks/"`).
- The `[preprocessor.mermaid]` section is kept, so the 10 mermaid blocks in 8
  files keep rendering [P4].
- `additional-js = ["mermaid.min.js", "mermaid-init.js"]` is kept verbatim, so
  custom JS behaviour survives [P5]; both files move beside `book.toml`.

`book/src/SUMMARY.md`:

- Keeps exactly the moved 25 files' entries [P1]; drops the old `airsclaude`
  section heading name in favour of the new crate name [P6].
- Adds no openrouter shelf and no part for a second provider.
- Every entry links to a file that exists; every moved file is linked (parity
  both ways; see §8).

`book/src/claude/` holds the 25 files [P1] with §3 applied and appendices
02/03/04 refreshed per §7.

## 5. `book-doctests` mechanics

An unpublished crate (workspace member, `publish = false`, never published)
compiles every Rust block in the book [P2]:

- Location: `crates/book-doctests` (author-proposed for the approval gate).
  It lives outside `book/` so `mdbook build` never copies it.
- Dependency: dev-depends on `airsdk-claude` 0.1.0 [P9]. Per ADR 0001's
  narrowed invariant this is allowed only because `book-doctests` is
  unpublished.
- Coverage: all 46 Rust blocks [P2] are compiled — the 33 marked `no_run` are
  compiled but not executed, and the 13 plain blocks are compiled and run.
- Marks are kept as-is: no block is re-marked, split, or annotated to dodge a
  failure; a failing block is fixed in the prose or the code it shows.
- 0 network: none of the 13 plain blocks performs I/O. List L (derived from
  the SDK's I/O surface — `Client::query`/`connect`/`startup` in
  `agent/client.rs`, `stream` in `messages/resource.rs`, `reqwest::Client` in
  `transport/reqwest_impl.rs`, `tokio::process::Command` spawn sites in
  `agent/process/spawn.rs` and `agent/runtime/cli/runtime.rs`): `.send`,
  `.query`, `connect`, `startup`, `reqwest`, `spawn`, `Command::new`,
  `std::process`, `tokio::process`, `reqwest::get`, `query(`, `send(`,
  `stream(`, `receive(`, `listen(`, `TcpStream`, `UdpSocket`, `Client::new`.
  The sweep over plain-block bodies [P3] reports zero hits except adjudicated
  non-network uses (`serde_json::Value::get` ×4, an in-process
  `mpsc::Sender::send` ×1); the same sweep hits `query(` in `no_run` blocks,
  proving it is not vacuous. So `cargo test -p book-doctests` runs keyless in
  CI [P8 — CI has one workflow].

## 6. Pages workflow

A new workflow beside `ci.yml` [P8] builds and deploys the mdBook on pages
events:

- Installs pinned `mdbook@0.4.52` and `mdbook-mermaid@0.16.2` [P10] matching
  the kept preprocessor [P4][P5].
- Runs `mdbook build book/` with the retitled `book.toml` (`site-url
  "/airsdk/"`, kept `additional-js`) [P5]. The build directory is `book/`
  (author-proposed for the approval gate).
- Deploys the built `book/book/` output to Pages; the published site serves
  under `/airsdk/`, and in-book edit URLs (if kept) point at the airsdk repo,
  not claudestacks.
- `mdbook-mermaid` missing from the toolchain fails the build rather than
  silently dropping the 10 diagrams [P4]; see edge case E4.

## 7. Appendices refresh rule

`appendix-00` moves with §3 applied (no content refresh beyond the rename).
`appendix-02`, `appendix-03`, and `appendix-04` are refreshed in content against
`airsdk-claude` 0.1.0 [P9]: each claim about API surface, config keys, error
shapes, or diagnostics is checked against the 0.1.0 sources and rewritten where
the renamed crate differs. Verbatim copy of any of the three appendices fails
review even when `grep -rniE 'airs_?claude'` is clean, because a clean grep
does not prove the content matches 0.1.0.

## 8. Verification gates

Plans must implement these gates in order; the chain is green only when all pass:

1. **File parity.** The target `book/src/claude/` holds exactly the 25 files
   [P1] (names preserved unless the plan renames and records it); no source
   file missing, no extra file unaccounted for.
2. **Rename zero.** `grep -rniE 'airs_?claude' book/ crates/book-doctests/
   <workflow>` returns zero matches (both spellings; see §3).
3. **Summary links both ways.** Every `SUMMARY.md` entry resolves to an existing
   file, and every file under `book/src/claude/` is reachable from `SUMMARY.md`.
4. **`mdbook build book/` passes** with the kept mermaid preprocessor and
   `additional-js` [P4][P5]; warnings deny — any `WARNING` line in the build
   output fails the gate, matching the `-D warnings` spirit of the Rust gate
   (mdbook has no built-in deny flag, so the workflow greps the build log).
5. **Doctests pass.** `cargo test -p book-doctests` compiles all 46 blocks [P2]
   and runs the 13 plain ones keyless with 0 network [P3]; no block re-marked.
6. **`cargo make dod` (or `dod-crate` for touched crates) and `cargo make deny`**
   pass against toolchain 1.94.1 with the workspace lints
   (`unsafe_code = "forbid"`, `unwrap_used` denied, pedantic + nursery clippy).

## 9. Edge cases

- **E1 — Empty chapter file.** A moved file that is empty (or frontmatter-only)
  after the move is kept as a placeholder with its SUMMARY entry intact; plans
  must not silently drop it to satisfy parity — dropping needs an explicit
  spec deviation recorded at plan time.
- **E2 — Duplicate headings/anchors.** Two chapters with the same heading slug
  break in-book links; the plan keeps both files and disambiguates the headings
  in prose (rename rule §3 covers heading text mentioning the old name).
- **E3 — Keyless CI.** The 13 plain blocks run without credentials [P3]; if any
  block needs a key or the network, it must already carry `no_run` [P2] — plans
  must re-mark nothing and instead fix the block's content or fail the gate.
- **E4 — Mermaid toolchain missing.** If `mdbook-mermaid` is absent, the build
  must fail loudly, never ship pages with the 10 diagrams [P4] silently
  unrendered.
- **E5 — SUMMARY drift.** An entry pointing at a missing file, or a moved file
  [P1] with no entry, fails gate 3 even when `mdbook build` still succeeds
  (mdbook ignores unlisted files).
- **E6 — Stale `site-url` / edit URLs.** Any surviving `/claudestacks/` site-url
  [P5] or claudestacks edit link fails review; the site must serve and link
  under the new coordinates.

## 10. Approaches considered

**Recommended: move + rename-in-prose with kept doctest marks and kept
mermaid/JS (§§3–6).** It preserves the proven 33/13 doctest split [P2] with its
0-network property [P3], keeps the 10 diagrams rendering [P4], and satisfies
the author's settled decisions (§1) without re-asking.

**Rejected alternatives:**

- *Mechanical rename only (sed `airsclaude` → `airsdk-claude`).* Rejected: the
  author settled on prose rewrite (§1); history and relationship sentences would
  read wrong.
- *Claude + openrouter shelf now.* Rejected: the author settled on claude-only
  (§1); the milestone's non-goals exclude openrouter-rs work.
- *Re-mark doctests (e.g. mark the 13 plain blocks `no_run` or `ignore`).*
  Rejected: it would hide regressions and discard the proven 0-network runnable
  coverage [P3].
- *Drop `mdbook-mermaid`/JS and convert diagrams to static text.* Rejected: it
  discards the kept rendering pipeline [P4][P5] the author chose to keep.
- *Copy appendices 02/03/04 verbatim.* Rejected: the author requires a refresh
  against 0.1.0 [P9]; verbatim copy risks documenting the old crate.

## 11. Architecture

Only two project rules apply; the rest are N/A to a book move (no runtime code,
no new modules, no public API):

- `workspace.md` — the book lives at the workspace root as `book/` (currently
  absent [P7]), alongside `crates/`, with `book-doctests` as an unpublished
  workspace member dev-depending on `airsdk-claude` [P9]; no published crate
  gains an airsdk dependency (ADR 0001).
- `unit-test-mandate` — the 46 book blocks [P2] are the unit tests of the prose:
  `book-doctests` compiles all of them and executes the 13 plain ones [P3];
  plans name the per-block coverage the way code plans name per-function tests.

N/A: `modularity`, `static-dispatch`, `mod-rs-export-only`, error-handling,
async, and API-shape rules — the deliverable is markdown plus a test-only crate,
not library structure.

## 12. Non-goals

- `airsdk-openrouter` and any openrouter-rs code or docs.
- Archiving claudestacks or deleting/deprecating `airsclaude` on crates.io
  (that release step belongs to the publish chain, not this book chain).
- Messages API or Agent SDK features that airsclaude 0.2.0 does not already
  have.
- Re-theming mdBook beyond the retitle/re-site/kept-JS of §4, or replacing
  `mdbook-mermaid`.
- Restructuring chapters beyond the §3 rename and the §7 appendix refresh
  (no new chapters, no chapter merges/splits unless a plan records the deviation).

## Claim ledger

Source root for P1–P6 and P10 is `/Users/hiraq/Projects/airsstack/claudestacks/book`
(the book still lives in its old home; this workspace has no copy). P7–P9 were
re-run in this checkout
(`/Users/hiraq/.herdr/worktrees/airsdk/airsdk-claude-book-release`). Every
entry names its producing command; outputs are pasted byte-for-byte.

| ID | Claim | Proof (command + verbatim raw output) |
|---|---|---|
| P1 | Source set is exactly these 25 files: `ch01-00-airsclaude-getting-started.md`, `ch02-00-messages-api.md`, `ch02-01-first-call.md`, `ch02-02-streaming.md`, `ch02-03-tools.md`, `ch02-04-cost-and-latency.md`, `ch02-05-richer-input.md`, `ch02-06-structured-results.md`, `ch02-07-models.md`, `ch02-08-building-larger.md`, `ch03-00-agent-sdk.md`, `ch03-01-first-session.md`, `ch03-02-conversations.md`, `ch03-03-controlling-the-agent.md`, `ch03-04-your-code-in-the-loop.md`, `ch03-05-sessions.md`, `ch03-06-interactive.md`, `ch04-00-airsclaude-under-the-hood.md`, `ch04-01-three-pillars.md`, `ch04-02-messages-design.md`, `ch04-03-agent-layers.md`, `appendix-00.md`, `appendix-02-messages-parity.md`, `appendix-03-agent-parity.md`, `appendix-04-divergences.md` (no `appendix-01` in the airsclaude set; the file `appendix-01-claudevs-cli.md` belongs to the claudevs part and does not move) | Command (in `book/src/`): `ls` with the 25 names. Verbatim output lists all 25 names, one per line: `appendix-00.md`, `appendix-02-messages-parity.md`, `appendix-03-agent-parity.md`, `appendix-04-divergences.md`, `ch01-00-airsclaude-getting-started.md`, `ch02-00-messages-api.md`, `ch02-01-first-call.md`, `ch02-02-streaming.md`, `ch02-03-tools.md`, `ch02-04-cost-and-latency.md`, `ch02-05-richer-input.md`, `ch02-06-structured-results.md`, `ch02-07-models.md`, `ch02-08-building-larger.md`, `ch03-00-agent-sdk.md`, `ch03-01-first-session.md`, `ch03-02-conversations.md`, `ch03-03-controlling-the-agent.md`, `ch03-04-your-code-in-the-loop.md`, `ch03-05-sessions.md`, `ch03-06-interactive.md`, `ch04-00-airsclaude-under-the-hood.md`, `ch04-01-three-pillars.md`, `ch04-02-messages-design.md`, `ch04-03-agent-layers.md`. Any missing file would have failed the `ls` with a nonzero exit instead |
| P2 | 46 Rust blocks total: 33 fenced ` ```rust,no_run ` + 13 plain ` ```rust ` | Commands (in `book/src/`, over the P1 file set): `grep -c '^```rust'`, `grep -c '^```rust,no_run'`, `grep -h '^```rust$' \| wc -l`. Verbatim outputs: `46`, `33`, `13`. Per-file `grep -c '^```rust'` output (byte-for-byte): `ch01-00-airsclaude-getting-started.md:0`, `ch02-00-messages-api.md:0`, `ch02-01-first-call.md:3`, `ch02-02-streaming.md:2`, `ch02-03-tools.md:2`, `ch02-04-cost-and-latency.md:4`, `ch02-05-richer-input.md:2`, `ch02-06-structured-results.md:1`, `ch02-07-models.md:1`, `ch02-08-building-larger.md:1`, `ch03-00-agent-sdk.md:0`, `ch03-01-first-session.md:5`, `ch03-02-conversations.md:4`, `ch03-03-controlling-the-agent.md:4`, `ch03-04-your-code-in-the-loop.md:4`, `ch03-05-sessions.md:5`, `ch03-06-interactive.md:3`, `ch04-00-airsclaude-under-the-hood.md:0`, `ch04-01-three-pillars.md:1`, `ch04-02-messages-design.md:3`, `ch04-03-agent-layers.md:1`, `appendix-00.md:0`, `appendix-02-messages-parity.md:0`, `appendix-03-agent-parity.md:0`, `appendix-04-divergences.md:0` (sums to 46) |
| P3 | All 13 plain blocks are local-only with 0 network I/O against list L (§5) | Token sweep over the 13 plain-block bodies extracted with `^```rust\s*$` fences. Hit counts (byte-for-byte): `1 '.send'`, `0 '.query'`, `0 'connect'`, `0 'startup'`, `0 'reqwest'`, `0 'spawn'`, `0 'Command::new'`, `0 'std::process'`, `0 'tokio::process'`, `4 '.get('`, `0 'Client::new'`, `0 'reqwest::get'`, `0 'query('`, `1 'send('`, `0 'stream('`, `0 'interactive'`, `0 'receive('`, `0 'listen('`, `0 'TcpStream'`, `0 'UdpSocket'`. The 6 residual hits are adjudicated non-network, at these source lines: `ch03-04-your-code-in-the-loop.md:61`, `:111`, `:112`, `:164` (`serde_json::Value::get` accessor, not HTTP GET); `ch03-04-your-code-in-the-loop.md:173` (`in-process` prose); `ch03-06-interactive.md:184` (`self.to_ui.send(question)` on an in-process `mpsc::UnboundedSender`). Negative control — the same token set against `ch02-01-first-call.md` + `ch03-01-first-session.md` (which hold `no_run` blocks) hits, e.g. verbatim `ch03-01-first-session.md:27:     let mut stream = query("Say hi in one short sentence.", Options::default()).await?;` (plus lines 54, 108, 132, 179), so the sweep is not vacuous |
| P4 | 10 mermaid blocks in 8 files | Command (in `book/src/`, over the P1 file set): `grep -c '^```mermaid'`. Verbatim per-file output: `ch02-03-tools.md:1`, `ch02-08-building-larger.md:1`, `ch03-00-agent-sdk.md:1`, `ch03-04-your-code-in-the-loop.md:1`, `ch03-06-interactive.md:1`, `ch04-01-three-pillars.md:1`, `ch04-02-messages-design.md:1`, `ch04-03-agent-layers.md:3` (all other P1 files `:0`; sums to 10 across 8 files) |
| P5 | Source `book/book.toml` sets `title = "The claudestacks Book"`, `site-url = "/claudestacks/"`, `[preprocessor.mermaid]` with `command = "mdbook-mermaid"`, and `additional-js = ["mermaid.min.js", "mermaid-init.js"]` | Direct read of `/Users/hiraq/Projects/airsstack/claudestacks/book/book.toml`, quoted verbatim: `[book]` / `title = "The claudestacks Book"` / `authors = ["airsstack"]` / `language = "en"` / `src = "src"`; `[build]` / `create-missing = false`; `[preprocessor.mermaid]` / `command = "mdbook-mermaid"`; `[output.html]` / `site-url = "/claudestacks/"` / `git-repository-url = "https://github.com/airsstack/claudestacks"` / `edit-url-template = "https://github.com/airsstack/claudestacks/edit/main/book/{path}"` / `additional-js = ["mermaid.min.js", "mermaid-init.js"]`. Both JS files exist beside `book.toml` (`mermaid.min.js`, `mermaid-init.js` per `ls`) |
| P6 | Source `SUMMARY.md` carries one `airsclaude` section listing the chapters | Direct read of `/Users/hiraq/Projects/airsstack/claudestacks/book/src/SUMMARY.md`, quoted verbatim: the heading line is `# airsclaude`, followed by entries `- [Getting Started](ch01-00-airsclaude-getting-started.md)` through `- [How the Agent SDK Is Built](ch04-03-agent-layers.md)`. Note: the live source `SUMMARY.md` is wider than this chain — it also carries `# claudevs`, `# The Plugin Suite`, and `# Appendix` sections (ch05–ch15, `introduction.md`, `appendix-01-claudevs-cli.md`) that do NOT move; only the `# airsclaude` section's 21 chapter entries plus the 4 appendix entries move |
| P7 | Target tree has no `book/` | Command (this checkout root): `ls book`. Verbatim output: `ls: book: No such file or directory` |
| P8 | Target has exactly one workflow, `.github/workflows/ci.yml` | Command (this checkout root): `ls .github/workflows/`. Verbatim output: `ci.yml` |
| P9 | `crates/airsdk-claude` exists at `0.1.0` with `publish = false` | Direct read of `crates/airsdk-claude/Cargo.toml`, quoted verbatim: `name        = "airsdk-claude"`, `version     = "0.1.0"`, `publish      = false` |
| P10 | Source pins `mdbook@0.4.52` and `mdbook-mermaid@0.16.2` in both the pages and CI workflows | Direct read of `/Users/hiraq/Projects/airsstack/claudestacks/.github/workflows/pages.yml` line 45, quoted verbatim: `tool: mdbook@0.4.52,mdbook-mermaid@0.16.2`; and of `ci.yml` lines 154–159, quoted verbatim: `mdbook-mermaid 0.16.2 is` / `the last release for mdBook 0.4.` with `tool: mdbook@0.4.52,mdbook-mermaid@0.16.2` |

Every behaviour or external-fact sentence above carries its ledger citation
(`[Pn]`) beside it; milestone/ADR citations name their document, not a probe.
