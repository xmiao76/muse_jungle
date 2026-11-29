# Handoff: Muse Jungle v1.1.0 ("beautiful UI + strongest engine")

> **Pickup outcome (2026-11-22, DeepSeek Harness): §5 steps 1–6 completed.**
> Final suite on `b4bd7758` passed all strength gates (+287.3 Elo @20k; see
> `STRENGTH.md` rows 17–20 and `docs/evidence/v1.1.0/strength-report.md`).
> Owner then directed a metadata-only rebuild (combined `info()`
> attribution): shipped wasm SHA-256 `135c09c7…`, proven identical play vs
> `b4bd7758` (260 pairs, rows 21/21b), admission/tests/browser smoke
> re-passed. Committed as `123273f` and tagged `v1.1.0` (not pushed; two
> commits ahead of origin). The user's `prompt_template.md` deletion remains
> unstaged, and this file remains untracked. §5 step 7 (Cloudflare deploy +
> Arena upload) was **skipped at the owner's direction**. Desktop
> `cargo check` (§5 step 5) still fails on pre-existing issues only: invalid
> `devUrl` in `desktop/tauri.conf.json` and 8 compile errors in
> `desktop/src/main.rs` (`host.rs`/engine/bridge check clean) — see the
> README Verification section. Claude background session `03b8f8d6` finished
> its work and was left idle.
>
> **Requirement update (2026-11-22, later, uncommitted):** WIT metadata
> gained the required `github-url` field and standalone Hard is capped at a
> one-second shell-request ceiling, per the updated brief. Rebuilt wasm
> `b3df0798…` (same game version 1.1.0 at the owner's direction; the git tag
> was not moved) plays identically to `135c09c7…` (260 pairs, STRENGTH rows
> 22/22b), passes the 55-check admission and the current Arena's browser
> conformance runner, and Hard measured p95 952 ms / max 955 ms over a full
> 188-ply AI-vs-AI game. See the strength-report addendum.
>
> **Rules-v2 update (2026-11-23, uncommitted):** identity is now one module
> (`arena/src/identity.rs`: muse-wonder-full-1.0-contributor · DeepSeek
> Harness · official, composed title, slugified filename), WIT gained
> `model-platform`, and `desktop-jungle-v2` adds the threefold-repetition
> draw across Rust/JS/Python plus count-aware search. Game version 1.2.0 /
> engine 0.3.0; shipped wasm `9abcbd5e…` (90,213 bytes) under the
> identity-derived filename. It measures statistically identical to
> `b3df0798` under the v2 referee (−2.6 Elo @20k, −4.3 @500k) after
> restoring the second-occurrence drawish search heuristic; see
> `docs/evidence/v1.2.0/strength-report.md`. No commit/tag/push/upload was
> made for this update.
>
> **Naming simplification (2026-11-23, later, uncommitted):** title/filename
> dropped the `Jungle` prefix and the `official` segment (metadata still
> stores `model-platform: official`): title
> `muse-wonder-full-1.0-contributor · DeepSeek Harness`, file
> `muse-wonder-full-1-0-contributor-deepseek-harness-1.2.0.wasm`
> (`c4870a6f…`, 90,305 bytes), proven identical play vs `9abcbd5e` over
> 260 paired games (STRENGTH rows 30/30b); admission, current Arena
> conformance, Chrome/Edge smoke, and screenshots re-passed.
>
> **Cloudflare deploy (2026-11-29):** `public/` from commit `4f474af` was
> deployed to Pages project `muse-jungle` as production deployment
> `ace0ad23`, replacing the stale `40a0a81` build. Verified at
> https://muse-jungle.pages.dev: 22/22 files byte-identical, wasm MIME
> correct, and the Chrome/Edge live smoke passes (engine worker, identity,
> Hard reply ≤1 s, byte-identical Arena download). The public Arena upload
> was not performed.

Snapshot: 2026-11-21 23:45 PST. Repo `C:\GitHub\muse_jungle`, branch `main`,
everything below is **uncommitted** on top of `22d69d8` (tag `v1.0.0`).

## 1. What was asked

- User request: "enhance game according to `jungle_prompt.md`: 1) make the
  whole UI beautiful, 2) make the engine play as strongly as possible".
- User decisions: lush storybook jungle art; classical search + automated
  tuning (no NN); standalone Hard ≈1–2 s/move; responsive + touch now.
- Approved plan (source of truth for scope/gates):
  `C:\Users\qiyu0\.claude\plans\dazzling-sparking-muffin.md`.
- Brief: `jungle_prompt.md` (acceptance criteria lines ~129, 276–288).

## 2. Hard rules (do not break)

- Do **not** commit/stage the user's deletion of `prompt_template.md`
  (curate-stage around it; never restore it either).
