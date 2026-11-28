---
status: approved
created: 2026-11-28
depends-on: [02]
built-on: b5163abc185d
---

# Fixtures and Book Implementation Plan
**Goal:** Fixtures, guides, and doctests attest the renamed crate end to end.
**Architecture:** Re-bless diagnostics under the pinned toolchain; port guides 1:1 and transcribe their Rust blocks as keyless doctests.
**Tech Stack:** trybuild with `TRYBUILD=overwrite`, mdBook, `book-doctests` harness, Rust 1.94.1.

---

## Files that change

```
crates/airsdk-openrouter/tests/compile_fail/*.stderr — modify: re-blessed under new paths (§6)
book/src/openrouter/                                 — create: 26 files ported 1:1 (§7)
book/src/SUMMARY.md                                  — modify: OpenRouter part (§7)
crates/book-doctests/src/lib.rs                      — modify: transcribe ported Rust blocks (§7)
```

## Order of work

### Task 1 — Re-bless the trybuild fixtures

**Files:** Modify the 3 `tests/compile_fail/*.stderr` files — regenerate with `TRYBUILD=overwrite cargo test -p airsdk-openrouter --test builder_compile`, then read each resulting diff line by line.

**Change:** Diagnostics pin the type-state contracts under the `airsdk_openrouter::` paths; any message change beyond the rename is a user-visible change and stops the task.

**Proof:** written first, seen failing, then passing — `builder_compile` — the trybuild driver passes with the re-blessed fixtures; `full_chat_request` compile-pass case still passes.

**Done when:** `cargo test -p airsdk-openrouter --test builder_compile` exits 0 and the Definition of Done is green. Commit `feat(airsdk-openrouter): re-bless trybuild fixtures`.

### Task 2 — Port the guides into the book

**Files:** Create `book/src/openrouter/` — the 26 `docs/` files at identical relative paths with only §3 identity renames. Modify `book/src/SUMMARY.md` — OpenRouter part added beside the claude part; nothing under `book/src/claude/` is touched.

**Change:** Guides live at their milestone address with no prose rewrite (author chose 1:1).

**Proof:** written first, seen failing, then passing — `book_builds` — `mdbook build book/` succeeds with the new part and no broken links; `ported_file_count` — the new tree holds the 26 files.

**Done when:** `mdbook build book/` exits 0 and the Definition of Done is green. Commit `feat(airsdk-openrouter): port guides into book`.

### Task 3 — Transcribe the ported blocks into the harness

**Files:** Modify `crates/book-doctests/src/lib.rs` — append transcriptions of the ported chapters' Rust blocks under the `lib.rs:1-17` contract (`no_run` compiles-only, plain runs keyless with no network, failures fixed in chapter or SDK).

**Change:** Every ported Rust block compiles against `airsdk-openrouter` on a keyless machine. Every block that touches the API is transcribed `no_run`; only offline snippets run plain — no key exists.

**Proof:** written first, seen failing, then passing — `book_doctests_openrouter` — `cargo test -p book-doctests` passes including the new transcriptions.

**Done when:** `cargo test -p book-doctests` exits 0 and the Definition of Done is green. Commit `feat(airsdk-openrouter): transcribe guides into book-doctests`.

---

## Risks

- A `.stderr` diff beyond the rename hides a real diagnostic change; the line-by-line read in Task 1 is mandatory, never `--accept` blind.
- Transcription drift (edited code or fence marks) would weaken the harness; the contract forbids editing transcriptions, and review checks it.

## Proof

- `cargo test -p airsdk-openrouter --test builder_compile` green; `mdbook build book/` green; `cargo test -p book-doctests` green.
