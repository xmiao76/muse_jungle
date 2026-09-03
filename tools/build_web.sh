#!/bin/sh
# Assemble the static web site (Cloudflare Pages deploys ONLY this dir).
#
#   sh tools/build_web.sh
#
# Output: public/ = ui/index.html (booting js/web-main.js) + ui/js +
# ui/css + the built wasm engine. No bundler, no functions, no secrets.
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

cat >"$OUT/_headers" <<'EOF'
/js/jungle_engine.wasm
  Content-Type: application/wasm
EOF

ls -la "$OUT" "$OUT/js"
