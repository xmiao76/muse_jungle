#!/bin/sh
# Build the Arena component (release/jungle-muse-<version>.wasm), the
# conformance fixture component, and run the admission checklist.
#
#   sh tools/build_arena.sh
#
# Requires: cargo + wasm32-unknown-unknown target, wasm-tools (pinned
# prebuilt in tools/bin/ or on PATH; see README "Toolchain pins"), and
# jco tooling (`npm install` in tools/arena/) for the admission checks.
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$ROOT"

WASM_TOOLS=""
for cand in "$ROOT/tools/bin/wasm-tools.exe" "$ROOT/tools/bin/wasm-tools" wasm-tools; do
    if [ -x "$cand" ] || command -v "$cand" >/dev/null 2>&1; then WASM_TOOLS=$cand; break; fi
done
if [ -z "$WASM_TOOLS" ]; then
    echo "wasm-tools not found. Install the pinned prebuilt binary (see README" >&2
    echo "Toolchain pins) into tools/bin/ or put wasm-tools on PATH." >&2
    exit 1
fi
echo "wasm-tools: $("$WASM_TOOLS" --version)"

VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' arena/Cargo.toml | head -1)
OUT="release/jungle-muse-$VERSION.wasm"
mkdir -p release target/fixture

cargo build --release --target wasm32-unknown-unknown --manifest-path arena/Cargo.toml
"$WASM_TOOLS" component new arena/target/wasm32-unknown-unknown/release/jungle_arena.wasm -o "$OUT"
# Exactly one current release component may live in release/; older
# versions remain available from their git tags for head-to-head play.
for old in release/jungle-muse-*.wasm; do
    [ -e "$old" ] || continue
    [ "$old" = "$OUT" ] || rm -f "$old"
done
echo "component: $OUT ($(wc -c < "$OUT") bytes)"

cargo build --release --target wasm32-unknown-unknown --manifest-path fixture/Cargo.toml
"$WASM_TOOLS" component new fixture/target/wasm32-unknown-unknown/release/jungle_fixture.wasm \
    -o target/fixture/jungle-fixture.wasm
echo "fixture:   target/fixture/jungle-fixture.wasm ($(wc -c < target/fixture/jungle-fixture.wasm) bytes)"

if [ -d tools/arena/node_modules ]; then
    node tools/check_admission.mjs "$OUT"
else
    echo "NOTE: tools/arena/node_modules missing - admission checks skipped." >&2
    echo "      Run: (cd tools/arena && npm install) then node tools/check_admission.mjs" >&2
fi
