#!/bin/sh
# Build the engine WebAssembly module.
#
#   sh tools/build_wasm.sh
#
# Normal machines: uses cargo (requires the wasm32-unknown-unknown target:
# `rustup target add wasm32-unknown-unknown`). This sandbox: direct rustc
# codegen plus a hand-invoked rust-lld link (set RUSTC and RUST_LLD).
# Output: target/hand/wasm/jungle_engine.wasm
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
OUT=$ROOT/target/hand/wasm
RUSTC=${RUSTC:-rustc}
# Same version-baking as tools/build_rust.sh (see comment there).
export CARGO_PKG_VERSION=${CARGO_PKG_VERSION:-0.1.0}
mkdir -p "$OUT"

if command -v cargo >/dev/null 2>&1 && [ "${RUST_BUILD:-auto}" != manual ]; then
    # Module root is the bridge crate (RPC + session + engine). No workspace
    # root exists, so each crate owns its target dir: bridge/target/... .
    (cd "$ROOT/bridge" && cargo build --release --target wasm32-unknown-unknown)
    cp "$ROOT/bridge/target/wasm32-unknown-unknown/release/jungle_bridge.wasm" \
        "$OUT/jungle_engine.wasm"
    exit 0
fi

WASMLIB=$("$RUSTC" --print sysroot)/lib/rustlib/wasm32-unknown-unknown/lib
LLD=${RUST_LLD:-rust-lld}
echo "[manual] $RUSTC -> $LLD"
# NOTE: full codegen (NOT --emit=obj -o, which silently keeps one CGU and
# drops the allocator-shim unit and breaks heap use). Link every rcgu.o.
rm -rf "$OUT/objs" && mkdir -p "$OUT/objs"
# Module root is the bridge crate (RPC + session + engine). Engine first as
# an rlib for the same target, then full bridge codegen; the link-spawn
# failure is expected here (objects are kept).
"$RUSTC" -O --edition=2021 --target wasm32-unknown-unknown \
    --crate-type=rlib --crate-name jungle_engine \
    "$ROOT/engine/src/lib.rs" -o "$OUT/libjungle_engine_wasm.rlib" 2>"$OUT/codegen.log" \
    || { cat "$OUT/codegen.log"; exit 1; }
if ! (cd "$OUT/objs" && "$RUSTC" -O --edition=2021 --target wasm32-unknown-unknown \
    --crate-type=cdylib --crate-name jungle_bridge \
    "$ROOT/bridge/src/lib.rs" --extern "jungle_engine=$OUT/libjungle_engine_wasm.rlib" \
    -o bridge.wasm) 2>>"$OUT/codegen.log"; then
    if ! grep -q "could not exec the linker" "$OUT/codegen.log" \
        || ! ls "$OUT"/objs/*.o >/dev/null 2>&1; then
        cat "$OUT/codegen.log"
        exit 1
    fi
fi
# The bridge objects reference (not embed) the engine crate, so extract the
# engine rlib objects and link them too. Without this the module leaves the
# engine's Game/search symbols as host imports and can never run standalone.
rm -rf "$OUT/eng_objs" && mkdir -p "$OUT/eng_objs"
(cd "$OUT/eng_objs" && ar x "$OUT/libjungle_engine_wasm.rlib")
rm -f "$OUT"/eng_objs/*.rmeta*
# Exactly one host import is sanctioned: the millisecond clock the JS host
# provides (see engine/src/search.rs). This rust-lld has no
# --allow-undefined-file, so link permissively and then reject any module
# whose import section is wider than the sanctioned host ABI.
# shellcheck disable=SC2086
"$LLD" -flavor wasm --export-all --allow-undefined \
    -z stack-size=1048576 --stack-first --no-demangle --no-entry \
    "$OUT"/objs/*.o "$OUT"/eng_objs/*.o \
    "$WASMLIB"/libpanic_abort-*.rlib "$WASMLIB"/libstd-*.rlib \
    "$WASMLIB"/libdlmalloc-*.rlib "$WASMLIB"/libcfg_if-*.rlib \
    "$WASMLIB"/librustc_demangle-*.rlib "$WASMLIB"/libstd_detect-*.rlib \
    "$WASMLIB"/libhashbrown-*.rlib "$WASMLIB"/librustc_std_workspace_alloc-*.rlib \
    "$WASMLIB"/libminiz_oxide-*.rlib "$WASMLIB"/libadler2-*.rlib \
    "$WASMLIB"/libunwind-*.rlib "$WASMLIB"/liblibc-*.rlib \
    "$WASMLIB"/librustc_std_workspace_core-*.rlib "$WASMLIB"/liballoc-*.rlib \
    "$WASMLIB"/libcore-*.rlib "$WASMLIB"/libcompiler_builtins-*.rlib \
    -o "$OUT/jungle_engine.wasm" --gc-sections --no-entry -O3 >"$OUT/link.log" 2>&1
cat "$OUT/link.log"
test -s "$OUT/jungle_engine.wasm"
# Gate: the module must be self-contained apart from the sanctioned host
# clock import. Any wider import section means engine objects went missing.
python3 - "$OUT/jungle_engine.wasm" <<'EOF'
import struct, sys
data = open(sys.argv[1], 'rb').read()
assert data[:4] == b'\x00asm', 'not a wasm module'
pos = 8
def uleb():
    global pos
    r = s = 0
    while True:
        b = data[pos]; pos += 1
        r |= (b & 0x7F) << s; s += 7
        if not b & 0x80:
            return r
imports = []
while pos < len(data):
    sid = data[pos]; pos += 1
    size = uleb(); end = pos + size
    if sid == 2:
        for _ in range(uleb()):
            ml = uleb(); mod = data[pos:pos + ml].decode(); pos += ml
            fl = uleb(); fld = data[pos:pos + fl].decode(); pos += fl
            kind = data[pos]; pos += 1
            if kind == 0:
                uleb()
            elif kind == 1:
                pos += 1; uleb()
            elif kind == 2:
                et = data[pos]; pos += 1
                uleb(); uleb()
            elif kind == 3:
                uleb()
            else:
                raise SystemExit(f'unknown import kind {kind}')
            imports.append(f'{mod}.{fld}')
    pos = end
allowed = {'env.jungle_now_ms'}
bad = [i for i in imports if i not in allowed]
print('imports:', imports if imports else '(none)')
if bad:
    raise SystemExit(f'UNSANCTIONED IMPORTS: {bad}')
EOF
ls -la "$OUT/jungle_engine.wasm"
