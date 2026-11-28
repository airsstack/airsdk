#!/bin/sh
# Fail the build when the two transport copies drift apart.
#
# `crates/airsdk-claude/src/transport/` is the reference copy and
# `crates/airsdk-openrouter/src/transport/` is the moved copy (ADR 0001 term 2:
# one transport copy per crate, kept in lockstep). Each pair of same-named files
# is diffed after replacing exactly the two crate-name spellings with one
# placeholder — the path form (`airsdk_claude` / `airsdk_openrouter` in doctest
# `use` lines) and the package form (`airsdk-claude` / `airsdk-openrouter` in
# the `try_new` doc and the UA assertion) — so only that rename is tolerated.
# No broader masking (no version numbers, no whitespace folding, no ignored
# lines): anything else that differs is drift and fails this check.
set -eu

# Paths resolve from the workspace root regardless of where the caller stands,
# so `cargo make transport-drift` and CI run the same comparison.
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
CLAUDE_DIR="$ROOT/crates/airsdk-claude/src/transport"
OPENROUTER_DIR="$ROOT/crates/airsdk-openrouter/src/transport"

failures=0

# A file present in only one copy is drift too, including unexpected new files.
for side in "$CLAUDE_DIR" "$OPENROUTER_DIR"; do
    for file in "$side"/*.rs; do
        name="$(basename "$file")"
        if [ "$side" = "$CLAUDE_DIR" ]; then
            other="$OPENROUTER_DIR/$name"
        else
            other="$CLAUDE_DIR/$name"
        fi
        if [ ! -f "$other" ]; then
            echo "drift: $name exists in only one transport copy" >&2
            failures=$((failures + 1))
        fi
    done
done

for file in "$CLAUDE_DIR"/*.rs; do
    name="$(basename "$file")"
    other="$OPENROUTER_DIR/$name"
    [ -f "$other" ] || continue
    # Same two sed expressions on both sides: each spelling maps to one shared
    # placeholder, so the rename cancels out and only real differences remain.
    left="$(mktemp)"
    right="$(mktemp)"
    sed -e 's/airsdk_claude/AIRSDK_CRATE/g; s/airsdk-claude/AIRSDK-CRATE/g' "$file" > "$left"
    sed -e 's/airsdk_openrouter/AIRSDK_CRATE/g; s/airsdk-openrouter/AIRSDK-CRATE/g' "$other" > "$right"
    if ! diff -u "$left" "$right" > /dev/null; then
        echo "drift: transport/$name differs beyond the crate-name rename" >&2
        diff -u "$left" "$right" >&2 || true
        failures=$((failures + 1))
    fi
    rm -f "$left" "$right"
done

if [ "$failures" -ne 0 ]; then
    echo "transport drift check failed: $failures file(s) differ" >&2
    exit 1
fi
echo "transport copies are in sync"