- Never change rules: perft, `tests/golden/corpus.txt`, 23 conformance
  cases, `rules/desktop-jungle-v1.json` + digest, `gen_moves` scan order,
  `wit/jungle.wit`.
- Arena component: deterministic, no clock, imports only `display`, never
  panics/returns illegal moves, nodes ≤ budget, `render` pure.
- `evaluate(b, Top) == -evaluate(b, Bottom)` exactly (test-gated).
- Commit only per the plan's final step; commit messages end with
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. Conventional
  commit format (`feat: …`). Treat the user's email as private.
- User hook: coding tasks may be delegated to `muse:muse-delegate` with
  `--model muse-wonder-full-1.0-contributor --effort xhigh`, but Muse's
  Windows sandbox **cannot execute commands** — the orchestrating agent must
  build/test/measure itself.
- Editing `tools/arena/ab-run.sh` while it runs breaks the running copy
  (sh reads scripts incrementally) — never edit it during a run.

## 3. Current state — done

### Engine (all measured with paired, colour-swapped A/B; log in `STRENGTH.md`)

Kept (in order): E1 repetition/100-quiet-ply context, E2 speed (incremental
Zobrist, MoveList, fixed tables, MovePicker), E3 interior PVS, E4a
ply-adjusted terminal scores, **E7a** true BFS route distance in eval
(+13.7 [+2.7, +24.8], 1,000 pairs), **E4b** den-threat quiescence + exact
win-in-1 (+142.1 [+115.4, +170.4]), **E7b** partial-iteration root move
(+56.1 [+32.3, +80.4]), **T1a** Texel-tuned `eval::Params` (+76.8 [+48.6,
+106.0]).

Rejected and code removed: E5a contempt (−9.6), E5b LMR (−18.3), E6 den
extension (−9.6), E5c reverse futility (−14.8), T2 second Texel round
(+6.1 [−23.8, +36.1], degenerate weights), E4c uncapped qsearch (−0.9,
no-op), E3b aspiration ±100 (−4.3). Stop rule reached → engine frozen.

Measured on the pre-review release binary `fe508afa…` vs frozen v1.0.0
(`target/baselines/jungle-muse-1.0.0.wasm`, sha `df6805ae…`):

| budget | pairs | Elo [95% CI] |
|---|---|---|
| null (same binary) 5k | 50 | exactly 50.0% |
| 20k | 400 | **+286.5 [+265.3, +309.5]**, 0 forfeits |
| 1k | 200 | +470.4 [+420.9, +536.7] |
| 5k | 200 | +421.3 [+375.6, +480.2] |
| 100k | 35 (partial, run stopped) | +256.8 [+193.5, +339.1] |

### Code review + security review (done) → fixes applied after the runs above

- `engine/src/order.rs`: TT/previous-best move scored `i32::MAX` (history
  is unbounded; E7b relies on previous best being searched first).
- `engine/src/search.rs`: threatened-with-no-tactics qsearch score is now
  `-WIN + ply + 2`; `since_capture.saturating_add(1)`; repetition context
  trimmed to the quiet tail (`since_capture + 1` hashes); unit test
  `search::tests::quiescence_scores_an_unanswerable_den_threat_two_plies_deep`.
- `engine/src/eval.rs`: removed unreachable `den_guard_enemy_trap`
  (`Params::LEN` = 31).
- `arena/src/lib.rs`: oversized history keeps the newest 4096 moves.
- Tooling input validation: `ab-run.sh`, `ab-match.mjs` (also records
  `lastTrap`), `ab-merge.mjs` (key incl. seed/deadline/openings),
  `load-component.mjs` (cache-name check), `generate_openings.mjs`,
  `screenshots.mjs` (refuses an already-open DevTools port), `tune.rs`.
- New tests: `engine/tests/search.rs` (TT-first vs huge history; hostile
  `SearchContext` incl. `u32::MAX`), `engine/tests/tactics.rs`
  (`horizon_den_threat_outweighs_a_free_capture`), eval Params symmetry.
- Deferred LOW items (documented, not fixed): CDP fixed port 9333 rather
  than port 0/pipe; jco cache key excludes jco version; tuner float sums
  depend on thread count; self-play labels games cut at 400 plies as 0.5.

### Release build (current, includes review fixes)

`sh tools/build_release.sh` → **PASS**: `release/jungle-muse-1.1.0.wasm`
83,401 bytes, sha256 `b4bd7758dbb34c12b15884232db1e2b036388bfcfd9414cfd903003fbc7f7bac`,
ADMISSION PASS (52 checks); `release/index.html` 328 KB, sha256
`0da70c7fcc772655e0deef5ab721e523e8db4c93785a462046074c07dddb166f`;
all Rust suites, JS 46/46, arena JS 7/7, rules digest, theme parity green.
Versions: arena 1.1.0, engine 0.2.0 (bridge + desktop now report
`jungle_engine::VERSION` as engine version). Metadata model/code-agent kept
as v1.0: `meta-muse-wonder-full-1.0-contributor` / `Claude Code` — **confirm
with the user before tagging** (v1.1 engine work was done by Claude Opus
5.5 in Claude Code; UI partly by Muse).

