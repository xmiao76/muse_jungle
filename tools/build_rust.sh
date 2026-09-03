#!/bin/sh
# Build + test the Rust workspace.
#
#   sh tools/build_rust.sh [engine|bridge|all]   (default: all)
#
# Uses `cargo` when it can actually compile here; otherwise falls back to
# direct `rustc` invocations (this sandbox blocks cargo->rustc->cc spawning,
# so set RUSTC to the real toolchain rustc, e.g.
# RUSTC=/tmp/rustup/toolchains/stable-*/bin/rustc).
# Outputs land in target/hand/ (gitignored via target/).
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
OUT=$ROOT/target/hand
RUSTC=${RUSTC:-rustc}
# Manual rustc builds have no cargo to supply CARGO_PKG_VERSION, so bake the
# workspace version here (bridge/src/rpc.rs reads it via option_env!).
export CARGO_PKG_VERSION=${CARGO_PKG_VERSION:-0.1.0}
LIBDIR=""
CORPUS=${CORPUS_PATH:-$ROOT/tests/golden/corpus.txt}

mkdir -p "$OUT"

syslib() {
    # $1 = lib name pattern, e.g. 'libstd-*.so'
    # Prefer the host target dir: other installed targets (e.g. wasm32 std)
    # sort first in a bare glob and would poison native links.
    sysroot=$("$RUSTC" --print sysroot)
    host=$("$RUSTC" -vV | sed -n 's/^host: //p')
    ls "$sysroot"/lib/rustlib/"$host"/lib/$1 2>/dev/null | head -n 1
}

build_manual() {
    echo "[manual] rustc=$RUSTC"
    "$RUSTC" -O --edition=2021 --crate-type=rlib --crate-name jungle_engine \
        "$ROOT/engine/src/lib.rs" -o "$OUT/libjungle_engine.rlib"
    "$RUSTC" -O --edition=2021 --crate-type=rlib --crate-name jungle_bridge \
        "$ROOT/bridge/src/lib.rs" --extern "jungle_engine=$OUT/libjungle_engine.rlib" \
        -L "dependency=$OUT" -o "$OUT/libjungle_bridge.rlib"
}

cdylib_manual() {
    # Shared library for ctypes harnesses (tools/match.py, tools/agree.py).
    # rustc cannot spawn the linker here, so emit objects and link by hand.
    objdir=$OUT/cdylib_objs
    rm -rf "$objdir" && mkdir -p "$objdir"
    (cd "$objdir" && "$RUSTC" -O --edition=2021 --crate-type=cdylib \
        --crate-name jungle_engine "$ROOT/engine/src/lib.rs" --emit=obj)
    # shellcheck disable=SC2086
    cc -shared "$objdir"/*.o "$(syslib 'libstd-*.so')" -o "$OUT/libjungle_engine.so" \
        -lpthread -ldl -lm
}

test_manual() {
    # $1 = crate dir, $2 = extern flag (may be empty)
    dir=$1; ext=${2:-}
    for t in "$dir"/tests/*.rs; do
        name=$(basename "$t" .rs)
        obj=$OUT/${name}.o
        bin=$OUT/${name}
        # shellcheck disable=SC2086
        "$RUSTC" -O --edition=2021 --test "$t" $ext -L "dependency=$OUT" \
            --emit=obj -o "$obj"
        # shellcheck disable=SC2086
        link_test_manual "$obj" "$bin" $ext
    done
}

link_test_manual() {
    obj=$1; out=$2; shift 2
    TESTRLIB=$(syslib 'libtest-*.rlib')
    GETOPTS=$(syslib 'libgetopts-*.rlib')
    STD=$(syslib 'libstd-*.so')
    rlibs=""
    # turn '--extern name=path' pairs into bare rlib paths for cc
    while [ $# -gt 0 ]; do
        case $1 in
            --extern) rlibs="$rlibs ${2#*=}"; shift 2;;
            *) shift;;
        esac
    done
    # shellcheck disable=SC2086
    # NOTE: rlibs appear twice (before and after the sysroot libs) so that
    # left-to-right `ld` resolution works regardless of --extern order:
    # a crate listed before its dependency would otherwise be skipped.
    cc "$obj" $rlibs "$TESTRLIB" "$GETOPTS" "$STD" $rlibs -o "$out" -lpthread -ldl -lm
}

run_tests() {
    # $1 = crate dir
    for t in "$1"/tests/*.rs; do
        name=$(basename "$t" .rs)
        echo "--- $name"
        LD_LIBRARY_PATH=$(dirname "$(syslib 'libstd-*.so')") \
            CORPUS_PATH=$CORPUS "$OUT/${name}" --nocapture
    done
}

WHAT=${1:-all}
# NOTE: under sandboxes that block cargo->rustc->cc spawning, export
# RUST_BUILD=manual and RUSTC=<real toolchain rustc>.
if ! command -v cargo >/dev/null 2>&1 || [ "${RUST_BUILD:-auto}" = manual ]; then
    build_manual
    ENG_EXT="--extern jungle_engine=$OUT/libjungle_engine.rlib"
    # desktop host logic has no Tauri dependency, so it builds everywhere;
    # main.rs (Tauri glue) compiles on Windows CI only.
    desktop_host_manual() {
        "$RUSTC" -O --edition=2021 --test "$ROOT/desktop/src/host.rs" \
            --extern "jungle_bridge=$OUT/libjungle_bridge.rlib" \
            --extern "jungle_engine=$OUT/libjungle_engine.rlib" \
            -L "dependency=$OUT" --emit=obj -o "$OUT/host.o"
        link_test_manual "$OUT/host.o" "$OUT/host" \
            --extern "jungle_bridge=$OUT/libjungle_bridge.rlib" \
            --extern "jungle_engine=$OUT/libjungle_engine.rlib"
        LD_LIBRARY_PATH=$(dirname "$(syslib 'libstd-*.so')") "$OUT/host" --nocapture
    }
    case $WHAT in
        engine) test_manual "$ROOT/engine" "$ENG_EXT"; run_tests "$ROOT/engine";;
        bridge) test_manual "$ROOT/bridge" "--extern jungle_engine=$OUT/libjungle_engine.rlib --extern jungle_bridge=$OUT/libjungle_bridge.rlib"; run_tests "$ROOT/bridge";;
        desktop) desktop_host_manual;;
        cdylib) cdylib_manual;;
        *) cdylib_manual
           test_manual "$ROOT/engine" "$ENG_EXT"
           test_manual "$ROOT/bridge" "--extern jungle_engine=$OUT/libjungle_engine.rlib --extern jungle_bridge=$OUT/libjungle_bridge.rlib"
           run_tests "$ROOT/engine"; run_tests "$ROOT/bridge"
           desktop_host_manual;;
    esac
else
    (cd "$ROOT" && cargo test --workspace)
fi
