# Jungle — Dou Shou Qi (shared engine: browser + desktop + Arena)

Human vs AI Jungle (Dou Shou Qi): one Rust engine plus one web UI, playable
as a static browser game (local or Cloudflare Pages), as a **single
self-contained HTML file**, as a **Jungle Arena WebAssembly entrant**, and —
via the Tauri shell in `desktop/` — as a native desktop app. The legacy
Python desktop app was removed; the Python tree remains as the rules/AI
oracle and parity harness for engine tuning (see `STRENGTH.md`).
The complete brief is [`jungle_prompt.md`](jungle_prompt.md).

## Deliverables (committed in `release/`)

| Output | What you do | What runs |
|---|---|---|
| Standalone web game | Open the hosted site (below), choose difficulty and who moves first (playing Red), and play against the AI. | `ui/` + the Rust engine compiled to a core WebAssembly module in a Web Worker. |
| Local test page, [`release/index.html`](release/index.html) | **Double-click it** (`file://`) — no server, no network, no build — and play the full game. Its **Download Arena .wasm** button saves the exact release component bytes. | One HTML file (347 KiB) with CSS/JS and both Wasm binaries embedded; engine in a Blob-URL worker (main-thread fallback). |
| Arena entrant, [`release/muse-wonder-full-1-0-contributor-deepseek-harness-1.2.0.wasm`](release/muse-wonder-full-1-0-contributor-deepseek-harness-1.2.0.wasm) | Upload this one file on the Jungle Arena's Upload page, wait for every admission stage to pass, then pick **Play in left seat** or **Play in right seat**. | WebAssembly Component Model binary implementing `jungle:arena/competitor@1.0.0` (`wit/jungle.wit`) — strategy, renderer and art inside; imports only `display`. |

The release filename is the slugified identity
(`<model>-<code-agent>[-<model-platform>]-<version>.wasm`, with no segment
for the `official` platform), derived by the build from the one identity
module (`arena/src/identity.rs`).

SHA-256 (also in [`release/SHA256.txt`](release/SHA256.txt)):

```
c4870a6fe5bd80b6243e58a9315516c4477987e4f93a3e991834c5a837b521b9  muse-wonder-full-1-0-contributor-deepseek-harness-1.2.0.wasm
39f6d5f7794f89bf8d854b2b5ca97a8e729f33145608417e1a02cee67fd4154f  index.html
```

Rules identity: `desktop-jungle-v2`, digest
`a457bbc009e975a9eafe5ff1f8fa40ca2548f2a689b121c8c4ed99dd0f3fdc57`
(SHA-256 of [`rules/desktop-jungle-v2.json`](rules/desktop-jungle-v2.json),
gated by `python tools/check_rules_digest.py`).

## Model & Code Agent Statement

Ranked Arena identity for this program line (owner-selected; the component
reports exactly this from `info()`, all from `arena/src/identity.rs`):
model `muse-wonder-full-1.0-contributor`, code agent `DeepSeek Harness`,
model platform `official` (stored in metadata; omitted from the composed
name), title *muse-wonder-full-1.0-contributor · DeepSeek Harness*,
engine 0.3.0, runtime `Rust (wasm32-unknown-unknown) + wit-bindgen`.
Development history: the original game was built with **Muse Spark** via
**Muse Code** (CLI); the 1.0.0 Arena release used
**meta-muse-wonder-full-1.0-contributor** via Claude Code; 1.1.0's engine
strengthening and UI redesign were led by **Claude Opus 5.5** via Claude
Code (UI partly by Muse/DeepSeek models) with measurement and release
finishing by **muse-wonder-full-1.0-contributor** via DeepSeek Harness,
which also implemented the 1.2.0 rules-v2/identity update.
Source repository: <https://github.com/xmiao76/muse_jungle> — also reported
by the component's `info()` as the required `github-url` metadata field and
shown as a link in the game's main menu.
All engine, AI, and GUI source is newly written for this application per the task requirements.

## Shared Codebase: Desktop + Web From One Core

