---
status: approved
created: 2026-11-28
built-on: 2c86adbb25ec
adrs: [0001]
---

# Spec: Move airsclaude into crates/airsdk-claude

Move the `airsclaude` 0.2.0 source tree from claudestacks into this workspace as
`crates/airsdk-claude` version 0.1.0, a fresh copy with no git history, renamed
throughout, with its transport rewritten to ADR 0001's canonical text and the
whole gate (`cargo make dod`, `deny`) green.

## 1. Premises and scope

The chain intent is approved and the board row reads `intent approved / design`
(the design stage owns this spec) [P13]. The milestone goal is the moved crate
with tests, trybuild/insta fixtures, examples, and test-child binary passing
the gate, plus the transport decision recorded (already done in ADR 0001)
[roadmaps/foundation/01-airsdk-claude.md:6-19]. This chain moves code only: the
book chapters, the `book-doctests` crate, the pages workflow, the crates.io
publish, and the `airsclaude` deprecation each belong to their own chains
(`2026-11-26-book`, `2026-11-26-publish-and-retire`, both still intent-draft
parked) and this spec touches none of their files [P13 board output].

The move is a verbatim copy plus a mechanical rename, not a redesign: no API
changes, no new features, no behavior changes of any kind (milestone non-goal:
no Messages/API or Agent SDK features beyond airsclaude 0.2.0)
[roadmaps/foundation/01-airsdk-claude.md:21-25]. Anything the copy surfaces
that wants a behavior change goes back to the author as a redesign, not into
the move.

## 2. Source inventory (what moves)

Source root (outside this worktree):
`/Users/hiraq/Projects/airsstack/claudestacks/crates/airsclaude/`, package
`airsclaude` 0.2.0 [P2]. Target: `crates/airsdk-claude/`, currently an empty
stub (`version = "0.0.0"`, `publish = false`, one crate-doc comment, no items)
[P14].

What the copy brings, exactly:

- `src/`: 132 `.rs` files [P1]. Top level holds `lib.rs, client.rs, config.rs,
  error.rs, builder.rs, auth.rs, headers.rs (pub(crate)), retry.rs,
  prelude.rs, wire_helpers.rs (pub(crate)), test_support.rs`, `src/bin/`,
  and dirs `agent/ messages/ models/ types/ transport/` [P1]. Crate root
  carries `#![forbid(unsafe_code)]` (`src/lib.rs:41`) [P12].
- `src/bin/airsclaude-agent-testchild.rs`: one integration-test stand-in
  binary, `[[bin]] name = "airsclaude-agent-testchild"` [P2]. It stays
  excluded from the package (`exclude` lists its path) so `cargo install`
  never ships it [P2].
- `tests/`: 20 entries: 17 integration-test `.rs` files (16 test files plus
  `builder_compile.rs`, the trybuild driver), `compile_fail/` (3 cases ×
  `.rs`/`.stderr`), `compile_pass/full_builder.rs`, `snapshots/` (2 named
  snaps: `messages_snapshot__snapshot_minimal_request.snap`,
  `messages_snapshot__snapshot_request_with_optional_params.snap`) [P4]. The
  driver pins 4 cases: two `compile_fail` builder cases, one `compile_fail`
  request case each for model/max-tokens, one `compile_pass` [P4].
- `examples/`: 25 `[[example]]` targets; `examples/messages/` holds 11
  programs (`01_hello` … `11_coding_agent`) and `examples/agent/` holds 14
  (`01_query` … `14_agent_console`), each dir with `main.rs` + `README.md`
  [P5].
- `docs/`: `architecture.md`, `divergences.md`, `README.md`, plus
  `agent-sdk/` and `messages-sdk/` (each `explanation.md`,
  `feature-parity.md`, `how-to.md`, `tutorial.md`) [P6]. Crate-level
  `README.md` and `CHANGELOG.md` move with the crate [P6].
