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
| Local test page, [`release/index.html`](release/index.html) | **Double-click it** (`file://`) — no server, no network, no build — and play the full game. Its **Download Arena .wasm** button saves the exact release component bytes. | One HTML file (322 KiB) with CSS/JS and both Wasm binaries embedded; engine in a Blob-URL worker (main-thread fallback). |
| Arena entrant, [`release/jungle-muse-1.0.0.wasm`](release/jungle-muse-1.0.0.wasm) | Upload this one file on the Jungle Arena's Upload page, wait for every admission stage to pass, then pick **Play in left seat** or **Play in right seat**. | WebAssembly Component Model binary implementing `jungle:arena/competitor@1.0.0` (`wit/jungle.wit`) — strategy, renderer and art inside; imports only `display`. |

SHA-256 (also in [`release/SHA256.txt`](release/SHA256.txt)):

```
df6805aee70d3c6028ec82589ad1827307c01b1bed9accbea53b627a23af1b94  jungle-muse-1.0.0.wasm
6547db8173cd4926e961aa7a289e23500fcfefb02a0036aa05330cdfcfaa684f  index.html
```

Rules identity: `desktop-jungle-v1`, digest
`a0936f1eee833dd11107ed581dc7c5c2f72f0612d9fc7055c93a1d2fbb0c3d63`
(SHA-256 of [`rules/desktop-jungle-v1.json`](rules/desktop-jungle-v1.json),
gated by `python tools/check_rules_digest.py`).

## Model & Code Agent Statement

Original game built with **Muse Spark** via **Muse Code** (CLI). The
Arena release (game version 1.0.0) was built with
**meta-muse-wonder-full-1.0-contributor** via **Claude Code** — the same
identity the component reports from `info()` (title *Muse Jungle*,
engine 0.1.0, runtime `Rust (wasm32-unknown-unknown) + wit-bindgen`).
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
rules/    desktop-jungle-v1.json — canonical rules profile (digest-gated)
conformance/  independent JS referee + browser host (two panes)
desktop/  Tauri shell (native speed) + host.rs session views, tested anywhere
ui/js/    shared UI: main, renderer, client, wasm/worker transports,
          single-file entry (single-main.js)
public/   built static site (gitignored) — this dir alone goes to Pages
release/  committed artifacts: jungle-muse-1.0.0.wasm, index.html, arena-info.json, SHA256.txt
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
- Verify any release file: `tools/bin/wasm-tools component wit release/jungle-muse-1.0.0.wasm`
  must print exactly one import (`jungle:arena/display@1.0.0`) and one
  export (`jungle:arena/game@1.0.0`); `node tools/check_admission.mjs`
  runs the full Arena admission checklist locally.

The browser app runs the engine in a Web Worker (`ui/js/worker.js`) over
`postMessage`; the main thread only renders. Desktop (`desktop/BUILD.md`)
hosts the same UI over Tauri IPC.

### Web Deploy (Cloudflare Pages, free tier, static only)

Pages project **muse-jungle**, served at `https://muse-jungle.pages.dev`
(slug derived from the repo name; DNS subdomains cannot contain
underscores). Deploy needs a Cloudflare login on the machine
(`npx wrangler login` once, or `CLOUDFLARE_API_TOKEN`):

```bash
sh tools/build_release.sh         # fresh artifacts + arena-info.json
sh tools/build_wasm.sh && sh tools/build_web.sh
npx wrangler pages deploy public --project-name muse-jungle
```

Then verify the public URL in a browser: engine loads (menu shows model /
code agent / engine / runtime / rules), one full game segment completes,
**Download Arena .wasm** returns a file whose SHA-256 matches
`release/SHA256.txt`. No Functions, no paid features, no secrets in the repo.
(2026-11-21: no Cloudflare credentials were present in the build
environment, so the live site still serves the previous build; the commands
above are the verified redeploy path — `public/` was browser-verified
locally instead, see Verification.)

## Quick Start (any OS, no build)