### UI

Storybook redesign done (theme tokens `ui/js/theme.js` ↔ `ui/css/style.css`
↔ `arena/src/theme.rs`, parity-gated), responsive layout (`FRAME_RATIO`),
pointer/touch/keyboard, notation (`ui/js/notation.js`), dialogs, Arena
renderer parity with jump arc. Final screenshots (23) from the current
release are in `docs/evidence/v1.1.0/screenshots/` (+ `manifest.json`);
`docs/evidence/v1.1.0/screenshot-checklist.md` is filled in and reviewed
(owner sign-off pending). README Controls / Difficulty / Responsive sections
are updated.

## 4. Review-fix no-regression check (completed)

Review-fix release `b4bd7758` vs pre-review release `fe508afa`:

| budget | pairs | result |
|---|---|---|
| 20k | 200 | 50.0%, **all 200 pairs split exactly 1–1** |
| 100k | 60 | 50.0%, **all 60 pairs split exactly 1–1** |

The two binaries played identical games in all 520 test games, so the
fixes cost nothing in these positions. The pre-review numbers in §3 very
likely carry over, but this does not prove identical play everywhere (500k
budgets, rare threatened-qsearch lines). The clean path is still to re-run
the final suite on `b4bd7758` (§5 step 1). This row is logged in `STRENGTH.md`.

## 5. Remaining work (in order)

1. **Final measurement suite on the exact release binary** (≈1.5 h on 8
   CPUs). Script: `target/final_runs.sh` (gitignored; content below). It
   writes `target/final-runs.out`.

   ```sh
   #!/bin/sh
   cd /c/GitHub/muse_jungle
   REL=$(ls release/jungle-muse-*.wasm | head -1)
   BASE=target/baselines/jungle-muse-1.0.0.wasm
   run() { sh tools/arena/ab-run.sh "$BASE" "$REL" "$1" "$2" "$3" 8 hard "${4:-0}" > /dev/null 2>&1
           echo "== $1 @ $3"; node tools/arena/ab-merge.mjs target/ab/"$1"-"$3"-*.json; }
   sh tools/arena/ab-run.sh "$REL" "$REL" null-rel 50 5000 8 > /dev/null 2>&1
   echo "== null test @ 5000"; node tools/arena/ab-merge.mjs target/ab/null-rel-5000-*.json
   run final-vs-v100 400 20000
   run reg-vs-v100 200 1000
   run reg-vs-v100 200 5000
   run reg-vs-v100 100 100000
   run reg-vs-v100 40 500000
   for pair in "easy medium" "medium hard"; do set -- $pair
     AB_ARGS="--base-difficulty $1 --chal-difficulty $2" sh tools/arena/ab-run.sh "$REL" "$REL" "order-$1-$2" 100 100000 8 > /dev/null 2>&1
     echo "== order $1 (base) vs $2 (cand) @ 100k"; node tools/arena/ab-merge.mjs target/ab/order-"$1"-"$2"-100000-*.json; done
   AB_ARGS="--deadline-ms 1000" sh tools/arena/ab-run.sh "$REL" "$REL" stress-1s 16 500000 8 > /dev/null 2>&1
   echo "== 1s-deadline stress @ 500k"; node tools/arena/ab-merge.mjs target/ab/stress-1s-500000-*.json
   echo ALL-DONE
   ```
   Old shard JSONs with the same labels from the pre-review binary exist in
   `target/ab/`; `ab-run.sh` deletes only the exact shard files it rewrites,
   and `ab-merge` refuses mixed hashes — delete `target/ab/{null-rel,final-vs-v100,reg-vs-v100,order-*,stress-1s}-*` first.
   To stop a run: kill the `sh` running the script **and** its
   `node … ab-match.mjs` children (Stop-Process by command line).
   Gates (plan): ≥ +25 Elo with CI excluding 0 at 20k (target +50);
   CI lower bound > −20 at 1k/5k/100k/500k; Easy < Medium < Hard.

