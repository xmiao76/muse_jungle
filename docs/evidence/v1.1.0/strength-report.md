# v1.1.0 strength report

## What was measured

- **Challenger (measured release binary):** `release/jungle-muse-1.1.0.wasm`
  as measured, 83,401 bytes, SHA-256
  `b4bd7758dbb34c12b15884232db1e2b036388bfcfd9414cfd903003fbc7f7bac`
  (arena 1.1.0, engine 0.2.0). All final-suite numbers below were measured on
  these committed bytes, not on a candidate build. Two same-version rebuilds
  followed at the owner's direction, each proven to play identically to its
  predecessor over 260 paired games (200 pairs @20k and 60 @100k, every pair
  split 1–1): a combined-attribution metadata rebuild
  (`135c09c7…`, 83,509 bytes; `STRENGTH.md` rows 21/21b), then a rebuild
  adding the required WIT `github-url` field
  (`b3df0798…`, 83,530 bytes; rows 22/22b). Admission, all test suites, and
  the browser smoke were re-run on each rebuilt artifact. The subsequent
  1.2.0 rules-v2 release is measured separately in
  [`../v1.2.0/strength-report.md`](../v1.2.0/strength-report.md).
- **Baseline opponent:** frozen v1.0.0, commit `22d69d8`, tag `v1.0.0`,
  component SHA-256
  `df6805aee70d3c6028ec82589ad1827307c01b1bed9accbea53b627a23af1b94`
  (copy at `target/baselines/jungle-muse-1.0.0.wasm`, gitignored).
- **Harness:** `tools/arena/ab-run.sh` → `tools/arena/ab-match.mjs`,
  component vs component through jco, refereed independently by
  `conformance/referee.js`. Paired openings from `tests/golden/openings.txt`
  (1,000 lines of 4/6/8-ply prefixes, prefix-stable); every opening is played
  with colours swapped at the same seed and node budget. The pair score
  (0–2) is the statistical unit; the 95% CI comes from paired variance.
  Default per-move harness deadline: 5 s (the Arena default).
- **Machine:** Windows 10, 8 logical CPUs, Node 26. A/B matches run as 8
  concurrent shards unless stated; timing benchmarks run as a single process
  on an otherwise idle machine.
