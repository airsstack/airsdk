-- The airsdk build: artifacts (`buildl build`) and the Definition-of-Done gate
-- (`buildl test`), side by side.
--
-- Artifacts: the book site as one archive, and each published crate as `cargo
-- package` lays it out. Gate: one target per step of Makefile.toml's `dod`,
-- plus the transport-drift check CI runs right after it.
--
-- The two test targets use the `rust` plugin, as buildl's own repo does. The
-- plugin only runs `cargo build` and `cargo test`, so the other checks (fmt,
-- clippy, doc) and the artifacts (book, packaged crates) are plain targets with
-- the exact Makefile argv. No `cargo buildl sync` section: the plugin calls are
-- workspace-wide, not per package, so there is nothing to keep in line.
-- Hand-written targets declare the precise file lists they read; the plugin
-- reads the whole tree minus `.buildlignore`.
local b = buildl
local rust = b.use("rust")

local cargo_env = { HOME = "unkeyed", PATH = "unkeyed" }
-- The workspace manifest references members via `crates/*`: cargo reads every
-- member manifest, so each one is an input. The sandbox holds only what is
-- declared; one missing manifest fails the action loudly.
local cargo_files = { "Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "rustfmt.toml" }
local member_manifests = b.sources("crates/*/Cargo.toml")
local crates_all = b.sources("crates/**/*")
local gate_inputs = { cargo_files, crates_all }
local fmt_inputs = { cargo_files, member_manifests, b.sources("crates/**/*.rs") }

-- ---------------------------------------------------------------------------
-- Artifacts: what `buildl build` produces.
-- ---------------------------------------------------------------------------

-- The book site packed into one archive: buildl outputs are files under out/,
-- so a whole site tree becomes a single tarball (as in agentstacks). `mdbook
-- build` errors without the mermaid preprocessor, so the sandbox needs it on
-- PATH beside mdbook itself.
b.target("book.tgz", {
  inputs = {
    "book/book.toml",
    "book/mermaid-init.js",
    "book/mermaid.min.js",
    b.sources("book/src/**/*"),
  },
  env = { PATH = "unkeyed" },
  run = { "sh", "-c", "mdbook build book && tar -czf $out -C book book" },
})

-- Each published crate as `cargo package` lays it out, one file per crate.
-- `--no-verify` skips the verification rebuild (the gate already compiles
-- everything); `book-doctests` has `publish = false`, so cargo would refuse to
-- package it and it has no target here. Inputs are the whole tree, not just
-- the packaged crate: `cargo package -p` still resolves the workspace, and a
-- member manifest with autodiscovered targets fails to parse when its src/
-- is absent from the sandbox.
b.target("airsdk-claude.crate", {
  inputs = gate_inputs,
  env = cargo_env,
  network = true,
  run = { "sh", "-c", "cargo package -p airsdk-claude --no-verify && cp target/package/airsdk-claude-*.crate $out" },
})

b.target("airsdk-openrouter.crate", {
  inputs = gate_inputs,
  env = cargo_env,
  network = true,
  run = { "sh", "-c", "cargo package -p airsdk-openrouter --no-verify && cp target/package/airsdk-openrouter-*.crate $out" },
})

-- ---------------------------------------------------------------------------
-- Gate: what `buildl test` runs.
-- ---------------------------------------------------------------------------

-- `cargo fmt --all -- --check`
b.test("fmt-check", {
  inputs = fmt_inputs,
  env = cargo_env,
  network = true,
  run = { "cargo", "fmt", "--all", "--", "--check" },
})

-- `cargo clippy --workspace --all-targets --all-features -- -D warnings`
b.test("clippy", {
  inputs = gate_inputs,
  env = cargo_env,
  network = true,
  run = { "cargo", "clippy", "--workspace", "--all-targets", "--all-features", "--", "-D", "warnings" },
})

-- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps`.
-- `env` only passes variables through, so the flag the Makefile sets goes via
-- `sh`: agentstacks passes RUSTDOCFLAGS through from CI env instead, but there
-- the Makefile never sets it, while here `[tasks.doc.env]` does.
b.test("doc", {
  inputs = gate_inputs,
  env = cargo_env,
  network = true,
  run = { "sh", "-c", "RUSTDOCFLAGS='-D warnings' exec cargo doc --workspace --all-features --no-deps" },
})

-- `cargo test --workspace --all-targets --all-features`
-- (plus the plugin's `--locked --profile dev --target-dir target`).
rust.test("test", {
  args = { "--workspace", "--all-targets", "--all-features" },
})

-- `cargo test --workspace --all-features --doc`
rust.test("test-doc", {
  args = { "--workspace", "--all-features", "--doc" },
})

-- Pure Lua under airsl: no cargo, no network, no subprocesses — file reads and
-- string comparison only, so the target declares no env at all. The sandbox lays
-- inputs out at their workspace paths with the workspace root as the working
-- directory, so the script's cwd-relative paths resolve the same locally and
-- sandboxed.
b.test("transport-drift", {
  inputs = {
    "scripts/check-transport-drift.lua",
    b.sources("crates/airsdk-claude/src/transport/*.rs"),
    b.sources("crates/airsdk-openrouter/src/transport/*.rs"),
  },
  run = { "airsl", "run", "--policy", "confined", "--allow-read", ".", "scripts/check-transport-drift.lua" },
})
