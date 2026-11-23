# v1.2.0 strength report (rules-v2 migration)

This report covers only the 2026-11-23 requirement update: the
`desktop-jungle-v2` threefold-repetition draw, the WIT `model-platform`
field, and the identity-derived title/filename. The full v1.1 candidate
history and final suite are in
[`../v1.1.0/strength-report.md`](../v1.1.0/strength-report.md); every raw
run below is also logged in `STRENGTH.md` (rows 23–29).

## Binaries

- **Shipped 1.2.0:** `release/muse-wonder-full-1-0-contributor-deepseek-harness-1.2.0.wasm`,
  90,305 bytes, SHA-256
  `c4870a6fe5bd80b6243e58a9315516c4477987e4f93a3e991834c5a837b521b9`
  (arena 1.2.0, engine 0.3.0, rules `desktop-jungle-v2`). It is the
  earlier same-day 1.2.0 build (`9abcbd5e…`) with only the simplified
  title/filename naming; rows 30/30b in `STRENGTH.md` prove identical
  games over 260 paired games.
- **Immediate previous release:** the shipped 1.1.0 component
  `b3df0798…` (rules v1), preserved under `target/candidates/`.
- **Frozen v1.0.0:** commit `22d69d8`, component `df6805ae…`.
- **First v2 build (investigation only):** `aa194964…`, identical to the
  shipped binary except it searched second occurrences normally.
- All matches below use the updated local **v2 referee**
  (`conformance/referee.js`), paired colour-swapped openings, Hard
  difficulty, and the harness per-move deadline of 5 s. Machine: Windows,
  8 logical CPUs, Node 26, 8 shards.

## Results

Null test (first v2 build vs itself, 5k, 50 pairs): exactly 50.0%, all
pairs split 1–1; outcomes included 10 repetition draws, confirming the
new referee path end-to-end.

### First v2 build vs previous release — a real regression to fix

Searching a *second* occurrence normally (only the third is terminal)
measured worse than the previous release, whose search scored any repeat
as drawish:

| budget | pairs | score | Elo [paired 95% CI] |
|---|---|---|---|
| 1k | 200 | 52.6% | +18.3 [−4.2, +40.9] |
| 5k | 200 | 51.1% | +7.8 [−14.0, +29.7] |
| 20k | 400 | 48.3% | −11.7 [−28.1, +4.6] |
| 100k | 100 | 48.5% | −10.4 [−38.3, +17.3] |
| 500k | 40 | 45.0% | −34.9 [−65.9, −4.4] |

Two candidate fixes were measured head-to-head against that build:

- Restoring TT use at second occurrences: +1.7 [−6.3, +9.7] @20k and
  −8.7 [−33.0, +15.6] @500k — no difference; rejected as the explanation.
- Restoring the pre-v2 **drawish score for a second occurrence** (exact
  thirds remain terminal; a den-entry win still outranks the cutoff):
  +13.5 [−2.6, +29.6] @20k and **+34.9 [+2.0, +68.3] @500k** — kept. It
  steers the side that is ahead away from allowing a third occurrence
  and the side that is behind toward a shuffle that can become one.

### Shipped 1.2.0 vs previous release (gate)

| budget | pairs | score | Elo [paired 95% CI] | reading |
|---|---|---|---|---|
| 20k | 400 | 49.6% | −2.6 [−7.1, +1.9] | statistically identical (384/400 pairs split) |
| 500k | 40 | 49.4% | −4.3 [−23.6, +14.9] | statistically identical (35/40 pairs split) |

### Headline vs frozen v1.0.0 (first v2 build, v2 referee)

+277.0 Elo [+257.2, +298.5] at 20k over 400 pairs (83.1%), zero forfeits.
The shipped binary differs from that build only in the second-occurrence
search score above, which measured non-negative against it, so the
headline carries over.

Difficulty ordering on the new binary at a 100k host budget: Medium
+260.5 [+215.1, +315.0] over Easy and Hard +149.3 [+115.0, +186.5] over
Medium (100 pairs each) — Easy < Medium < Hard holds.

## Timings

- Admission (Node, opening): 20k nodes 23 ms; 500k 463 ms; 57 checks pass.
- Standalone Hard (shell-style absolute deadlines,
  `tools/bench_standalone.mjs`): 40 opening moves p50/p95/max
  951/954/955 ms; one full AI-vs-AI game drawn in 68 plies at
  947/953/955 ms — every move inside the 1,000 ms request ceiling.
- Browsers (file://, transport request → reply): first Hard reply
  932 ms in Chrome 158 and 952 ms in Edge 158.
- The current Arena's own browser conformance runner passes the shipped
  component (admission, render stability, instance isolation, flip, and
  full matches as Red/Blue/self, Chrome 158).

## Limitations

- Elo figures are paired-opening statistics, not independent games; the
  500k samples are 40 pairs, so their intervals are wide.
- Repetition draws are common at high budgets (53–62 of 80 games at
  500k in these runs) and compress score differences there.
- The second-occurrence drawish score is a search heuristic, not the
  referee rule: the referee (Rust `Game`, JS referee, Python oracle)
  draws only on the third occurrence, verified by the brief's
  adjudication rows in all three implementations.