The game logic lives once, in Rust, and ships in two targets with the same
vanilla-JS UI (`ui/`) — no rule logic in JS, identical behavior by
construction:

```
engine/   rules, movegen, search, eval (perft/corpus-locked); node-budget
          deterministic search (rng.rs) for the Arena; host clock behind
          the `host-clock` feature so the component build has none
bridge/   sessions + JSON-RPC dispatcher + C ABI (jungle_rpc / alloc / free)
arena/    Arena component: snapshot adapter + embedded 448x576 RGBA
          software renderer + bitmap font (wit-bindgen guest)
fixture/  conformance-host opponent (same WIT, always legal index 0)
wit/      jungle.wit — the verbatim Arena contract
rules/    desktop-jungle-v2.json — canonical rules profile (digest-gated)
conformance/  independent JS referee + browser host (two panes)
desktop/  Tauri shell (native speed) + host.rs session views, tested anywhere
ui/js/    shared UI: main, renderer, client, wasm/worker transports,
          single-file entry (single-main.js)
public/   built static site (gitignored) — this dir alone goes to Pages
release/  committed artifacts: muse-wonder-full-1-0-contributor-deepseek-harness-1.2.0.wasm, index.html, arena-info.json, SHA256.txt
```

```bash
# One-command release: all tests + both artifacts + admission + hashes
sh tools/build_release.sh         # -> release/ (see Toolchain pins below)
# Individual steps
sh tools/build_rust.sh            # engine + bridge + host tests
sh tools/build_wasm.sh            # core engine -> target/hand/wasm/jungle_engine.wasm
sh tools/build_web.sh             # static site -> public/ (+ Arena download)
sh tools/build_arena.sh           # component + fixture + admission checks
node tools/build_single_html.mjs  # -> release/index.html
sh tools/build_conformance.sh     # -> conformance/gen/ (host assets)
node --test tests/js/*.test.mjs   # JS UI/worker/single-file tests
node --test tests/arena/*.test.mjs  # referee + full-match tests
python -m pytest -q               # Python oracle
```

### Toolchain pins

- Rust `1.94.1` + `wasm32-unknown-unknown` (`rust-toolchain.toml`).
- `wit-bindgen =0.63.0` (arena + fixture `Cargo.toml`, lockfiles committed).
- `wasm-tools 1.263.0` — install the prebuilt binary into `tools/bin/`
  (gitignored): download `wasm-tools-1.263.0-x86_64-windows.zip`
  (SHA-256 `0803df158b4dbea6b029d11f4206c414f432f0447af91542817061e4f0bd912e`)
  or `wasm-tools-1.263.0-x86_64-linux.tar.gz` from
  <https://github.com/bytecodealliance/wasm-tools/releases/tag/v1.263.0>,
  extract, copy `wasm-tools(.exe)` to `tools/bin/`. CI does the same.
- jco: `@bytecodealliance/jco-transpile 0.24.0`, dev-only in `tools/arena/`
  (`npm install` there once; `package-lock.json` committed). Node 22 in CI.
- Verify any release file: `tools/bin/wasm-tools component wit release/muse-wonder-full-1-0-contributor-deepseek-harness-1.2.0.wasm`
  must print exactly one import (`jungle:arena/display@1.0.0`) and one
  export (`jungle:arena/game@1.0.0`); `node tools/check_admission.mjs`
  runs the full Arena admission checklist locally.

The browser app runs the engine in a Web Worker (`ui/js/worker.js`) over
`postMessage`; the main thread only renders. Desktop (`desktop/BUILD.md`)
hosts the same UI over Tauri IPC.

### Web Deploy (Cloudflare Pages, free tier, static only)

Live site: **<https://muse-jungle.pages.dev>** — Pages project
**muse-jungle** (slug derived from the repo name; DNS subdomains cannot
contain underscores). Deploy needs a Cloudflare login on the machine
(`npx wrangler login` once, or `CLOUDFLARE_API_TOKEN`):