- Dependencies: 16 runtime entries (`serde, serde_json, thiserror, secrecy,
  tracing, url, http, bytes, reqwest 0.13.4 no-default rustls/stream/http2,
  futures-core, pin-project-lite, async-trait, tokio process+fs, tokio-util,
  eventsource-stream`) plus unix-only `nix 0.29.0` (`signal`, `process`), and
  9 dev-deps (`tokio` full+test-util, `mockall, wiremock, futures-util,
  trybuild, insta, tempfile, base64, ratatui`) [P3]. All except `nix` resolve
  through the source workspace (`{ workspace = true }`); sibling-only deps
  (`airsl, clap, regex, walkdir, serde-saphyr, toml, pulldown-cmark`, the
  `airsclaude/claudevs` member entries) do NOT move [P3].

## 3. Rename map

The string `airsclaude` occurs in 131 files across the full move scope
(`src/` 50, `tests/` 25, `examples/` 52, `docs/` 1, crate `README.md`,
`CHANGELOG.md`, `Cargo.toml` 1 each) [P9]. Every occurrence is rewritten by
spelling, with no semantic judgment calls:

| Spelling | Where | Becomes |
|---|---|---|
| `airsclaude` (package) | `Cargo.toml` name, README/CHANGELOG/docs prose, book-snippet Cargo lines | `airsdk-claude` |
| `airsclaude::` / `airsclaude_` (path) | all `use` lines, doctest `use` lines, transport doctests | `airsdk_claude::` / `airsdk_claude_` |
| `airsclaude-agent-testchild` | `[[bin]]` name, `exclude` entry, test-spawn references | `airsdk-claude-agent-testchild` |
| `airsclaude-transport/` UA literal + doc | `transport/reqwest_impl.rs:55` and its doc line | replaced by the ADR 0001 canonical form (§4), not by a plain rename [P7] |
| `github.com/airsstack/claudestacks…` links | crate `README.md`, `docs/`, rustdoc link targets | `github.com/airsstack/airsdk…` (assumption A4) |
| `airsstack.github.io/claudestacks/` links | crate docs prose | new book site URL owned by the book chain (assumption A4) |

`ANTHROPIC_API_KEY`-style provider env names are provider surface, not crate
identity, and do not change. CHANGELOG history below the new 0.1.0 entry is
restarted, not carried (assumption A5).

## 4. Transport canonical text (ADR 0001)

ADR 0001 (approved, sealed `ec36c49651d9`) keeps one transport copy per crate
and fixes the canonical text: on every differing line the moved crate takes
openrouter-rs's wording [adrs/0001:49-68]. The recorded diff (claudestacks
`6e3a47d` vs openrouter-rs `632256a`) shows the only differences are the
`mod.rs` module-doc sentence, `try_new_with_user_agent` prose,
`CARGO_PKG_NAME`-built UA, the neutral test literal, and the
`default_user_agent_names_this_crate` test [P7]. Concretely the move:

1. Copies `contract.rs, collect.rs, http_transport.rs` as renamed (they differ
   from openrouter-rs's in nothing) [P7].
2. Takes openrouter-rs's text for `mod.rs` (the "carried in-tree" sentence),
   `body.rs`/`error.rs`/`reqwest_impl.rs` doctest `use` lines (path form
   only), `try_new_with_user_agent` prose ("my-app/1.0.0" form), `try_new`
   doc, the `CARGO_PKG_NAME`-built UA, the neutral test literal, and the
   `default_user_agent_names_this_crate` test with its comment re-pointed:
   the source comment's `docs/reference/client-and-config.md` clause (an
   openrouter-rs-only doc path; the moved crate has no `docs/reference/`)
   is replaced so the comment reads "The default UA is built from
   `CARGO_PKG_NAME`, so it cannot go stale on a rename. This pins the
   other half — that the name it produces is the one `try_new`'s doc
   comment promises a caller will see on the wire." [adrs/0001:53-61, P7,
   P15].
3. After that, the two copies differ only in the crate's own name in two
   spellings: path form (`airsdk_claude`) in doctest `use` lines, package
   form (`airsdk-claude`) in the `try_new` doc and the UA test assertion
   [adrs/0001:59-61]. With name `airsdk-claude` at 0.1.0 the default UA
   builds as `airsdk-claude-transport/0.1.0` (probe-built and observed)
   [P7].
4. No drift check lands in this chain: with one copy there is nothing to
   compare; the check arrives with the second copy (milestone
   `foundation/02`) [adrs/0001:62-65].

