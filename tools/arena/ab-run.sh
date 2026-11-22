#!/bin/sh
# Sharded paired A/B run + merge.
#   sh tools/arena/ab-run.sh <base.wasm> <cand.wasm> <label> [pairs] [budget] [shards] [difficulty] [first-pair]
# Extra ab-match flags (e.g. --base-difficulty easy) may be passed in $AB_ARGS.
# Writes target/ab/<label>-<budget>-<start>.json shards and prints the merged
# result (tools/arena/ab-merge.mjs). Each shard plays its own opening range.
set -eu
BASE=$1
CAND=$2
LABEL=$3
PAIRS=${4:-200}
BUDGET=${5:-20000}
SHARDS=${6:-6}
DIFF=${7:-hard}
FIRST=${8:-0}
for n in "$PAIRS" "$BUDGET" "$SHARDS" "$FIRST"; do
    case $n in
        ''|*[!0-9]*) echo "ab-run: numeric arguments must be non-negative integers (got '$n')" >&2; exit 2 ;;
    esac
done
case $LABEL in
    ''|*[!A-Za-z0-9._-]*|.*) echo "ab-run: label must match [A-Za-z0-9._-]+ (got '$LABEL')" >&2; exit 2 ;;
esac
if [ "$SHARDS" -lt 1 ] || [ "$PAIRS" -lt 1 ]; then
    echo "ab-run: pairs and shards must be at least 1" >&2
    exit 2
fi
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
cd "$ROOT"
mkdir -p target/ab
PER=$(( (PAIRS + SHARDS - 1) / SHARDS ))
START=$FIRST
END=$((FIRST + PAIRS))
FILES=""
while [ "$START" -lt "$END" ]; do
    N=$PER
    if [ $((START + N)) -gt "$END" ]; then N=$((END - START)); fi
    OUT="target/ab/$LABEL-$BUDGET-$START.json"
    rm -f "$OUT"
    node tools/arena/ab-match.mjs --base "$BASE" --chal "$CAND" --pairs "$N" \
        --start-pair "$START" --budget "$BUDGET" --difficulty "$DIFF" \
        --progress-every 0 ${AB_ARGS:-} --json "$OUT" > "target/ab/$LABEL-$BUDGET-$START.log" 2>&1 &
    FILES="$FILES $OUT"
    START=$((START + N))
done
wait
# shellcheck disable=SC2086
node tools/arena/ab-merge.mjs $FILES
