---
status: approved
created: 2026-11-28
built-on: 03568676f04b
adrs: [0001]
---

# Spec: Move openrouter-rs into crates/airsdk-openrouter

Move the `openrouter-rs` 0.1.0 source tree from openrouter-rs into this
workspace as `crates/airsdk-openrouter` version 0.1.0, a fresh copy with no git
history, renamed throughout, with the transport drift check from ADR 0001, the
guides ported 1:1 into `book/src/openrouter/`, and the whole gate
(`cargo make dod`, `deny`) green.

## 1. Premises and scope

The chain intent is approved and the board row reads `intent approved / design`
[P1]. The milestone goal is the moved crate with tests, trybuild fixtures,
examples, the transport drift check, book guides compiling through
`book-doctests`, and a first crates.io release
[roadmaps/foundation/02-airsdk-openrouter.md:6-19]. This chain moves code and
guides and closes with the 0.1.0 crates.io release (§8 step 7); archiving
openrouter-rs belongs to milestone `foundation/03` and is untouched here
[P1, roadmaps/foundation/03-close-out.md].

The move is a verbatim copy plus a mechanical rename, not a redesign: no API
changes, no new features, no behavior changes of any kind (milestone
non-goals: no `openrouter-cli`, no endpoints beyond chat completions and
models) [roadmaps/foundation/02-airsdk-openrouter.md:21-25]. Anything the copy
surfaces that wants a behavior change goes back to the author as a redesign,
not into the move.

## 2. Source inventory (what moves)

Source root (outside this worktree):
`/Users/hiraq/Projects/airsstack/openrouter-rs/crates/openrouter-rs/`, package
`openrouter-rs` 0.1.0 [P4]. Target: `crates/airsdk-openrouter/`, which does not
exist yet (`ls crates/` shows only `airsdk-claude` and `book-doctests`, and the
workspace glob `members = ["crates/*"]` auto-joins it) [P14].

What the copy brings, exactly:

- `src/`: 49 `.rs` files [P3]. Top level holds `lib.rs, client.rs, config.rs,
  error.rs, builder.rs, auth.rs, headers.rs (pub(crate)),
  prelude.rs, wire_helpers.rs, test_support.rs` (10 files) and dirs `chat/
  (17 files), models/ (3), types/ (12: `mod.rs` + 11 newtypes), transport/
  (7)` [P3].
- `tests/`: 8 entries: `builder_compile.rs` (the trybuild driver),
  `compile_fail/` (3 cases × `.rs`/`.stderr`: `chat_missing_messages`,
  `chat_missing_model`, `client_missing_api_key`), `compile_pass/`
  (`full_chat_request.rs`) [P3]. No `snapshots/` directory and no `.snap`
  files exist anywhere under the source crate [P9].
- `examples/`: 4 flat `[[example]]` targets (`01_chat, 02_streaming, 03_tools,
  04_caching`), declared in the member `Cargo.toml` [P4].
- `docs/`: 26 files: `README.md`, `tutorials/` (2: first-completion,
  streaming-responses), `how-to/` (8), `explanation/` (5), `reference/` (10)
  [P3]. Crate-level `README.md` moves with the crate; no `CHANGELOG.md`
  exists in the source, so one is created new at 0.1.0 (§3) [P4, P9].
- Dependencies: 12 runtime entries (`serde, serde_json, thiserror, secrecy,
  url, http, bytes, futures-core, pin-project-lite, async-trait, reqwest
  0.13.4 no-default rustls/stream/http2, eventsource-stream`) and 4 dev-deps
  (`tokio` full+test-util, `futures-util, mockall, trybuild`), every one
  `{ workspace = true }` [P4]. No `nix`, no `wiremock`/`insta`/`tempfile`:
  the crate has no unix-only code and no snapshot tests [P9].

## 3. Rename map

The strings `openrouter-rs` / `openrouter_rs` occur on 116 lines across the
move scope, with `openrouter_rs` in path form in 33 `src/` files [P8]. Every
occurrence is rewritten by spelling, with no semantic judgment calls:

| Spelling | Where | Becomes |
|---|---|---|
| `openrouter-rs` (package) | `Cargo.toml` name, README/CHANGELOG/docs prose, book-snippet Cargo lines | `airsdk-openrouter` |
| `openrouter_rs::` / `openrouter_rs` (path) | all `use` lines, doctest `use` lines, `.stderr` diagnostics, example bodies | `airsdk_openrouter::` / `airsdk_openrouter` |
| `openrouter-rs-transport/` UA literal + doc | `transport/reqwest_impl.rs:49` and its doc line, test message `:248` | `airsdk-openrouter-transport/` form (§4), not a plain rename [P6] |
| `github.com/airsstack/openrouter-rs…` links | crate `README.md`, `docs/`, rustdoc link targets | `github.com/airsdk…` (assumption A4) |
| `OPENROUTER_API_KEY`, `x-openrouter-*` headers | `lib.rs:15` doctest, `headers.rs:27-31`, `chat/resource.rs`, examples | byte-identical: provider surface, not crate identity (§9, precedent P13) |

A new `CHANGELOG.md` is created at 0.1.0 with a provenance line
(`openrouter-rs 0.1.0`); there is no older history to carry (assumption A5,
precedent P13, corrected per review: the source has no CHANGELOG) [P9].

## 4. Transport and the drift check (ADR 0001)

ADR 0001 (approved, sealed `ec36c49651d9`) keeps one transport copy per crate
and fixes the canonical text: on every differing line the moved crate takes
openrouter-rs's wording, and the default UA is built from `CARGO_PKG_NAME`
[.claudestacks/sdlc/adrs/0001:49-68]. For this move the source copy already IS the canonical
text: `reqwest_impl.rs:56` builds the UA from `env!("CARGO_PKG_NAME")`,
`:49` documents the `openrouter-rs-transport/<version>` form, and `:235`
states the UA "cannot go stale on a rename" [P6]. So the transport move is a
rename-only copy: after re-pathing doctest `use` lines, the only differences
from `airsdk-claude`'s copy are the crate's own name in two spellings — path
form (`airsdk_openrouter`) in doctest `use` lines, package form
(`airsdk-openrouter`) in the `try_new` doc and the UA test assertion
[.claudestacks/sdlc/adrs/0001:59-61, P6]. With name `airsdk-openrouter` at 0.1.0 the default UA
builds as `airsdk-openrouter-transport/0.1.0` (same `CARGO_PKG_NAME` mechanism
the ADR probed for `airsdk-claude-transport/0.1.0`) [P6, .claudestacks/sdlc/adrs/0001:53-61].
The `default_user_agent_names_this_crate` test (openrouter-rs-only) is
carried over with its assertion re-pointed at the new package form [P6].

The drift check lands in THIS chain (ADR term 2: it arrives with the second
copy) [.claudestacks/sdlc/adrs/0001:62-65]. Form: a repo script (e.g.
`scripts/check-transport-drift.sh`) that diffs
`crates/airsdk-claude/src/transport` against
`crates/airsdk-openrouter/src/transport` file by file after replacing each
crate's path form and package form with one placeholder, failing on any other
difference or any file present in only one copy; wired into CI and as a
`cargo make` task [.claudestacks/sdlc/adrs/0001:62-65]. The placeholder rule covers exactly the
two name spellings, so it cannot hide real differences [.claudestacks/sdlc/adrs/0001:62-65].

## 5. Manifest and workspace changes