- **Complete raw log:** `STRENGTH.md` ("v1.1 engine programme — measured
  runs", rows 1–20) records every run, including rejected candidates. The
  final suite was re-run on 2026-11-22 (`target/final_runs.sh`; merges in
  gitignored `target/final-runs.out`).

## Ship gates (plan) — verdict

| gate | required | measured | verdict |
|---|---|---|---|
| Primary @20k nodes | ≥ +50 Elo (target); ≥ +25 with paired 95% CI excluding 0 (minimum) | **+287.3 [+266.1, +310.3]**, 400 pairs | **PASS** |
| No regression @1k/5k/100k/500k | paired CI lower bound > −20 Elo at each | +420.9 / +372.7 / +166.6 / +104.3 lower bounds | **PASS** |
| Difficulty ordering | Easy < Medium < Hard head-to-head | Medium +326.4 over Easy; Hard +123.0 over Medium (100 pairs each @100k) | **PASS** |
| Arena deadline safety | p95 `choose-move` well under 1 s @20k; ≤ 2.5 s @500k | p95 23.5 ms @20k; p95/max 536 ms @500k (uncontended bench) | **PASS** |
| Standalone Hard latency | p95 1–2 s/move, hard deadline respected | p50/p95/max 1801/1803/1804 ms (1.2 s soft / 1.8 s hard) | **PASS** |
| NPS | ≥ 2× v1.0 on fixed bench suite | ≈1.4× native (1.197M vs ~840k nps); 1.13× @20k and 1.60× @500k component wall-time | **NOT MET** (reported, not hidden: the Elo gain is search/eval quality, not raw speed) |
| Harness sanity | same-binary null test consistent with 50% | exactly 50.0%, all 50 pairs split 1–1 @5k | **PASS** |

## Final paired results (release `b4bd7758` vs v1.0.0)

| test | budget | pairs | score | Elo [paired 95% CI] | draws | forfeits |
|---|---|---|---|---|---|---|
| null (vs itself) | 5k | 50 | 50.0% | +0.0 [+0.0, +0.0] | 32/100 | 0 |
| vs v1.0.0 | 1k | 200 | 93.8% | +470.4 [+420.9, +536.7] | 38/400 | 0 |
| vs v1.0.0 | 5k | 200 | 91.8% | +418.5 [+372.7, +477.3] | 48/400 | 0 |
| vs v1.0.0 | 20k | 400 | 83.9% | +287.3 [+266.1, +310.3] | 235/800 | 0 |
| vs v1.0.0 | 100k | 100 | 76.3% | +202.6 [+166.6, +243.1] | 83/200 | 0 |
| vs v1.0.0 | 500k | 40 | 70.6% | +152.4 [+104.3, +206.7] | 47/80 | 0 |
| Medium vs Easy (same binary) | 100k host | 100 | 86.8% | +326.4 [+275.1, +392.2] | 35/200 | 0 |
| Hard vs Medium (same binary) | 100k host | 100 | 67.0% | +123.0 [+92.5, +155.5] | 94/200 | 0 |

The Elo advantage shrinks as the budget grows (the v1.0 search also improves
with more nodes), but remains decisive at every tested budget.

## Review-fix no-regression check

The code/security review fixes were applied after the pre-review binary
(`fe508afa…`) had produced its headline numbers. The review-fix release
(`b4bd7758…`) was played directly against the pre-review release: 200 pairs
@20k and 60 pairs @100k, 50.0% in both, every pair splitting exactly 1–1 —
identical games in all 520 test games. The final suite above nevertheless
re-measured the exact release bytes end-to-end; its results are close to (but
not exactly) the pre-review figures, e.g. +287.3 vs +286.5 Elo @20k and a
null-test outcome mix of 68 den wins / 32 draws vs 64/36. Identical play at
20k/100k must therefore not be read as a proof of identical play everywhere.

## Requirement update: `github-url` + one-second standalone Hard

After the final suite, the brief changed in two ways (2026-11-22; the game
version stayed 1.1.0 at the owner's direction). First, the WIT metadata
record gained the required `github-url` field; the rebuilt component
(`b3df0798…`) returns `https://github.com/xmiao76/muse_jungle` and passes
the updated 55-check local admission. It played identical games to the
previous shipped component over 260 paired games (`STRENGTH.md` rows
22/22b), so every strength figure above carries over. Second, standalone
Hard now controls its thinking to one second per move: the shell sends an
absolute request deadline (`deadlineEpochMs = Date.now() + 1000`), the
engine searches to 950 ms and reserves 50 ms for the reply to reach the UI.
Measured with shell-style deadlines (`tools/bench_standalone.mjs`): 40
opening moves at p50/p95/max 951/958/963 ms, and one full Hard AI-vs-AI game
(188 plies, drawn by the no-capture rule) at 947/952/955 ms — every move
inside the ceiling. In real browsers the first Hard reply measured 933 ms
(Chrome) and 956 ms (Edge) from transport request to reply. The Arena
entrant is unchanged in behaviour: clock-free, node-budget bounded.

## Candidate programme (kept / rejected)

Every candidate was a separate measured experiment at 20k nodes against the
previously kept stack, kept only when the paired CI lower bound was > 0 (see
`STRENGTH.md` for full rows):

**Kept, in order:**

- E1+E2+E3+E4a stack — repetition/100-quiet-ply context; incremental Zobrist,
  fixed search tables, staged move picker; interior PVS; ply-adjusted
  terminal scores in quiescence (screen vs v1.0: +6.9 [−9.0, +23.0] @5k,
  +13.9 [−3.4, +31.3] @20k, carried forward as foundations).
- E7a true BFS route-distance evaluation: +13.7 [+2.7, +24.8], 1,000 pairs.
- E4b den-threat quiescence + exact win-in-1 scoring:
  +142.1 [+115.4, +170.4], 200 pairs.
- E7b partial-iteration root move (use a move proven best so far in a
  budget-cut iteration instead of discarding the iteration):
  +56.1 [+32.3, +80.4], 200 pairs.
- T1a Texel tuning round 1 (4,000 self-play games, 305,269 quiet positions;
  fitted `eval::Params`): +76.8 [+48.6, +106.0], 200 pairs.

**Rejected and code removed / constants disabled:**

- E5a draw contempt 30: −9.6 [−25.3, +6.1].
- E5b late-move reductions: −18.3 [−45.3, +8.6].
- E6 den-threat extension +1 ply: −9.6 [−26.0, +6.9].
- E5c reverse futility pruning: −14.8 [−33.5, +3.9].
- T2 Texel round 2: +6.1 [−23.8, +36.1] @20k and +11.3 [−16.6, +39.3] @5k
  (inconclusive, degenerate material weights) — the two-round tuning budget
  is spent; T1a stays.
- E4c removing quiescence width caps: −0.9 [−2.6, +0.8] (199/200 pairs
  identical — the caps almost never bind).
- E3b aspiration window ±100: −4.3 [−29.3, +20.6].

The plan stop rule fired (minimum gate met by a wide margin; T2/E4c/E3b
rejected in a row), so the engine is frozen at the T1a stack. E8 low-piece
search, E9 opening book, and any neural evaluation were not started.

## Timings (idle machine, single process)

`tools/arena/bench-component.mjs`, opening/early-middlegame positions:

| budget | component | mean | p50 | p95 | max |
|---|---|---|---|---|---|
| 20k, 40 positions | v1.0.0 | 24.3 ms | 24.4 ms | 27.2 ms | 28.2 ms |
| 20k, 40 positions | v1.1.0 | 21.4 ms | 20.9 ms | 23.5 ms | 28.4 ms |
| 500k, 20 positions | v1.0.0 | 730.5 ms | 648.0 ms | 1,342 ms | 1,342 ms |
| 500k, 20 positions | v1.1.0 | 457.3 ms | 454.0 ms | 536 ms | 536 ms |

(The component reports no node count, so these are wall times at a fixed
budget, not directly comparable NPS figures.)

`tools/bench_standalone.mjs`, timed play, 40 moves each: Hard
p50/p95/max 1801/1803/1804 ms (the 1.8 s hard deadline binds; target band
1–2 s); Medium 18/33/35 ms; Easy 2/5/7 ms.

Native: `engine/examples/bench_search` at 100k nodes over 10 fixed positions
— 800,259 nodes in 668.7 ms = **1.197M nps**, depths 6–7 on the corpus
positions. Against the ~840k nps recorded for the v1.0-shape search on this
machine the ratio is ≈1.4×, short of the 2× plan target.

## 1-second deadline stress (published as required)

Self-play @500k with the harness per-move deadline tightened from the Arena
default of 5 s to 1 s, 16 pairs, 8 shards saturating all 8 logical CPUs:
**22 of 32 games ended in a timeout forfeit** (9 drawn, 1 won; the −54.7 Elo
figure is meaningless for identical binaries and only reflects which seat
timed out first). Under that contention the slowest shard's p95 move time was
935 ms, so individual moves regularly crossed the artificial 1 s line. Two
context facts bound the risk: (a) uncontended `choose-move` at the same
500k budget measures p95/max of 536 ms (bench above); (b) at the actual 5 s
Arena deadline, the fully contended 500k matches vs v1.0.0 produced **zero
forfeits** with a slowest move of 2,221 ms. No Hard self-cap change is
therefore made. A host that enforced a strict 1 s per-move deadline on a
loaded machine could still see timeouts at the 500k budget; at the 5 s
default there is a ≥2.2× margin even under full CPU contention.

## Honest limitations

- Statistical units are opening pairs, not independent games; CIs use paired
  variance throughout. The 500k confirmation is only 40 pairs (the budget a
  35-pair partial run on the pre-review binary suggested +256.8; the full
  40-pair final figure is +152.4 — small-sample figures at high budgets move
  around).
- A large fraction of self-play games end in the 100-quiet-ply draw
  (e.g. 47/80 @500k), which compresses score differences at high budgets.
- NPS target (2×) was missed; strength gains are qualitative
  (search/evaluation), and per-budget times improved anyway.
- Timings are from one Windows 10 machine under Node 26; Arena-host timing
  on other hardware will differ proportionally.