## 5. Manifest and workspace changes

- Root `Cargo.toml`: add `[workspace.dependencies]` entries for every dep
  in §2 at the exact source versions (e.g. `tokio 1.52.3` with
  `rt, rt-multi-thread, macros, sync, time, io-util`; `reqwest 0.13.4`
  no-default `rustls, stream, http2`; `nix` stays a member-level
  unix-only dep at `0.29.0`, not a workspace entry, matching the source)
  [P3, P14]. The root today has no `[workspace.dependencies]` table at all
  [P14]. Member entries use `{ workspace = true }` throughout, except `nix`
  (member-level, unix-only, matching the source); no other hard-coded
  versions in the member (workspace.md rule) [R4].
- Member `crates/airsdk-claude/Cargo.toml`: `name = "airsdk-claude"`,
  `version = "0.1.0"`, `publish = false` (the publish chain flips it),
  inherited edition/rust-version/license/repository/authors, `description`,
  `keywords`, `categories`, `readme = "README.md"` carried from the source
  package block, `exclude` with the renamed testchild path, the renamed
  `[[bin]]`, all 25 `[[example]]` targets with renamed paths, `[lints]
  workspace = true` [P2, P14].
- Source `Cargo.toml:25-26` carries `[package.metadata.dist] dist = false`
  ("The crate's only binary is a test helper…"): it names no crate
  identity and its rationale still holds under the rename, so it carries
  over unchanged [P2b].
- `Cargo.lock`: grows with the moved dependency closure (today it holds only
  the stub entry) [P14]. `cargo-deny` stays green under the existing policy
  (`multiple-versions deny`, `wildcards deny`, crates.io-only sources):
  porting exact source versions keeps one version per crate [P3, deny.toml].
- Directory name already equals crate name (`crates/airsdk-claude`), per
  the naming rule [R4, P14].

## 6. Toolchain, trybuild, and fixtures

- `rust-toolchain.toml` already pins `channel = "1.94.1"` in this workspace,
  identical to both source repos (both pin it exactly because trybuild
  fixtures assert verbatim rustc diagnostics) [P10]. Nothing changes here.
- All 3 `.stderr` fixtures move byte-exact first; they will almost certainly
  contain `airsclaude` paths (type-state diagnostics name the crate), so
  after the rename they MUST be re-blessed with
  `TRYBUILD=overwrite cargo test -p airsdk-claude --test builder_compile`
  and the resulting diffs read line by line — a changed message is a
  user-visible change, per the pin comment in both source toolchains [P10].
  The `compile_pass/full_builder.rs` moves unchanged [P4].
- The 2 insta snapshot bodies move byte-identical and must pass unmodified
  (`messages_snapshot`); only each file's `source:` metadata line is
  re-pathed (`crates/airsclaude/…` → `crates/airsdk-claude/…`), since both
  snaps carry the old path there and nothing else crate-identifying [P2b].
  Any insta body drift is a real behavioral difference and fails the move,
  never an `--accept` [P4].

## 7. Verification

In order, each a gate (stop on red):

1. File-set parity: `src/` holds 132 `.rs` files; `tests/` holds the §2
   set; 25 `[[example]]` targets resolve; `grep -rni 'airsclaude'` over
   the moved tree returns nothing, and a second pass for `openrouter`
   (case-insensitive) also returns nothing, so no canonical-text straggler
   from §4 survives (control: the same greps over the source tree return
   the §2/§3 hits) [P1, P2, P4, P5, P9].
2. Transport check: `diff -ru crates/airsdk-claude/src/transport
   /Users/hiraq/Projects/airsstack/openrouter-rs/crates/openrouter-rs/src/transport`
   shows only the two name spellings (§4 item 3); the UA probe expectation
   `airsdk-claude-transport/0.1.0` holds [P7, P15].
3. `cargo make dod-crate airsdk-claude` exits 0 (fmt-check, clippy
   `--all-targets --all-features -D warnings`, rustdoc with
   `RUSTDOCFLAGS="-D warnings"`, tests, doctests) [Makefile.toml].
   Full `cargo make dod` before execute.
4. `cargo make deny` exits 0 (no duplicate versions from the ported table,
   no wildcards, licenses within the allow list) [deny.toml].