- Root `Cargo.toml`: NO new `[workspace.dependencies]` versions. The source
  workspace table is a strict subset of this workspace's at identical versions
  (`http 1.4.1, bytes 1.11.1, futures-core 0.3.32, futures-util 0.3.32
  std-only, pin-project-lite 0.2.17, reqwest 0.13.4 rustls/stream/http2,
  eventsource-stream 0.2.3, serde 1.0.228 derive, serde_json 1.0.150,
  thiserror 2.0.18, async-trait 0.1.89, url 2.5.8, secrecy 0.10.3, tokio
  1.52.3, mockall 0.14.0, trybuild 1`); the target root only ADDS
  (`tokio-util, tracing, tempfile, wiremock, insta, base64, ratatui` for the
  claude crate) [P5]. Member entries use `{ workspace = true }` throughout;
  the member dev-dep keeps `tokio` with `full, test-util` features at the
  member level, matching the source [P4, P5, R4].
- Member `crates/airsdk-openrouter/Cargo.toml`: `name =
  "airsdk-openrouter"`, `version = "0.1.0"`, `publish = false` (flipped by the
  release step), inherited edition/rust-version/license/repository/authors,
  `description`, `keywords`, `categories`, `readme = "README.md"` carried from
  the source package block, all 4 `[[example]]` targets with unchanged paths,
  `[lints] workspace = true` [P4, R4]. No `[[bin]]`, no `exclude` beyond what
  the claude member carries for its testchild (there is no test-child binary
  here), no `[package.metadata.dist]` (nothing it would say names this crate)
  [P4, P9].
- `Cargo.lock`: grows with the moved dependency closure (all versions already
  pinned, so no new pins) [P5]. `cargo-deny` stays green under the existing
  policy (`multiple-versions deny`, `wildcards deny`, crates.io-only sources):
  porting exact source versions keeps one version per crate [P5, deny.toml].
- Directory name already equals crate name (`crates/airsdk-openrouter`), per
  the naming rule [R4, P14].

## 6. Toolchain, trybuild, and fixtures

- `rust-toolchain.toml` already pins `channel = "1.94.1"` in this workspace,
  identical to both source repos (both pin it exactly because trybuild
  fixtures assert verbatim rustc diagnostics) [P10]. Nothing changes here.
- All 3 `.stderr` fixtures move byte-exact first; they contain `openrouter_rs`
  paths in type-state diagnostics (e.g. `client_missing_api_key.stderr:1`
  names `ClientBuilder<openrouter_rs::builder::Missing, ReqwestTransport>`)
  [P7], so after the rename they MUST be re-blessed with
  `TRYBUILD=overwrite cargo test -p airsdk-openrouter --test builder_compile`
  and the resulting diffs read line by line — a changed message is a
  user-visible change, per the pin comment in both source toolchains [P10].
  The `compile_pass/full_chat_request.rs` moves unchanged [P3].
- There are no insta snapshots to carry (none exist in the source) [P9], so
  no `--accept` step exists and any snapshot-looking file in the target tree
  fails verification (§8).

## 7. Book and book-doctests (1:1 port, author chose)

- `docs/` (26 files: `README.md`, `tutorials/`, `how-to/`, `explanation/`,
  `reference/`) ports 1:1 into `book/src/openrouter/` preserving relative
  paths; only crate-identity strings change per the §3 map [P3, P8]. No
  chapter renumbering, no prose rewrite (author decision recorded this task).
- `book/src/SUMMARY.md` gains an OpenRouter part beside the airsdk-claude
  part (today: `# airsdk-claude` + `# Appendix`, 32 lines) [P12].
- `crates/book-doctests`: gains an `airsdk-openrouter` dev-dependency (path +
  version, same form as the existing `airsdk-claude 0.1.0` entry) [P12] and
  transcribes the ported chapters' Rust blocks as doctests under the same
  contract as the claude transcriptions: `no_run` fences compile but never
  execute, plain blocks compile and run, blocks need no credentials and no
  network, and a failing doctest is fixed in the chapter or the SDK code,
  never by editing the transcription [P12, crates/book-doctests/src/lib.rs:1-17].

## 8. Verification

In order, each a gate (stop on red):

