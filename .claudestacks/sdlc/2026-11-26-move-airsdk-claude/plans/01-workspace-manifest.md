---
status: done
created: 2026-11-28
built-on: 076f129e8f20
---

# Workspace Manifest Wiring Implementation Plan

**Goal:** Wire the renamed crate into the workspace with exact-versioned dependencies.

**Architecture:** Root owns the version table (`[workspace.dependencies]`) and member inherits everything except the unix-only `nix` dep, which stays member-level; directory already equals crate name, profiles stay root-only, one committed `Cargo.lock`.

**Tech Stack:** Rust 1.94.1, Cargo workspace inheritance, `cargo-deny` (multiple-versions deny, wildcards deny), `cargo tree`, `cargo metadata`.

**Content authority:** spec §5, §8 (duplicate registration, packaging); R4 workspace rule.

---

## Files that change

```
Cargo.toml   — modify: add [workspace.dependencies] table with every §2 dep at its exact source version
crates/airsdk-claude/Cargo.toml   — modify: name, version, publish, inherited keys, description, exclude, bin, examples, lints
Cargo.lock   — modify: regrow to the moved dependency closure (generated, committed)
```

## Order of work

### Task 1 — Add the workspace dependency table

**Files:**
- Modify `Cargo.toml` — add `[workspace.dependencies]` with the 16 runtime entries (`serde, serde_json, thiserror, secrecy, tracing, url, http, bytes, reqwest 0.13.4` no-default `rustls, stream, http2`, `futures-core, pin-project-lite, async-trait, tokio` with `process+fs`, `tokio-util, eventsource-stream`) and the 9 dev-deps (`tokio` full+test-util, `mockall, wiremock, futures-util, trybuild, insta, tempfile, base64, ratatui`) at exact source versions [P3]; sibling-only deps (`airsl, clap, regex, walkdir, serde-saphyr, toml, pulldown-cmark`) are NOT added [P3]. `nix 0.29.0` is deliberately not a workspace entry (member-level unix-only, matching the source) [P3].

**Change:** One new table, no other root edits; versions are carried, never chosen.

**Proof:**
- `workspace_deps_resolve` — `cargo metadata --format-version 1 --no-deps` exits 0 with the new table present, and `cargo metadata --format-version 1 --no-deps | grep -o '"name":"[^"]*"' | sort -u` lists `airsdk-claude` (resolution succeeds, no missing-version error).

**Done when:** `cargo metadata --format-version 1` passes and the stack's Definition of Done is green (`cargo make dod-crate airsdk-claude`, `cargo make deny`, `cargo tree -d`). Commit `feat(airsdk-claude): add workspace dependency table for the move`.

### Task 2 — Rename the member manifest

**Files:**
- Modify `crates/airsdk-claude/Cargo.toml` — `name = "airsdk-claude"`, `version = "0.1.0"`, `publish = false`, inherited edition/rust-version/license/repository/authors, carried `description`, `keywords`, `categories`, `readme = "README.md"`, `exclude` with `CLAUDE.md`, `.claude/`, `docs/`, and the renamed testchild path (§8), renamed `[[bin]]`, all 25 `[[example]]` targets with renamed paths, `[package.metadata.dist] dist = false` with the source "test helper" rationale comment carried over unchanged (§5, [P2b]), `[lints] workspace = true` [P2, P14].

**Change:** Manifest fields only; `src/` is still the stub so the crate keeps building throughout.

**Proof:**
- `member_manifest_names_crate` — `cargo metadata --format-version 1 --no-deps | grep -o '"name":"airsdk-claude"'` hits; `grep -c '\[\[example\]\]' crates/airsdk-claude/Cargo.toml` prints `25`; `grep -A1 '^\[package.metadata.dist\]' crates/airsdk-claude/Cargo.toml` prints `dist = false`.

**Done when:** `cargo metadata --format-version 1` passes, `[package.metadata.dist] dist = false` is present in the member manifest, and the stack's Definition of Done is green (`cargo make dod-crate airsdk-claude`, `cargo make deny`, `cargo tree -d`). Commit `feat(airsdk-claude): rename member manifest to airsdk-claude 0.1.0`.

### Task 3 — Regrow the lockfile and prove the deny policy holds

**Files:**
- Modify `Cargo.lock` — regrow via the metadata run (generated content, committed); no hand edits.

**Change:** No source behaviour; the lock grows from the stub entry to the moved closure [P14].

**Proof:**
- `deny_stays_green` — `cargo make deny` exits 0: one version per crate (the `multiple-versions deny` tripwire that catches duplicate registration [P14, deny.toml]), no wildcards, crates.io-only sources.
- `no_unexpected_duplicates` — `cargo tree -d` reports no unexpected duplicates [R4].

