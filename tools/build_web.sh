#!/bin/sh
# Assemble the static web site (Cloudflare Pages deploys ONLY this dir).
#
#   sh tools/build_web.sh
#
# Output: public/ = ui/index.html (booting js/web-main.js) + ui/js +
# ui/css + the built wasm engine + the Arena component and its
# arena-info.json (for the Download Arena .wasm action) when a release
# build exists. No bundler, no functions, no secrets.
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
WASM=$ROOT/target/hand/wasm/jungle_engine.wasm
OUT=$ROOT/public

if [ ! -s "$WASM" ]; then
    echo "missing $WASM -- run sh tools/build_wasm.sh first" >&2
    exit 1
fi

rm -rf "$OUT"
mkdir -p "$OUT/js" "$OUT/css"
cp "$ROOT/ui/index.html" "$OUT/index.html"
cp "$ROOT"/ui/js/*.js "$OUT/js/"
cp "$ROOT"/ui/css/*.css "$OUT/css/" 2>/dev/null || true
cp "$WASM" "$OUT/js/jungle_engine.wasm"
# The shared index boots bootstrap.js (desktop); the site boots web-main.js.
sed -i 's|src="js/bootstrap.js"|src="js/web-main.js"|' "$OUT/index.html"
grep -q 'js/web-main.js' "$OUT/index.html"

# Arena download: copy the release component + metadata if built. If one
# exists without the other, or the metadata does not describe these exact
# bytes, fail instead of publishing a stale SHA-256/download.
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT/arena/Cargo.toml" | head -1)
COMPONENT="$ROOT/release/jungle-muse-$VERSION.wasm"
INFO="$ROOT/release/arena-info.json"
[ -s "$INFO" ] || INFO="$ROOT/target/arena-info.json"
if [ -s "$COMPONENT" ] || [ -s "$INFO" ]; then
    if [ ! -s "$COMPONENT" ] || [ ! -s "$INFO" ]; then
        echo "incomplete Arena release metadata: component and arena-info.json must both exist" >&2
        echo "Run sh tools/build_arena.sh to refresh both." >&2
        exit 1
    fi
    if command -v sha256sum >/dev/null 2>&1; then
        HASH=$(sha256sum "$COMPONENT" | awk '{print $1}')
    else
        HASH=$(shasum -a 256 "$COMPONENT" | awk '{print $1}')
    fi
    if ! grep -Fq "\"filename\": \"jungle-muse-$VERSION.wasm\"" "$INFO" || ! grep -Fq "\"sha256\": \"$HASH\"" "$INFO"; then
        echo "arena-info.json is stale for jungle-muse-$VERSION.wasm" >&2
        echo "Run sh tools/build_arena.sh to refresh admission metadata." >&2
        exit 1
    fi
    cp "$COMPONENT" "$OUT/jungle-muse-$VERSION.wasm"
    cp "$INFO" "$OUT/arena-info.json"
    echo "arena download: jungle-muse-$VERSION.wasm + arena-info.json (sha256 $HASH)"
else
    echo "NOTE: no release component/arena-info.json - Download Arena .wasm will be hidden on the site." >&2
    echo "      Run sh tools/build_arena.sh to include it." >&2
fi

cat >"$OUT/_headers" <<EOF
/js/jungle_engine.wasm
  Content-Type: application/wasm
/jungle-muse-$VERSION.wasm
  Content-Type: application/wasm
EOF

ls -la "$OUT" "$OUT/js"
