#!/bin/sh
# One-command release: produces and verifies the committed artifacts in
# release/ (jungle-muse-<version>.wasm, index.html, arena-info.json and
# SHA256.txt). Fail-fast: any failing gate stops the release.
#
#   sh tools/build_release.sh
#
# Prerequisites: cargo (+ wasm32-unknown-unknown), Node, Python,
# wasm-tools in tools/bin/ or PATH, and `npm install` in tools/arena/.
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$ROOT"

echo "== tool versions =="
cargo --version
rustc --version
node --version
python --version
WASM_TOOLS=""
for cand in "$ROOT/tools/bin/wasm-tools.exe" "$ROOT/tools/bin/wasm-tools" wasm-tools; do
    if [ -x "$cand" ] || command -v "$cand" >/dev/null 2>&1; then WASM_TOOLS=$cand; break; fi
done
if [ -z "$WASM_TOOLS" ]; then
    echo "wasm-tools is required for a release (see README Toolchain pins)" >&2
    exit 1
fi
"$WASM_TOOLS" --version
if [ ! -d tools/arena/node_modules/@bytecodealliance/jco-transpile ]; then
    echo "jco tooling is required for a release: run (cd tools/arena && npm install)" >&2
    exit 1
fi

echo "== rules digest gate =="
python tools/check_rules_digest.py
node tools/check_theme_parity.mjs

echo "== Rust tests =="
export CORPUS_PATH="$ROOT/tests/golden/corpus.txt"
cargo test --release --manifest-path engine/Cargo.toml
cargo test --release --manifest-path bridge/Cargo.toml
cargo test --release --manifest-path arena/Cargo.toml
cargo test --release --manifest-path fixture/Cargo.toml

echo "== core engine wasm (standalone) =="
sh tools/build_wasm.sh

echo "== arena component + admission checklist =="
sh tools/build_arena.sh

echo "== single-file HTML =="
node tools/build_single_html.mjs

echo "== conformance host assets =="
node tools/build_conformance.mjs

echo "== JS + arena tests =="
node --test tests/js/*.test.mjs
node --test tests/arena/*.test.mjs

echo "== hashes =="
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' arena/Cargo.toml | head -1)
WASM="release/jungle-muse-$VERSION.wasm"
if command -v sha256sum >/dev/null 2>&1; then SUM="sha256sum"; else SUM="shasum -a 256"; fi
(cd release && $SUM "jungle-muse-$VERSION.wasm" index.html > SHA256.txt)
cat release/SHA256.txt
test -s "$WASM" && test -s release/index.html && test -s release/arena-info.json
echo "RELEASE OK: $WASM + release/index.html (commit both, plus release/SHA256.txt and release/arena-info.json)"