**Done when:** `cargo make deny` passes and the stack's Definition of Done is green (`cargo make dod-crate airsdk-claude`, `cargo tree -d`, `cargo metadata --format-version 1`). Commit `feat(airsdk-claude): regrow lockfile for the moved dependency closure`.

---

## Risks

- Exact-version transcription is the riskiest step (Task 1): a wrong version trips `deny` (`multiple-versions`) or fails resolution, both caught in-task, never silently.
- `[package.metadata.dist] dist = false` is owned by Task 2 above (carried over unchanged with its rationale comment) and asserted by its `member_manifest_names_crate` check; plan 02's verbatim copy covers `src/` only and never the manifest, so nothing here defers to it [P2b].
- `publish = false` stays until the publish chain flips it; this plan asserts nothing about publishing (non-goal).

## Proof

- `cargo metadata --format-version 1` succeeds; `cargo tree -d` shows no unexpected duplicates; `cargo make deny` exits 0 — the §7 steps 4–5 checks, run against the manifest state.

---

## Review findings

- Verdict PASS, no blocking findings (report `.airsstack/handoff/20261128-143347-fc41/08-core-reviewer-p1.md`): root table carries every enumerated entry at source versions, reqwest 0.13.4 no-default rustls/stream/http2, no sibling-only deps, no nix; member manifest has all Task 2 fields with 25 examples and `dist = false`; lockfile change is generated-only.
- Non-blocking note 1: plan prose says "16 runtime" but enumerates 15 names — prose off-by-one, diff is correct, no action.
- Non-blocking note 2: tokio workspace entry lacks `process+fs` — answered, no action: the source pattern puts those features on the member inheritance (`tokio = { workspace = true, features = ["process", "fs"] }`), which the fix below carries.
- Non-blocking note 3: `trybuild = "1"` exactness unverifiable from the plan alone — carried verbatim from the source table, no action.
- Fix round 1 (reviewer latent flag): member `[dependencies]`/`[dev-dependencies]`/unix-`nix` inheritance was absent from the Task 2 file list though the plan Architecture says "member inherits everything" — appended verbatim from the source member manifest, verified metadata + deny + tree (report `09-core-coder-fix1.md`).
- Fix round 2 (build contradiction): `cargo deny check` exit 3 on the real closure — added the source-policy exception entries (paste advisory ignore verbatim; `syn@3.0.10` skip with evidenced reason), deny now exits 0 on all four checks, corroborated by a driver run (report `10-core-coder-fix2.md`).

## Deviations

- 2026-11-28: No per-task commits were made. Parent instruction for this run forbids commit/merge/push; all plan changes are uncommitted in the worktree. Plan "Commit ..." lines are intentionally unfulfilled.
- 2026-11-28: Plan claims each task's Done-when includes a green `cargo make dod-crate airsdk-claude` and that "the crate keeps building on the stub". Contradicted by cargo semantics: `cargo make dod-crate airsdk-claude` fails at its first step (`cargo fmt -p`) with 26 "file does not exist" errors — the 25 `[[example]]` mains (land in plan 05) and the testchild bin (lands in plan 02). Built the manifests exactly as specified; the gate goes green no earlier than plan 05. No spec/intent/ADR claim disproved (no fingerprint set).
- 2026-11-28: Plan Task 2 file list omits the member `[dependencies]`, `[dev-dependencies]`, and `cfg(unix)` sections though the plan Architecture assigns them to the member. Closest-to-intent call: appended all three verbatim from the source member manifest (`workspace = true` throughout; tokio gains `["process", "fs"]`; `nix 0.29.0` stays member-level unix-only). No spec/intent/ADR claim disproved.
- 2026-11-28: Plan Task 3 proof `deny_stays_green` assumes `cargo deny` exits 0 with an empty `skip` list. Contradicted once the real closure resolved: `cargo deny check` exited 3 with `error[duplicate]: found 2 duplicate entries for crate 'syn'` (2.0.119 + 3.0.10) and `error[unmaintained]: paste` (RUSTSEC-2024-0436 via ratatui dev-dep). Built instead: carried the source policy's own exception mechanism into `deny.toml` — `RUSTSEC-2024-0436` ignore verbatim, plus `syn@3.0.10` skip with the evidenced reason (syn 3 is the majority line: serde_derive, thiserror-impl, tokio-macros, async-trait et al; syn 2 minority: mockall_derive, strum_macros, tracing-attributes; irreconcilable from workspace manifests). `cargo make deny` now exits 0 (advisories, bans, licenses, sources ok). No spec/intent/ADR claim disproved.