1. File-set parity: `src/` holds 49 `.rs` files; `tests/` holds the §2 set;
   4 `[[example]]` targets resolve; `book/src/openrouter/` holds the 26
   ported files; `grep -rni 'openrouter.rs\|openrouter_rs'` over the moved
   tree returns nothing except the CHANGELOG provenance line and provider
   surface (`OPENROUTER_API_KEY`, `x-openrouter-*`), and a case-insensitive
   pass also covers capitalized stragglers (control: the same greps over the
   source tree return the §3/P8 hits) [P3, P8, P11].
2. Transport check: `diff -ru crates/airsdk-claude/src/transport
   crates/airsdk-openrouter/src/transport` after placeholder substitution
   shows nothing; the drift-check script exits 0; the UA assertion
   `airsdk-openrouter-transport/0.1.0` holds [P6, §4].
3. `cargo make dod-crate airsdk-openrouter` exits 0 (fmt-check, clippy
   `--all-targets --all-features -D warnings`, rustdoc with
   `RUSTDOCFLAGS="-D warnings"`, tests, doctests) [Makefile.toml].
   Full `cargo make dod` before the execute stage.
4. `cargo make deny` exits 0 (no duplicate versions from the ported table,
   no wildcards, licenses within the allow list) [deny.toml, P5].
5. `cargo metadata --format-version 1 > /dev/null` succeeds and `cargo tree
   -d` reports no unexpected duplicates [R4].
6. Book: `mdbook build book/` succeeds with the new part; `cargo test -p
   book-doctests` passes (every ported Rust block compiles, keyless, no
   network) [P12].
7. Release: `publish = false` flipped, `cargo publish --dry-run -p
   airsdk-openrouter` green, version 0.1.0 live on crates.io with the
   ported README rendered [A1].

## 9. Edge cases

- **Empty inputs:** the enumerated file set (§2) is exact — an empty
  `src/<dir>/` or missing fixture after copy fails verification step 1,
  never silently passes. A stray `.snap` anywhere in the new tree fails
  verification (the source has none) [P3, P9].
- **Duplicate registration:** `members = ["crates/*"]` auto-joins the crate;
  no second registration point exists. A duplicate dep version introduced by
  the port fails `deny` (`multiple-versions deny`), which is the intended
  tripwire [P14, P5].
- **Rename collisions:** no `airsdk_openrouter` / `airsdk-openrouter` string
  exists anywhere in the target tree today (the directory does not exist),
  so the rename cannot collide with existing text — verified before editing
  (empty result is the precondition) [P14]. Case-insensitive greps cover
  capitalized stragglers.
- **Env-var / config surface:** provider names (`OPENROUTER_API_KEY`) and
  wire headers (`x-openrouter-cache*`) plus `config.rs` defaults stay
  byte-identical; only crate-identity strings move (§3). The
  `Config`/`Builder` type-state API is unchanged, so the trybuild fixtures
  pin the same contracts under the new path (§6, precedent P13).
- **No unix-only code:** unlike the claude move there is no `nix` dep and no
  `cfg(unix)` gating to carry [P9].
- **Book links inside moved files:** rustdoc and markdown links pointing at
  openrouter-rs URLs are rewritten per §3; the existing `book/src/claude/`
  chapters and appendix are NOT touched by this chain [P12].
- **Packaging:** `publish = false` stays until the release step; the crate
  carries no binary, so no `exclude`/`dist` carve-outs are needed [P4].

## 10. Approaches

**Recommended: verbatim copy + mechanical rename + drift check (§§2–§7).**
The source is already gate-green under an identical lint policy and an
identical toolchain pin [P10]; the only deltas are identity strings, the
re-blessed `.stderr` files, and the new drift check. Smallest diff, fully
verifiable by §8 steps 1–2.

**Rejected: history-preserving move (`git mv` / subtree / filter-repo).**
Contradicts the intent's explicit "fresh copy with no git history". The
old history stays readable in the archived openrouter-rs repo.

**Rejected: re-scaffold module by module.** Same end state at higher risk:
hand-porting 49 files invites transcription drift that §8 step 1 could not
distinguish from rename noise, with no benefit since the module layout
already satisfies the guideline rules (§11).