5. `cargo tree -d` reports no unexpected duplicates; `cargo metadata
   --format-version 1` succeeds (workspace-DoD additions) [R4].

## 8. Edge cases

- **Empty inputs:** the enumerated file set (§2) is exact — an empty
  `src/<dir>/` or missing fixture after copy fails verification step 1,
  never silently passes. `tests/snapshots/` must hold exactly the 2 snaps
  named in §2 [P4].
- **Duplicate registration:** `members = ["crates/*"]` auto-joins the
  crate; no second registration point exists. A duplicate dep version
  introduced by the port fails `deny` (`multiple-versions deny`), which is
  the intended tripwire [P14, deny.toml].
- **Rename collisions:** no `airsdk_claude` / `airsdk-claude` string exists
  anywhere in the target tree today (stub has no items), so the rename
  cannot collide with existing text — verified by grep before editing
  (empty result is the precondition) [P14]. Case-insensitive stragglers
  (`AirsClaude`, `AIRSCLAUDE`) are covered by a case-insensitive grep pass.
- **Env-var / config surface:** provider env names (`ANTHROPIC_API_KEY`
  family) and `config.rs` defaults are provider surface and stay byte-identical;
  only crate-identity strings move (§3). The `Config`/`Builder` type-state
  API is unchanged, so the trybuild fixtures pin the same contracts under the
  new path (§6).
- **Unix-only code:** `nix 0.29.0` (`signal`, `process`) and the agent's
  process/session spawning stay `cfg(unix)`-gated as in the source; CI runs
  on `ubuntu-latest` as today (.github/workflows/ci.yml:28,64) [P14].
- **Book links inside moved files:** rustdoc and markdown links pointing at
  `claudestacks` URLs are rewritten per §3; the 24 move-candidate book files
  themselves (`ch01`–`ch04`, appendices 02–04) are NOT touched by this chain
  [P8, assumption A4].
- **Packaging:** `exclude` keeps `CLAUDE.md`, `.claude/`, `docs/`, and the
  renamed testchild path; `[package.metadata.dist] dist = false` carries
  over unchanged (§5); `publish = false` stays until the publish chain.

## 9. Approaches