2. **Timing on an idle machine** (nothing else running):
   - `node tools/arena/bench-component.mjs --budget 20000 --positions 40 target/baselines/jungle-muse-1.0.0.wasm release/jungle-muse-1.1.0.wasm`
     and the same with `--budget 500000 --positions 20` (plan: p95 at 500k ≤ 2.5 s).
   - `node tools/bench_standalone.mjs hard 40` (and `easy`, `medium`);
     earlier smoke: Hard p50/p95 ≈ 1.80 s (hard deadline 1.8 s, soft 1.2 s).
   - Native: `CORPUS_PATH=$PWD/tests/golden/corpus.txt cargo run --release --manifest-path engine/Cargo.toml --example bench_search 100000`.
   - NPS: plan target 2× v1.0 is **not met** (≈1.1–1.3×); report honestly.
3. **Docs** (numbers from steps 1–2):
   - `STRENGTH.md`: append fix-vs-prerev row + final suite rows (table under
     "v1.1 engine programme — measured runs").
   - `docs/evidence/v1.1.0/strength-report.md`: **rewrite** (current text is
     a stale draft saying "measurement incomplete"); include every
     kept/rejected candidate, final paired results, timings, machine
     (Windows 10, 8 logical CPUs, Node 26), baseline commit/hash.
   - `README.md`: deliverables table (1.0.0 → 1.1.0 filenames, sizes,
     "322 KiB" → current), SHA-256 block (= `release/SHA256.txt`),
     "Model & Code Agent Statement" (v1.1 line), "Verification" section →
     v1.1.0 facts, line ~91/127/256 references to `jungle-muse-1.0.0.wasm`.
4. **Browser smoke** of `release/index.html` via `file://` in Chrome and
   Edge: engine loads (worker, not fallback), a full move + AI reply,
   **Download Arena .wasm** is byte-identical to `release/jungle-muse-1.1.0.wasm`.
   Record Firefox/Safari as unavailable if so.
5. **Desktop**: `desktop/src/host.rs` changed (engine version constant) but
   was **not compiled** (Tauri deps not built here). Try
   `cargo check --manifest-path desktop/Cargo.toml`; report if impossible.
6. **Final review + commit/tag** (plan Phase 6): re-run
   `sh tools/build_release.sh` if anything changed; curate-stage everything
   except `prompt_template.md`; also decide whether to commit
   `docs/evidence/v1.1.0/screenshots/` (~3.9 MB) and this `HANDOFF.md`
   (probably not); commit `feat: v1.1.0 storybook UI and stronger engine`
   with the Co-Authored-By line; tag `v1.1.0`. Do not push without asking.
7. **Outward-facing (ask the user first)**: Cloudflare Pages deploy
   (`build_wasm.sh` + `build_web.sh` + wrangler; needs their login) and the
   Arena upload retry.

## 6. Useful facts and tools

- Candidate build: `cargo build --release --target wasm32-unknown-unknown --manifest-path arena/Cargo.toml && tools/bin/wasm-tools.exe component new arena/target/wasm32-unknown-unknown/release/jungle_arena.wasm -o target/candidates/<name>.wasm`.
- A/B: `sh tools/arena/ab-run.sh <base> <cand> <label> [pairs] [budget] [shards] [difficulty] [first-pair]`
  (extra flags via `AB_ARGS`), merge with `node tools/arena/ab-merge.mjs target/ab/<label>-<budget>-*.json`.
  Openings: `tests/golden/openings.txt` (1,000 lines, prefix-stable;
  `node tools/generate_openings.mjs 1000`). Keep rule: paired CI lower bound > 0.
- Engine tests need `CORPUS_PATH=$PWD/tests/golden/corpus.txt`; while a
  `selfplay_positions`/`tune` exe runs, use `cargo test --lib --tests`.
- Tuning: `cargo run --release --manifest-path engine/Cargo.toml --example selfplay_positions -- out.txt 4000 4000 8`
  then `--example tune -- out.txt 40 8 [positional]`; weights go into
  `DEFAULT_PARAMS` (helper `target/set_params.py "[…31 ints…]"`).
- Screenshots: `node tools/screenshots/screenshots.mjs --browser "C:/Program Files/Google/Chrome/Application/chrome.exe" --out docs/evidence/v1.1.0/screenshots`.
- Saved binaries: `target/candidates/` (incl. `rel-pre-review-fe508afa.wasm`,
  `rel-b4bd7758.wasm`, every tested candidate); baseline in `target/baselines/`.
- New files this release (untracked): `engine/src/{distance,order,tables}.rs`,
  `engine/tests/tactics.rs`, `engine/examples/{bench_search,selfplay_positions,tune}.rs`,
  `tools/arena/{ab-match.mjs,ab-merge.mjs,ab-run.sh,bench-component.mjs}`,
  `tools/{bench_standalone,check_theme_parity,generate_openings}.mjs`,
  `tools/screenshots/`, `ui/js/{theme,notation}.js`, `arena/src/theme.rs`,
  `tests/golden/openings.txt`, `tests/js/notation.test.mjs`, `docs/evidence/`,
  `desktop/Cargo.lock`.