```bash
sh tools/build_release.sh         # fresh artifacts + arena-info.json
sh tools/build_wasm.sh && sh tools/build_web.sh
npx wrangler pages deploy public --project-name muse-jungle --branch main
```

Then verify the public URL in a browser: engine loads (menu shows model /
code agent / engine / runtime / rules), one full game segment completes,
**Download Arena .wasm** returns a file whose SHA-256 matches
`release/SHA256.txt`. No Functions, no paid features, no secrets in the repo.

Current production deployment (2026-11-29): `ace0ad23` from commit
`4f474af` (game version 1.2.0), verified as described under Verification.

## Quick Start (any OS, no build)

**Double-click `release/index.html`** — the complete game in one file,
playable from `file://` with no server and no network. Red moves first;
by default you play Red. Its menu shows the Arena file's identity and
SHA-256, and **Download Arena .wasm** saves `muse-wonder-full-1-0-contributor-deepseek-harness-1.2.0.wasm`
byte-identically for upload to the Arena.

Alternatively (Windows), double-click `packaging\run_web_local.bat` — it
serves the built site (`public/`, same bytes Pages deploys) at
**http://localhost:8000/** after `sh tools/build_wasm.sh && sh tools/build_web.sh`.

### Conformance host (independent acceptance path)

```bash
sh tools/build_conformance.sh
python -m http.server 8000
# open http://localhost:8000/conformance/
```

Two panes run the exact release bytes and the fixture opponent in isolated
instances, refereed by `conformance/referee.js`, seat-swappable via the
three match buttons.

### System Requirements
- Windows 10/11, 64-bit, any modern browser (Chrome/Edge/Firefox/Safari)
- Display: board fills its column up to ~112px squares at 1080p; verified
  click mapping at CSS-scaled sizes; 1280×720 to 2560×1440
- Native desktop packaging goes through Tauri — see `desktop/BUILD.md`

## Gameplay

