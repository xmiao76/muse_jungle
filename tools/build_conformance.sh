#!/bin/sh
# Build the browser conformance host assets (conformance/gen/).
#
#   sh tools/build_conformance.sh
#
# Requires sh tools/build_arena.sh to have produced the release and
# fixture components, and `npm install` in tools/arena/.
# Then serve the repo root and open /conformance/:
#   python -m http.server 8000 --> http://localhost:8000/conformance/
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$ROOT"
node tools/build_conformance.mjs
