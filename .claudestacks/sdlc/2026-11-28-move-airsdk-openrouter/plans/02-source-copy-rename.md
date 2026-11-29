---
status: done
created: 2026-11-28
depends-on: [01]
built-on: b5163abc185d
---

# Source Copy and Rename Implementation Plan
**Goal:** The openrouter-rs sources live in the new crate fully renamed with no old-name stragglers.
**Architecture:** Verbatim copy then mechanical spelling pass per the §3 map; provider surface stays byte-identical.
**Tech Stack:** Rust 1.94.1, `grep` parity checks, `cargo test --no-run` for compile proof.

---

## Files that change

```
crates/airsdk-openrouter/src/      — create: 49 .rs files, renamed (§§2–3)
crates/airsdk-openrouter/tests/    — create: driver + compile_fail (3×2) + compile_pass (§2)
crates/airsdk-openrouter/examples/ — create: 4 flat example targets (§2)
```

## Order of work

### Task 1 — Copy the source tree verbatim

**Files:** Create `crates/airsdk-openrouter/src/`, `tests/`, `examples/` — byte-exact copy of the 49 + 8 + 4 source files.

**Change:** Lays the exact §2 file set; adds no rename yet so the copy is diffable against the source.

**Proof:** written first, seen failing, then passing — `file_set_parity` — `find src -name '*.rs' | wc -l` returns `49`, `ls tests/` shows the §2 set, 4 `[[example]]` targets resolve.

**Done when:** `diff -rq` against the source dirs shows no differences and the Definition of Done is green. Commit `feat(airsdk-openrouter): copy openrouter-rs sources verbatim`.

### Task 2 — Apply the rename map

**Files:** Modify every copied file per the §3 spellings — `openrouter-rs` → `airsdk-openrouter`, `openrouter_rs::` → `airsdk_openrouter::`, openrouter-rs URLs → airsdk URLs — except `src/transport/`, whose identity lines plan 03 Task 1 owns finally. Untouched: `OPENROUTER_API_KEY`, `x-openrouter-*` headers, `config.rs` defaults.

**Change:** New crate identity throughout; type-state API and behavior unchanged.

**Proof:** written first, seen failing, then passing — `no_old_name_remains` — `grep -rni 'openrouter.rs\|openrouter_rs'` over the crate returns only the CHANGELOG provenance line and provider surface; `cargo test -p airsdk-openrouter --no-run` compiles all targets including trybuild driver.

**Done when:** The grep passes with the enumerated exceptions and the Definition of Done is green. Commit `feat(airsdk-openrouter): rename crate identity throughout`.

---

## Risks

- Over-renaming provider surface (`OPENROUTER_API_KEY`, `x-openrouter-*`) would change wire behavior; the grep exception list in the proof is the tripwire, and any hit outside it fails the task.
- The UA doc line and test message are covered again by plan 03's transport check; drift between the two plans shows in the placeholder diff.

## Proof

- File-set parity (§2 counts) plus the §8 step-1 grep with exactly the enumerated exceptions.
- `cargo test -p airsdk-openrouter --no-run` compiles `--all-targets` with zero warnings.

## Review findings

- pass, no blocking findings (review `14-core-reviewer-plan02.md`, diff `7f60771` + `08204f8`).
- copy byte-exact: `diff -rq` clean for src/tests/examples vs upstream; 58 `.rs` files match the 49+8+4 set.
- rename balanced (+139/-139), provider surface byte-identical, transport identity lines `:49,247,248` preserved.
- open: none for this plan. Two known failures deferred to plan 03 (default-UA unit test asserting the old UA prefix; one trybuild `.stderr` column shift from the longer crate name, needs `TRYBUILD=overwrite`).

## Deviations

- 2026-11-28: incidental doc-only fix inside rename commit — backticked bare `OpenRouter` prose in `src/` doc lines (29 `doc_markdown` hits pre-existing in the copied tree) so clippy `-D warnings` stays green; follows the `f6febe9` lib.rs precedent, no behavior change.