**Recommended: verbatim copy + mechanical rename + ADR-0001 transport swap
(§2–§6).** The source is already gate-green under an identical lint policy
(the two workspaces' `[lints]` tables match line for line) [P11] and an
identical toolchain pin [P10]; the only deltas are identity strings and the
recorded transport lines. Smallest diff, fully verifiable by §7 steps 1–2.

**Rejected: history-preserving move (`git mv` / subtree / filter-repo).**
Contradicts the intent's explicit "fresh copy with no git history". The
old history stays readable in the archived claudestacks repo.

**Rejected: re-scaffold module by module.** Same end state at higher risk:
hand-porting 132 files invites transcription drift that §7 step 1 could not
distinguish from rename noise, with no benefit since the module layout
already satisfies the guideline rules (§10).

## 10. Architecture (guideline rules applied)

Per `guideline-rust-guidelines` (SKILL.md gate + references). This move adds
no new design; the section records that the moved tree already conforms and
what the move must not regress:

- **mod-rs-export-only [R1]:** the source layout is one concept per file
  (`transport/` = 7 single-concept files: `mod, contract, body, collect,
  error, http_transport, reqwest_impl`) [P1]; the copy preserves file
  boundaries 1:1 — no merging, no `line_error`-style splits. `mod.rs` /
  `lib.rs` stay export-only tables of contents.
- **Modularity, one concept ⇄ one type [R2]:** the rename introduces no new
  types and no duplicate types; `Transport` remains the single canonical
  trait (ADR 0001 keeps per-crate copies deliberately, with the drift check
  deferred to `foundation/02`, so no shared abstraction is created here).
- **Static dispatch [R3]:** the `Transport` / `HttpTransport` generic-bound
  design and the `ReqwestTransport` concrete handle move unchanged; the move
  adds no `Box<dyn Trait>` and no new public `dyn` surface.
- **Workspace layout [R4]:** member inherits metadata/deps/lints from the
  root, directory equals crate name, profiles stay root-only, one committed
  `Cargo.lock`; verification adds the reference's `cargo metadata` /
  `cargo tree -d` checks (§7 step 5).
- **Unit-test mandate [R5]:** colocated `#[cfg(test)]` blocks move inside
  their files untouched (including the new `default_user_agent_names_this_crate`
  test from the canonical text); `tests/` integration files complement but
  do not replace them. Doctests are re-pathed (`airsdk_claude::`) and run
  under the `--doc` gate step.

## 11. Open assumptions (author to confirm; main thread owns)

- **A1.** Scope boundary: this chain moves code only; book files, publish,
  and deprecation stay in their chains (§1). Override: pull any of them in.
- **A2.** No API/behavior change of any kind, however small or "obvious".
- **A3.** Version restarts at exactly `0.1.0`; `publish = false` until the
  publish chain.
- **A4.** Link re-homing: `github.com/airsstack/claudestacks…` →
  `github.com/airsstack/airsdk…`; new book site URL comes from the book
  chain. Crate `docs/` moves with the crate despite the package `exclude`
  (excluded from the crate tarball, present in the repo).
- **A5.** CHANGELOG restarts with a 0.1.0 entry noting provenance
  (`airsclaude 0.2.0`); pre-0.1.0 history is not carried.

## N. Non-goals

- `airsdk-openrouter` and any openrouter-rs code or docs (milestone
  `foundation/02`).
- The book move (`book/src/claude/`, `book-doctests`, pages workflow,
  site URL, SUMMARY) — the book chain's.
- Publishing `airsdk-claude`, deprecating/deleting `airsclaude`, README
  pointers — the publish-and-retire chain's.
- Archiving claudestacks.
- Any Messages API / Agent SDK feature airsclaude 0.2.0 lacks.
- Any new shared crate (e.g. `airsdk-transport`) — ADR 0001 forbids it
  pending a superseding ADR.
- The `CLAUDE.md` invariant rewording ("No *published* crate…") — owned by
  the skeleton chain's plan 03.

## Claim ledger

`P*` = throwaway probe run for this spec (outputs recorded here; probes
deleted). `R*` = guideline reference read in this task. File citations are
`path:line` opened or listed in this task.

| # | Claim | Proof |
|---|---|---|
| P1 | `src/` layout, 132 `.rs`, 7 transport files | `ls src/` + `find src -name '*.rs' \| wc -l` → `132`; `ls src/transport/` → `body collect contract error http_transport mod reqwest_impl` |
| P2 | Package 0.2.0, `exclude`, `[[bin]]`, 25 examples | `Cargo.toml [package]`: `name airsclaude / version 0.2.0 / exclude = [CLAUDE.md .claude/ docs/ src/bin/…]`; `[[bin]] airsclaude-agent-testchild → src/bin/…`; `grep -c '\[\[example\]\]'` → `25` |
| P2b | `metadata.dist` present; snap `source:` lines only ID text | Source `Cargo.toml:25-26`: `[package.metadata.dist] / dist = false` + "test helper" rationale comment; `grep airsclaude tests/snapshots/*.snap` → only `:2 source: crates/airsclaude/tests/messages_snapshot.rs` in each file (count 1 per file) |
| P3 | Dep sets + exact versions; sibling-only deps excluded | `[dependencies]`/`[dev-dependencies]` blocks as listed; source `[workspace.dependencies]`: `tokio 1.52.3 / tokio-util 0.7.19 / http 1.4.1 / bytes 1.11.1 / futures-core 0.3.32 / futures-util 0.3.32 / pin-project-lite 0.2.17 / reqwest 0.13.4 (rustls,stream,http2) / eventsource-stream 0.2.3 / serde 1.0.228 / serde_json 1.0.150 / thiserror 2.0.18 / tracing 0.1.44 / async-trait 0.1.89 / url 2.5.8 / secrecy 0.10.3 / tempfile 3.23.0 / mockall 0.14.0 / wiremock 0.6.5 / insta 1.47.2 / trybuild 1 / base64 0.22.1 / ratatui 0.29.0`; `nix 0.29.0 (signal, process)` member-level unix-only; `airsl/clap/regex/walkdir/serde-saphyr/toml/pulldown-cmark` sibling-only |
| P4 | Tests: 17 `.rs` incl. driver + fixtures + 2 named snaps | `ls tests/` → 20 entries, 17 `.rs` (16 test files + `builder_compile.rs`); `compile_fail/` 3×`.rs`/`.stderr`; `compile_pass/full_builder.rs`; `snapshots/` the 2 named `.snap` files; driver pins the 4 cases |
| P5 | Examples 11 + 14 programs | `ls examples/messages/` → 11 dirs + README; `ls examples/agent/` → 14 dirs + README |
| P6 | Docs set + crate README/CHANGELOG | `ls docs/` → `architecture.md divergences.md README.md agent-sdk/ messages-sdk/` (4 files each); `README.md` + `CHANGELOG.md` present at crate root |
| P7 | ADR-0001 transport deltas; UA `airsdk-claude-transport/0.1.0` | `transport.diff` head (mod.rs sentence, UA prose, `CARGO_PKG_NAME`); airsclaude `reqwest_impl.rs:55` literal vs openrouter `:56` + `:240` test; `evidence/0001/probe-ua/out.txt`: `cargo 1.94.1 … airsdk-claude-transport/0.1.0 / exit=0` |
| P8 | Book boundary: 24 move-candidate files; link forms | `ls book/src` filtered → 1+9+7+4+3 = 24 files; `SUMMARY.md:7-26,64-68`; `ch01:36 airsclaude = "0.2"`, `ch01:64 github.com/airsstack/claudestacks/…` |
| P9 | Rename surface: 131 files, full scope | `grep -rln 'airsclaude'` over `src tests examples docs README.md CHANGELOG.md Cargo.toml` (no `--include`) → `131`: `src/` 50, `tests/` 25, `examples/` 52, `docs/` 1, root files 1 each (reproduced 95 for the old `*.rs`-only scope) |
| P10 | Toolchain 1.94.1 everywhere; TRYBUILD note | Both source `rust-toolchain.toml` `channel = "1.94.1"` + trybuild-verbatim comments; target root identical; `TRYBUILD=overwrite cargo test -p <crate> --test builder_compile` re-bless procedure quoted |
| P11 | Lint tables identical | Source vs target `[lints.rust/clippy]` blocks match line for line (`unsafe forbid, unwrap_used deny, panic deny, dbg_macro deny, …`) |
| P12 | `#![forbid(unsafe_code)]` | Source `src/lib.rs:41` |
| P13 | Intent approved; sibling chains parked | `intent.md:1-6` (`status: approved`); `status.sh` row: `2026-11-26-move-airsdk-claude / intent approved / design`; sibling rows `intent draft / approve or drop` |
| P14 | Target stub shape; empty rename surface; no workspace deps | `crates/airsdk-claude/Cargo.toml`: `0.0.0 / publish = false / [lints] workspace = true`; `src/lib.rs` doc-only; root `Cargo.toml`: `resolver 3, members crates/*`, no `[workspace.dependencies]`; `Cargo.lock` single entry; `.github/workflows/ci.yml` dod+deny jobs |
| P15 | openrouter-rs root + transport shape + UA comment | Root `/Users/hiraq/Projects/airsstack/openrouter-rs/crates/openrouter-rs/` (`Cargo.toml` present); `ls src/transport/` → same 7 filenames; `reqwest_impl.rs:235-238` comment cites `docs/reference/client-and-config.md` (the clause §4 replaces); `:56-60` `CARGO_PKG_NAME` UA block; `:240-250` test body |
| R1 | mod-rs-export-only rule | `.agents/skills/guideline-rust-guidelines/references/mod-rs-export-only.md` (export-only `mod.rs`, one concept per sibling, four-question `//!` block) |
| R2 | Modularity rule | `references/modularity.md` (no God object, no duplicate types, canonical-type test) |
| R3 | Static-dispatch rule | `references/static-dispatch.md` (generics default; `Box<dyn>` needs `// dyn:` justification) |
| R4 | Workspace rule | `references/workspace.md` (inheritance, dir=name, `cargo metadata` + `cargo tree -d` DoD additions) |
| R5 | Unit-test mandate | `references/unit-test-mandate.md` (colocated `#[cfg(test)]`, 5 exemptions, integration tests complement) |