## 11. Architecture (guideline rules applied)

Per `guideline-rust-guidelines` (SKILL.md gate + references). This move adds
no new design; the section records that the moved tree already conforms and
what the move must not regress:

- **mod-rs-export-only [R1]:** the source layout is one concept per file
  (`transport/` = 7 single-concept files: `mod, contract, body, collect,
  error, http_transport, reqwest_impl`; `types/` = 12 files
  (`mod.rs` + 11 newtypes)
  [P3]; the copy preserves file boundaries 1:1 — no merging, no
  `<concept>_<qualifier>` splits. `mod.rs` / `lib.rs` stay export-only
  tables of contents.
- **Modularity, one concept ⇄ one type [R2]:** the rename introduces no new
  types and no duplicate types; `Transport` remains the single canonical
  trait, deliberately copied per crate under ADR 0001 with the drift check
  from §4, so no shared abstraction is created here.
- **Static dispatch [R3]:** the `Transport` / `HttpTransport` generic-bound
  design and the `ReqwestTransport` concrete handle move unchanged; the move
  adds no `Box<dyn Trait>` and no new public `dyn` surface.
- **Workspace layout [R4]:** member inherits metadata/deps/lints from the
  root, directory equals crate name, profiles stay root-only, one committed
  `Cargo.lock`; verification adds `cargo metadata` / `cargo tree -d` (§8.5).
- **Unit-test mandate [R5]:** colocated `#[cfg(test)] mod tests` blocks move
  inside their files untouched (including the carried-over
  `default_user_agent_names_this_crate` test); the 8 `tests/` files
  complement but do not replace them. Doctests are re-pathed
  (`airsdk_openrouter::`) and run under the `--doc` gate step.

## 12. Open assumptions (author to confirm; main thread owns)

- **A1.** Scope boundary: this chain moves code and guides and closes
  with the crates.io 0.1.0 first release (§8 step 7), as the intent's
  Desired outcome requires.
- **A2.** No API/behavior change of any kind, however small or "obvious".
- **A3.** Version restarts at exactly `0.1.0`; `publish = false` until the
  release step.
- **A4.** Link re-homing: `github.com/airsstack/openrouter-rs…` →
  `github.com/airsstack/airsdk…`; `docs/README.md` becomes the
  `book/src/openrouter/` index page.
- **A5.** A new `CHANGELOG.md` is created at 0.1.0 noting provenance
  (`openrouter-rs 0.1.0`); there is no pre-0.1.0 file to carry.
- **A6.** Drift-check form (§4): repo script + CI job + `cargo make` task;
  placeholder covers exactly the two name spellings. Override: different
  harness, same semantics.

## N. Non-goals

- `openrouter-cli` or any binary.
- Endpoints beyond chat completions and models.
- Archiving the openrouter-rs repository (milestone `foundation/03`).
- Any Messages API / Agent SDK feature the source lacks.
- Any new shared crate (e.g. `airsdk-transport`) — ADR 0001 forbids it
  pending a superseding ADR.
- Rewriting the ported guides beyond the §3 rename (no chapter
  renumbering — author chose 1:1).

## Claim ledger

`P*` = throwaway probe run for this spec (outputs recorded here; probes
deleted). `R*` = guideline reference read in this task. File citations are
`path:line` opened or listed in this task.

| # | Claim | Proof |
|---|---|---|
| P1 | Intent approved; board row `intent approved / design`; 03 untouched | `intent.md:1-6` (`status: approved`, `milestone: foundation/02`); `status.sh` row: `2026-11-28-move-airsdk-openrouter / intent approved / design` |
| P2 | `built-on` fingerprint of intent | `fingerprint.sh <chain>/intent.md` → `03568676f04b` (run twice, identical; frontmatter excluded so the approval flip did not move it) |
| P3 | `src/` 49 files; `tests/` 8 entries; 4 examples; `docs/` 26 files | `find src -name '*.rs' \| wc -l` → `49`; `ls tests/` → driver + `compile_fail/` (3×2) + `compile_pass/` (1); `ls examples/` → 4 files; `find docs -type f \| wc -l` → `26` |
| P4 | Package 0.1.0; 12+4 deps all workspace-inherited; 4 `[[example]]` | Member `Cargo.toml [package]`: `name openrouter-rs / version 0.1.0 / publish.workspace = true`; `[dependencies]` 12 entries + `[dev-dependencies]` 4 entries, all `{ workspace = true }`; `grep -c '\[\[example\]\]'` → `4` |
| P5 | Source ws table ⊆ target ws table at identical versions | `sed` of both `[workspace.dependencies]` blocks: every source entry matches the target's version/features; target only adds `tokio-util, tracing, tempfile, wiremock, insta, base64, ratatui` |
| P6 | UA built from `CARGO_PKG_NAME`; literal + doc + test lines | `reqwest_impl.rs:56` `env!("CARGO_PKG_NAME")`; `:49` doc `openrouter-rs-transport/<version>`; `:235` "cannot go stale" comment; `:247-248` test literal + message |
| P7 | `.stderr` fixtures name the old crate path | `client_missing_api_key.stderr:1` names `ClientBuilder<openrouter_rs::builder::Missing, ReqwestTransport>` |
| P8 | Rename surface: 116 line-hits, 33 files path-form | `grep -rn 'openrouter-rs\|openrouter_rs' src tests examples Cargo.toml README.md` → `116` lines; `grep -rln 'openrouter_rs' src` → `33` files |
| P9 | No `nix`, no snapshots, no testchild, no CHANGELOG | `grep nix` over both manifests → empty; `ls tests/` → no `snapshots/`; `find -name '*.snap'` → empty; no `[[bin]]` in member manifest; `find <repo> -iname 'CHANGELOG*'` → empty (re-run in review) |
| P10 | Toolchain 1.94.1 everywhere; lint tables identical | Both `rust-toolchain.toml` `channel = "1.94.1"` + trybuild-verbatim comments; both `[lints]` tables match line for line |
| P11 | Provider surface: env + wire headers | `lib.rs:15` `OPENROUTER_API_KEY` doctest; `headers.rs:27-31` five `x-openrouter-*` consts; `chat/resource.rs:151-181` header use; `04_caching.rs:10,17` + `03_tools.rs:7` env use |
| P12 | Book + doctests current shape | `ls book/src/` → `claude/ SUMMARY.md`; `SUMMARY.md` 32 lines (`# airsdk-claude` + `# Appendix`); `book-doctests/Cargo.toml` dev-dep `airsdk-claude 0.1.0`; `lib.rs:1-17` transcription contract |
| P13 | 01-spec precedent for mechanics | `2026-11-26-move-airsdk-claude/spec.md` §§3–6 (rename map), §8 (env invariance, CHANGELOG restart), §§10–11 (rules, assumptions) |
| P14 | Target dir absent; glob auto-joins; no collisions | `ls crates/` → `airsdk-claude, book-doctests` only; root `members = ["crates/*"]`; `grep airsdk_openrouter` over target tree → empty |
| R1 | mod-rs-export-only rule | `.agents/skills/guideline-rust-guidelines/references/mod-rs-export-only.md` (export-only `mod.rs`, one concept per sibling, four-question `//!` block) |
| R2 | Modularity rule | `references/modularity.md` (no God object, no duplicate types, canonical-type test) |
| R3 | Static-dispatch rule | `references/static-dispatch.md` (generics default; `Box<dyn>` needs `// dyn:` justification) |
| R4 | Workspace rule | `references/workspace.md` (inheritance, dir=name, `cargo metadata` + `cargo tree -d` DoD additions) |
| R5 | Unit-test mandate | `references/unit-test-mandate.md` (colocated `#[cfg(test)]`, 5 exemptions, integration tests complement) |

