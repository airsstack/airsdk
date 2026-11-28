---
status: done
created: 2026-11-28
depends-on: [02]
built-on: 076f129e8f20
---

# Examples and Docs Implementation Plan

**Goal:** Move the 25 example programs with their prose renamed throughout.

**Architecture:** Examples build under the gate's `--all-targets` (they are compile-checked, never `#[cfg(test)]` substitutes — R5); docs move with the crate while staying excluded from the published tarball per the carried `exclude` (A4).

**Tech Stack:** Rust 1.94.1, `cargo make dod-crate airsdk-claude` (`--all-targets` covers the 25 examples), markdown link checks by grep.

**Content authority:** spec §2 (examples, docs), §3 (rename map, link re-homing), §8 (book links, packaging); P5, P6, P8; A4, A5.

---

## Files that change

```
crates/airsdk-claude/examples/   — create: 25 [[example]] programs (examples/messages/ 11 programs 01_hello .. 11_coding_agent plus main.rs + README.md per dir; examples/agent/ 14 programs 01_query .. 14_agent_console plus main.rs + README.md per dir), renamed throughout [P5]
crates/airsdk-claude/docs/   — create: architecture.md, divergences.md, README.md, agent-sdk/ + messages-sdk/ (explanation.md, feature-parity.md, how-to.md, tutorial.md each) [P6]
crates/airsdk-claude/README.md   — create: crate readme carried over with airsclaude -> airsdk-claude prose, github.com/airsstack/claudestacks... links -> github.com/airsstack/airsdk... (A4), claudestacks book-site links -> new book URL owned by the book chain (A4) [P6]
crates/airsdk-claude/CHANGELOG.md   — create: restarts with a 0.1.0 entry noting provenance (airsclaude 0.2.0); pre-0.1.0 history not carried (A5) [P6]
```

## Order of work

### Task 1 — Copy and rename the examples

**Files:**
- Create `crates/airsdk-claude/examples/` — all 25 `[[example]]` targets with renamed paths (member manifest already lists them from plan 01); per-dir `main.rs` + `README.md` prose renamed; rustdoc link targets re-homed per §3 [P5].

**Change:** Example code identity strings only; each program's behaviour is unchanged (§1, A2).

**Proof:**
- `all_examples_build` — `cargo build -p airsdk-claude --examples` exits 0; `find crates/airsdk-claude/examples -name main.rs | wc -l` prints `25` (11 under `examples/messages/`, 14 under `examples/agent/`); zero warnings enforced by the gate's `-D warnings` flags.

**Done when:** `cargo make dod-crate airsdk-claude` passes and the stack's Definition of Done is green (plus `cargo make deny`, `cargo tree -d`). Commit `feat(airsdk-claude): move examples under the new crate name`.

### Task 2 — Move docs, README, and restart the CHANGELOG

**Files:**
- Create `crates/airsdk-claude/docs/` — the §2 set byte-identical except §3 link re-homing; the 24 move-candidate book files (`ch01`-`ch04`, appendices 02-04) are NOT touched here (book chain owns them) [P8].
- Create `crates/airsdk-claude/README.md`, `CHANGELOG.md` — README renamed + links re-homed; CHANGELOG restarts at `0.1.0` with the provenance note, no older entries (A5) [P6].

**Change:** Prose and links only; `docs/` stays in the repo while remaining excluded from the crate tarball alongside `CLAUDE.md`, `.claude/`, and the renamed testchild path (A4, §8).

**Proof:**
- `readme_changelog_shape` — `CHANGELOG.md` opens with the `0.1.0` provenance entry and holds no pre-`0.1.0` history; `grep -rni 'airsclaude'` over `docs/`, `README.md`, `CHANGELOG.md` returns empty [P9].

**Done when:** the grep checks pass and the stack's Definition of Done is green (`cargo make dod-crate airsdk-claude`, `cargo make deny`, `cargo tree -d`, `cargo metadata --format-version 1`). Commit `feat(airsdk-claude): move docs and restart changelog at 0.1.0`.

---

## Risks

- Riskiest step is link re-homing: the new book site URL comes from the book chain (A4), so any book-site link whose target URL is not yet known is left in its §3-rule form and flagged in `## Deviations` by `execute`, never guessed.
- `ANTHROPIC_API_KEY`-family names and `config.rs` defaults are provider surface and stay byte-identical; only crate-identity strings move (§3).

## Proof

- All 25 `[[example]]` targets resolve and compile under `--all-targets`; `docs/` holds the §2 set; book files untouched; tarball `exclude` still covers `docs/` and the renamed testchild path.

## Review findings

- core-reviewer over the 04+05 diff: PASS, `blocking:` empty — no fix round (same review as plan 04).
- 25 examples (11 messages + 14 agent) with 25 `[[example]]` targets and per-dir READMEs, all renamed; `cargo build -p airsdk-claude --examples` exit 0.
- `docs/` holds exactly the planned set; `README.md` prose/links re-homed to `github.com/airsstack/airsdk`; `CHANGELOG.md` opens with the `0.1.0` provenance entry and no older history; `grep -rni airsclaude` over docs/README/CHANGELOG empty; `ANTHROPIC_API_KEY` provider surface intact.

## Deviations

- 2026-11-28: board row at start read `plan 05 approved` (clean); carried on per the execute rule. No commits created: the `feat(airsdk-claude): ...` commits named in Tasks 1–2 were skipped per the run instruction (do not commit/push); changes stay uncommitted in the working tree.
- 2026-11-28: book-site links keep the old host with slugs renamed (new book URL not yet known from the book chain); left in §3-rule form per the plan's Risks, never guessed — the book chain owns the re-homing.