Rules per [Wikipedia — Jungle (board_game)](https://en.wikipedia.org/wiki/Jungle_(board_game)) and board/terrain per [AncientChess PDF](https://veryspecial.us/free-downloads/AncientChess.com-DouShouQi.pdf). See `docs/RULES.md` for the exact interpretations locked for ambiguous cases.

- **Board:** 7×9, dens at centre of first rank, traps around den, two 2×3 rivers centre, single land columns at edges and between rivers.
- **Pieces:** 8 per side — Rat 1, Cat 2, Dog 3, Wolf 4, Leopard 5, Tiger 6, Lion 7, Elephant 8. Stronger captures weaker/equal, with exceptions:
  - An **untrapped** Rat on land captures Elephant; from water it cannot.
  - Elephant never captures an untrapped Rat (a trapped Rat at rank 0 *can* be captured).
  - Rat in water invulnerable to land pieces; only Rat in water can capture Rat in water; a swimming Rat cannot capture ashore.
  - Piece on opponent's trap has effective rank **0** (pre-move): capturable by any piece, and while trapped it cannot capture an untrapped piece (empty-square moves and capturing another trapped piece are fine). Leaving restores rank.
- **Movement:** 1 orthogonal; only Rat may enter river; own den blocked; entering opponent den wins. **Red moves first** (canonical `desktop-jungle-v2`).
- **River jumps:** Lion crosses 2 **or 3** water squares (both short E-W and long N-S jumps); Tiger crosses exactly 2. Any rat in the river on the path blocks the jump.
- **Results, in canonical order:** enemy den reached (`den`) → opponent has no pieces (`elimination`) → opponent has no legal moves (`immobilization`) → the same position (all 63 squares and the side to move) occurs for the third time (`repetition`, draw) → 100 plies without a capture (`no-capture`, draw).

## Controls

- **Menu** — pick AI strength (Easy / Medium / Hard) and who moves first:
  *You play Red, move first* (default) or *AI plays Red; you play Blue*,
  plus an optional **Watch AI vs AI** toggle. The menu shows the composed
  title, model, code agent, model platform, engine version, runtime and
  rules identity, a GitHub repository link, and the
  **Download Arena .wasm** card with the file's SHA-256 and upload steps.
  Start stays disabled until the engine has answered; a failed load shows
  the reason and a **Retry engine** button.
- **Mouse / touch** — tap or click one of your animals: corner brackets
  mark it, pale dots mark quiet moves and red rings mark captures. Tap a
  dot/ring to move; tap the piece again (or right-click) to cancel. Hover
  light appears only with a fine pointer.
- **Keyboard** — Tab to the board, arrow keys move the white cursor,
  Enter/Space selects and moves, Esc cancels or closes a dialog.
  Shortcuts: **U** undo, **F** flip, **M** mute, **H** help.
- **Flip board** rotates the view 180° only; game state, sides and move
  order never change. Coordinates (files a–g, ranks 1–9) stay in the
  unflipped numbering used by the move list.
- **Side panel** — turn chip, piece counts and rank balance, the selected
  animal's details, readable move history (`Rat g3-g4`, `Tiger a4xd4 (Dog)`,
  `den!`; the wire move is in each entry's tooltip), and captured animals
  grouped by side.
- **Undo** (Human vs AI) takes back moves until it is your turn again; it
  is disabled while the AI is thinking and in AI-vs-AI.
- **Result card** shows the winner and the reason (den, no animals left,
  no legal move, the same position three times, or 100 plies without a
  capture) with Rematch / Menu.

### Difficulty (documented weakening rule)

| Level | Standalone (timed) | Arena (node budget) |
|---|---|---|
| Easy | 3 plies, ≤0.4 s | 3 plies, ≤1,500 nodes |
| Medium | 5 plies, ≤0.8 s | 7 plies, ≤20,000 nodes |
| Hard | full strength within a **1 s request ceiling** (950 ms search deadline + 50 ms return reserve) | full strength up to the host budget (self-capped at the 500,000 maximum) |

Only Easy and Medium are weakened, and only by search depth/time/nodes;
Hard is never handicapped.

### AI vs AI
Enable via the menu toggle. AI plays both sides with a short pause between moves. Back to the menu cancels it.

## Developer — Build, Run, Test

```bash
# clone
git clone <repo> && cd muse_mc_jungle

# Python oracle env (rules/AI reference + parity harnesses)
python -m venv .venv
# Windows: .venv\Scripts\activate | WSL/Linux: source .venv/bin/activate
pip install -r requirements-dev.txt  # pytest, pytest-cov, ruff

# Rust core (sandbox: export RUST_BUILD=manual and RUSTC; dev machines: cargo)
sh tools/build_rust.sh            # engine + bridge + host tests
sh tools/build_wasm.sh            # engine module -> target/hand/wasm/
sh tools/build_web.sh             # static site -> public/

# tests
python -m pytest -q               # oracle: rules, AI, parity (no GUI left)
node --test tests/js/*.test.mjs  # UI, worker protocol, wasm contract
node --test tests/arena/*.test.mjs  # referee + release full matches (jco)
make test                         # == pytest -q
make lint                         # ruff over jungle, tests, tools
make release                      # == sh tools/build_release.sh
```

Strength tuning has its own loop and log: baseline Elo block, one
candidate at a time, `tools/ab.py` A/B harness — see the plan's Unit 2 and
`STRENGTH.md`. Record every measurement there, pass or fail.

### Desktop packaging

The legacy PyInstaller pipeline is removed. Native packaging goes through
the Tauri shell — see `desktop/BUILD.md` (Windows build with `tauri-cli`;
WebView2 ships with Windows 10/11).

### DPI / Scaling / Responsive layout

- The board is canvas-vector art scaled by `devicePixelRatio`; the backing
  store matches the displayed size, so it stays crisp and clicks map 1:1.
  The layout reserves the frame band so coordinate labels never clip.
- Wide screens put the side panel beside the board; at ≤820 px it stacks
  below the board, and phones get a board-first layout. Screenshots at
  360×640, 390×844, 720×600, 768×1024, 1280×720 and 1920×1080 are produced
  by `node tools/screenshots/screenshots.mjs --browser <chrome|edge>`.

## Verification (2026-11-23, game version 1.2.0)

- **Admission:** `node tools/check_admission.mjs` — **PASS (57 checks)** on
  the 1.2.0 component (90,305 bytes, SHA-256 above): size,
  component preamble, exact WIT world (`wasm-tools component wit`: only the
  `display` import / `game` export), jco transpile, metadata rules ID/digest
  byte-exact and required `github-url` of the form
  `https://github.com/<owner>/<repo>`, smoke (opening move index at 1,000
  nodes; both orientations present exactly one opaque 448×576 frame),
  determinism across instances and after renders,
  flip-differs/settled-identical, terminal/jump frames.
  Opening timings inside admission: 20k nodes 23 ms, 500k (Hard) 528 ms.
- **Strength:** under the v2 referee the shipped 1.2.0 is statistically
  identical to the previous release (−2.6 Elo [−7.1, +1.9] at 20k over 400
  pairs; −4.3 [−23.6, +14.9] at 500k), and the v2 build scores
  **+277.0 Elo [+257.2, +298.5]** against frozen v1.0.0 at 20k (400 pairs).
  The migration initially regressed at 500k (−34.9) until the pre-v2
  drawish score for a *second* occurrence was restored as a search
  heuristic (the referee terminal remains the exact third occurrence);
  the full investigation is in
  [`docs/evidence/v1.2.0/strength-report.md`](docs/evidence/v1.2.0/strength-report.md).
  The v1.1.0 final suite under v1 rules (+287.3 Elo at 20k and all other
  budgets) is in
  [`docs/evidence/v1.1.0/strength-report.md`](docs/evidence/v1.1.0/strength-report.md);
  raw log for both in [`STRENGTH.md`](STRENGTH.md). Easy < Medium < Hard
  confirmed head-to-head; zero forfeits. Idle-machine timings: component
  p95 23.5 ms @20k and 536 ms @500k (v1.1.0 measurement; node-budget search
  is unchanged in cost model); standalone Hard controls each move to a 1 s
  request ceiling (full 68-ply drawn AI-vs-AI game on the final bytes:
  p95 953 ms, max 955 ms); native bench 1.197M nps (the v1.1 plan's 2× NPS
  target was not met — ≈1.4×).
- **Full matches** (`node --test tests/arena/*.test.mjs`, 8/8 pass,
  independent JS referee): release (Red) beat the fixture by **den in 17
  plies**; release (Blue) beat it by **den in 20 plies**; release vs itself
  was **won by Red by den in 269 plies** — slowest move 30 ms.
- **Tests:** full release run (`tools/build_release.sh`) green on
  2026-11-23: Rust engine/bridge/arena/fixture suites (incl. the 23
  portable rule cases, the 9-row adjudication table with the three
  repetition rows, and opening handshake), **49 JS tests**, **8 arena JS
  tests**, Python oracle suite (58 tests), arena clippy (warnings denied),
  rules-digest gate, theme-parity gate.
- **Single-file page:** headless **Chrome 158** and **Edge 158** (Windows,
  2026-11-23) opened `release/index.html` via `file://`: composed title,
  model/code-agent/platform identity, GitHub repository link and SHA-256
  shown, Blob-worker engine used (transport decision `worker`, no
  main-thread fallback), a real two-click move (Rat g3-g4) played with a
  **Hard** AI reply inside 1 s of the transport request (932 ms Chrome /
  952 ms Edge, with the `deadlineEpochMs` parameter verified), and
  **Download Arena .wasm produced a byte-identical file** under the
  simplified identity-derived filename in both browsers. Firefox and Safari were not
  available in this environment.
- **Desktop shell:** `cargo check --manifest-path desktop/Cargo.toml` does
  **not** pass, for pre-existing reasons unrelated to v1.1: the committed
  `desktop/tauri.conf.json` carries an invalid `devUrl` (`"../ui/index.html"`
  is not a URL), and behind an environment-only config override the Tauri
  glue in `desktop/src/main.rs` has 8 compile errors (lifetimes / function
  types) — the engine, bridge, and `desktop/src/host.rs` logic itself check
  clean (one unused-import warning). The Tauri shell has evidently never
  been compiled; fixing it is tracked separately from this release.
- **Current Arena conformance:** the updated Arena's own browser
  conformance runner (real upload/admission path, Chrome 158, 2026-11-23)
  **passes** on the 1.2.0 component — admission, render-choice stability,
  instance isolation, flip reproducibility, and full matches as Red, as
  Blue, and against itself.
- **Live site (2026-11-29):** <https://muse-jungle.pages.dev> serves
  production deployment `ace0ad23` (commit `4f474af`). All 22 deployed
  files are byte-identical to the local `public/` build, and both `.wasm`
  files are served as `application/wasm`. In headless **Chrome 158** and
  **Edge 158**, the live page loaded the engine in its Web Worker and showed
  the 1.2.0 identity (`muse-wonder-full-1.0-contributor · DeepSeek Harness`,
  `Platform official`, engine 0.3.0, rules `desktop-jungle-v2`) and the
  GitHub link. It played a human move with a Hard reply inside 1 s (951 ms
  in both), and **Download Arena .wasm** saved a file byte-identical to
  `release/` (SHA-256 `c4870a6f…`). Screenshot:
  [`docs/evidence/v1.2.0/live-muse-jungle-pages-dev.png`](docs/evidence/v1.2.0/live-muse-jungle-pages-dev.png).
- **Live Arena upload:** not yet retried for 1.2.0. The 2026-11-21 attempt
  found `https://jungle-leaderboard.pages.dev/arena/upload/` is not yet a
  separate route on the public site (it returned the leaderboard homepage;
  the sitemap listed only `/`). Per the brief, the local admission suite +
  conformance host above are the acceptance path until the Arena upload
  page is live; the file is ready to upload as-is.

## Troubleshooting

- **Clicks do nothing:** hard-refresh (Ctrl+F5) to drop a stale cached worker.
- **Engine failed to load:** the menu now says why (usually the wasm file
  missing from `public/js/` — rerun `tools/build_web.sh`).
- **Slow AI on old hardware:** set difficulty to Easy in the menu.

## Project Layout

```
engine/ bridge/ desktop/   shared Rust core + Tauri shell (the game)
arena/ fixture/             Arena component + conformance fixture opponent
wit/ rules/                 WIT contract + canonical rules profile (digest-gated)
ui/     shared vanilla-JS UI + worker/wasm transports + single-file entry
conformance/  JS referee + browser host (gen/ is built, gitignored)
tools/  build_release.sh build_arena.sh build_wasm.sh build_web.sh
        build_single_html.mjs build_conformance.mjs check_admission.mjs
        check_rules_digest.py, tools/arena/ (jco, pinned), strength harnesses
tests/js/  UI, worker-protocol, wasm-contract, single-file tests
tests/arena/  referee conformance + full-match tests
release/  COMMITTED artifacts: jungle-muse-<ver>.wasm, index.html, arena-info.json, SHA256.txt
public/ built site (gitignored; Pages deploys this dir only)
jungle/    rules/AI oracle (engine/, ai/, utils/) + parity tests (no GUI left)
tests/     test_board.py test_rules.py test_perft.py test_golden.py ...
assets/icon/app.ico   app icon (Tauri shell)
docs/RULES.md         locked rules interpretations
jungle_prompt.md      the complete brief for this build
```

## Notes

- Own den is impassable; opponent den wins instantly.
- Only Rat enters water.
- Trapped piece rank → 0; leaving trap restores rank.
- The initial placement is rotationally symmetric (180°) matching the inexpensive Jungle set shown on Wikipedia; see `docs/RULES.md` and `jungle/engine/board.py:INITIAL_POSITIONS` for the exact 16 squares.

## License

Source is newly written for this task; third-party packages retain their own licenses.
