---
status: done
created: 2026-11-28
built-on: b5163abc185d
---

# Crate Scaffold Implementation Plan
**Goal:** The `airsdk-openrouter` member crate exists with its manifest and workspace wiring in place.
**Architecture:** Scaffold-first: directory plus member manifest plus harness dep, so later copy tasks land on resolved workspace wiring.
**Tech Stack:** Cargo workspace (`crates/*` glob), `[lints] workspace = true`, `cargo metadata` / `cargo tree`.

---

## Files that change

```
crates/airsdk-openrouter/Cargo.toml   — create: member manifest per spec §5
crates/airsdk-openrouter/README.md    — create: ported crate README (identity renamed per §3)
crates/airsdk-openrouter/CHANGELOG.md — create: new 0.1.0 file with provenance line (§3/A5)
crates/book-doctests/Cargo.toml       — modify: add airsdk-openrouter path+version dev-dep (§7)
Cargo.lock                            — modify: regenerated, holds the member entry (§5)
```

## Order of work

### Task 1 — Create the member manifest and crate roots

**Files:** Create `crates/airsdk-openrouter/Cargo.toml` — `name = "airsdk-openrouter"`, `version = "0.1.0"`, `publish = false`, inherited edition/rust-version/license/repository/authors, carried `description`/`keywords`/`categories`/`readme`, 4 `[[example]]` targets, `[lints] workspace = true`, all deps `{ workspace = true }` with member-level `tokio` full+test-util dev features. Create `README.md` (renamed) and `CHANGELOG.md` (new 0.1.0 + provenance line). Regenerate `Cargo.lock` via the metadata run.

**Change:** Establishes the crate identity; introduces no sources yet, so the package builds empty.

**Proof:** written first, seen failing, then passing — `pre_edit_clean` — `grep -r airsdk_openrouter` over the target tree returns empty before anything is created; `manifest_names_new_crate` — `cargo metadata` resolves `airsdk-openrouter 0.1.0` with no warnings.

**Done when:** `cargo metadata --format-version 1 > /dev/null` passes and the Definition of Done is green. Commit `feat(airsdk-openrouter): scaffold member crate and manifest wiring`.

### Task 2 — Wire the doctest harness dependency

**Files:** Modify `crates/book-doctests/Cargo.toml` — add `airsdk-openrouter = { version = "0.1.0", path = "../airsdk-openrouter" }` beside the existing `airsdk-claude` entry.

**Change:** Lets the unpublished harness depend on the new SDK, within the narrowed invariant (no *published* cross-crate deps).

**Proof:** written first, seen failing, then passing — `harness_resolves_new_member` — `cargo tree -p book-doctests` lists `airsdk-openrouter`, and `cargo tree -d` reports no unexpected duplicates.

**Done when:** `cargo tree -d` passes and the Definition of Done is green. Commit `feat(airsdk-openrouter): wire book-doctests dependency`.

---

## Risks

- Member manifest typos (wrong inherit key, missing example target) surface as `cargo metadata` failures in Task 1, before any sources land — cheapest place to catch them.
- `Cargo.lock` churn from the toolchain in use; keep the pin at 1.94.1 and review the lock diff.

## Proof

- `cargo metadata --format-version 1 > /dev/null` succeeds (validates the workspace graph).
- `cargo tree -d` reports no unexpected duplicates.
- `grep -rni 'airsdk_openrouter\|airsdk-openrouter'` over `crates/airsdk-openrouter/` returns only the new manifest/README/CHANGELOG lines.

## Review findings

- fixed: declared `[[example]]` targets had no `examples/*.rs` files, so every workspace build/check/test failed manifest parse (exit 101) — 4 stub examples added in `d289892`, verified with `cargo build -p airsdk-openrouter`, `cargo test -p airsdk-openrouter --no-run`, `cargo check --workspace` (all exit 0).
- fixed: `clippy::doc_markdown` on bare "OpenRouter" in `src/lib.rs:3` failed the clippy gate — backticked in `f6febe9`, `cargo clippy -p airsdk-openrouter --all-targets --all-features -- -D warnings` exits 0.
- open: none.

## Deviations

- 2026-11-28: Task 1 created a doc-only `src/lib.rs` placeholder not listed in the plan's file list; cargo requires a lib target for workspace membership. Benign, no items introduced; plan 02 overwrites it with ported sources.
- 2026-11-28: Plan proof gap — `cargo metadata` / `cargo tree -d` do not validate that declared `[[example]]` files exist, so they stayed green while all builds failed manifest parse. Suggest future scaffold plans add `cargo check -p <crate>` to Proof.
- 2026-11-28: Board row at run start was not clean-clean (`plan 01 approved... execute 01` = expected NEXT pointer); noted, ran anyway per execute rule.