**Double-click `release/index.html`** — the complete game in one file,
playable from `file://` with no server and no network. Red moves first;
by default you play Red. Its menu shows the Arena file's identity and
SHA-256, and **Download Arena .wasm** saves `jungle-muse-1.0.0.wasm`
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
- **Movement:** 1 orthogonal; only Rat may enter river; own den blocked; entering opponent den wins. **Red moves first** (canonical `desktop-jungle-v1`).
- **River jumps:** Lion crosses 2 **or 3** water squares (both short E-W and long N-S jumps); Tiger crosses exactly 2. Any rat in the river on the path blocks the jump.
- **Results, in canonical order:** enemy den reached (`den`) → opponent has no pieces (`elimination`) → opponent has no legal moves (`immobilization`) → 100 plies without a capture (`no-capture`, draw).

## Controls

- **Menu** — choose AI difficulty (easy/medium/hard), who moves first
  playing Red (you, by default; or the AI, giving you Blue), and optional
  **AI vs AI watch game**. The menu shows model, code agent, engine
  version, runtime and rules identity, plus **Download Arena .wasm** with
  the file's SHA-256 and upload instructions.
- **Flip Board** — rotates the visual board 180° for display only; does not change game state, side to move, or move history.
- **Board interaction:**
  - Click your piece → corner brackets + dots for quiet moves (red-ringed captures).
  - Click a dot/ring to move. Right-click or clicking the same piece again cancels selection.
  - Last move highlighted in gold; hover shows subtle light.
- **Side panel:** shows whose turn (with a color chip), piece counts, move list, captured tray, and thinking indicator.
- **End dialog** on game end; **Rematch** to restart.

### AI vs AI
Enable via the menu checkbox. AI plays both sides with a short pause between moves. Back to the menu cancels it.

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

### DPI / Scaling / Resizing

- The board is canvas-vector art scaled by `devicePixelRatio`; the backing
  store matches the displayed size, so it stays crisp and clicks map 1:1.
- Tested at 1280×720, 1920×1080, 2560×1440. If pieces look small, widen the
  window — the board fills its column.

## Verification (2026-11-21, game version 1.0.0)

- **Admission:** `node tools/check_admission.mjs` — **PASS (52 checks)** on
  `release/jungle-muse-1.0.0.wasm` (85,947 bytes): size, component
  preamble, exact WIT world (`wasm-tools component wit`: only the `display`
  import / `game` export), jco transpile, metadata rules ID/digest
  byte-exact, smoke (opening move index at 1,000 nodes; both orientations
  present exactly one opaque 448×576 frame), determinism across instances
  and after renders, flip-differs/settled-identical, terminal/jump frames.
  Node timings from the opening: 20k nodes ≈ 34 ms, 500k (Hard) ≈ 0.65 s.
- **Full matches** (`node --test tests/arena/*.test.mjs`, medium, seed
  20261120, 20,000 nodes, independent JS referee): release (Red) beat the
  fixture by **den in 51 plies**; release (Blue) beat it by **den in 40
  plies**; release vs itself **drew (no-capture) at 100 plies** — no
  forfeits, every revision rendered by both panes, slowest move 41 ms.
- **Single-file page:** headless **Chrome** and **Edge** (Windows) opened
  `release/index.html` via `file://`: menu metadata + SHA-256 shown,
  Blob-worker engine used (no main-thread fallback), a real two-click move
  (6,6→5,6) played with an AI reply, flip exercised, and **Download Arena
  .wasm produced a byte-identical file** (hash above). Firefox and Safari
  were not available in the build environment. The hosted build (`public/`
  served locally) passed the same Chrome drive, including the download.
- **Conformance host:** Chrome at `http://localhost:8000/conformance/` ran
  Release (Red) vs Fixture (Blue) to the same 51-ply den win with both
  panes rendering and no page errors.
- **Tests:** full release run (`tools/build_release.sh`) is green: Rust
  engine/bridge/arena/fixture suites (incl. the 23 portable rule cases,
  adjudication table and opening handshake against both engines), 37 JS
  tests, 7 arena JS tests, rules-digest gate; Python oracle suite green
  separately.
- **Live Arena upload:** attempted 2026-11-21 — `https://jungle-leaderboard.pages.dev/arena/upload/`
  is not yet a separate route on the public site (it returns the
  leaderboard homepage; the sitemap lists only `/`). Per the brief, the
  local admission suite + conformance host above are the acceptance path
  until the Arena upload page is live; the file is ready to upload as-is.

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
