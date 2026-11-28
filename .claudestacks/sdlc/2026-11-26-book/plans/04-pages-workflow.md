---
status: done
created: 2026-11-28
depends-on: [01]
built-on: 4cb88dc160e4
---

# Pages Workflow Implementation Plan

**Goal:** Publish the book on Pages events through a pinned mdBook toolchain.

**Architecture:** A second workflow beside `ci.yml` [P8]; build and deploy stay in one file so the mermaid toolchain absence fails the same job that would otherwise ship diagram-less pages.

**Tech Stack:** GitHub Actions, mdbook 0.4.52, mdbook-mermaid 0.16.2, Pages deploy.

**Content authority:** spec §6 (pages workflow) [P4][P5][P8][P10].

---

## Files that change

```
.github/workflows/pages.yml   — create build-and-deploy workflow for the book
```

## Order of work

### Task 1 — Add the pages workflow with pinned tools

**Files:**
- Create `.github/workflows/pages.yml` — workflow building `book/` and deploying to Pages.

**Change:** New workflow installs pinned `mdbook@0.4.52` and `mdbook-mermaid@0.16.2` [P10] matching the kept preprocessor [P4][P5], runs `mdbook build book/` against the retitled `book.toml` (`site-url "/airsdk/"`, kept `additional-js`) [P5] with the build directory at `book/`, and deploys the built `book/book/` output to Pages so the site serves under `/airsdk/`; in-book edit URLs, if kept, point at the airsdk repo rather than claudestacks (edge E6). A missing `mdbook-mermaid` fails the build loudly instead of shipping pages with the 10 diagrams silently unrendered (edge E4). `ci.yml` is not modified (existing single-workflow state [P8] is extended, not restructured).

**Proof:** written first, seen failing, then passing —
- `pins_match_p10` — asserts the workflow installs exactly `mdbook@0.4.52` and `mdbook-mermaid@0.16.2`.
- `build_step_uses_book_dir` — asserts the build runs `mdbook build book/` and deploys the `book/book/` output.
- `mermaid_missing_fails` — asserts the kept `[preprocessor.mermaid]` wiring is present so an absent preprocessor errors the build rather than dropping diagrams (edge E4).
- `no_claudestacks_urls` — asserts no `/claudestacks/` site-url or claudestacks edit link survives (edge E6).

**Done when:** all four checks pass and the stack's Definition of Done is green. Commit `ci(book): deploy mdBook to Pages with pinned toolchain`.

---

## Risks

- The workflow cannot be end-to-end proven from a branch push alone; the plan proves pins, paths, and fail-loud wiring statically, and plan 05 runs the same `mdbook build book/` locally as gate 4.
- Pin drift (a newer mdbook changing mermaid behaviour) is out of scope: [P10] pins are the contract, andDependabot-style bumps belong to a later chain.
- Not done here: book content (plans 01–02), doctest wiring (plan 03), appendix refresh and the full gate run (plan 05).

## Proof

- `.github/workflows/` holds exactly `ci.yml` plus `pages.yml`; `ci.yml` is byte-identical to before.
- Tool pins read `mdbook@0.4.52,mdbook-mermaid@0.16.2` matching [P10].
- `cargo make dod` and `cargo make deny` pass on toolchain 1.94.1 with workspace lints (`unsafe_code = "forbid"`, `unwrap_used` denied, pedantic + nursery clippy).

## Review findings

Reviewer verdict: COMPLIANT, no blocking findings. Reviewer handoff: `.airsstack/handoff/20261128-170514-9403/17-reviewer-04.md`.
