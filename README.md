# Jungle — Dou Shou Qi (shared engine: browser + desktop)

Human vs AI Jungle (Dou Shou Qi): one Rust engine plus one web UI, playable
as a static browser game (local or Cloudflare Pages) and — via the Tauri
shell in `desktop/` — as a native desktop app. The legacy Python desktop app
was removed; the Python tree remains as the rules/AI oracle and parity
harness for engine tuning (see `STRENGTH.md`).

## Model & Code Agent Statement

Built with **Muse Spark** via **Muse Code** (CLI) — Meta's agentic coding assistant (`muse` / `tbh`).  
All engine, AI, and GUI source is newly written for this application per the task requirements.

## Shared Codebase: Desktop + Web From One Core

The game logic lives once, in Rust, and ships in two targets with the same
vanilla-JS UI (`ui/`) — no rule logic in JS, identical behavior by
construction:

```
engine/   rules, movegen, search, eval (perft/corpus-locked)
bridge/   sessions + JSON-RPC dispatcher + C ABI (jungle_rpc / alloc / free)
desktop/  Tauri shell (native speed) + host.rs session views, tested anywhere
ui/js/    shared UI: main, renderer, client, wasm/worker transports
public/   built static site (gitignored) — this dir alone goes to Pages
```

```bash
# Rust core (needs RUSTC set where cargo cannot spawn cc; see tools/build_rust.sh)
sh tools/build_rust.sh            # engine + bridge + host tests
# WebAssembly engine (needs RUST_LLD; module is import-gated to env.jungle_now_ms)
sh tools/build_wasm.sh            # -> target/hand/wasm/jungle_engine.wasm
# Static site
sh tools/build_web.sh             # -> public/ (index, js/, wasm)
# JS tests (wasm.test.mjs uses the built module; skips when absent)
node --test tests/js/*.test.mjs
# Python oracle (legacy app + parity harness)
QT_QPA_PLATFORM=offscreen python -m pytest -q
```

The browser app runs the engine in a Web Worker (`ui/js/worker.js`) over
`postMessage`; the main thread only renders. Desktop (`desktop/BUILD.md`)
hosts the same UI over Tauri IPC.

### Web Deploy (Cloudflare Pages, free tier, static only)

Pages project name and URL derive from `model_base_name = muse`
(see `prompt_template.md`): `{model_base_name}-jungle` → project
**muse-jungle**, served at `https://muse-jungle.pages.dev`
(lowercase hyphenated — DNS subdomains cannot contain underscores).

```bash
sh tools/build_wasm.sh && sh tools/build_web.sh
npx wrangler pages deploy public --project-name muse-jungle
```

Then verify the public URL in a browser: engine loads (menu appears),
one full game segment completes, assets return 200. No Functions, no paid
features, no secrets in the repo.

## Quick Start (Windows)

Double-click `packaging\run_web_local.bat` — it serves the built site
(`public/`, same bytes Pages deploys) and opens
**http://localhost:8000/** in your browser. No installer; Blue (bottom)
is you and moves first.

To rebuild the site from the latest code: `sh tools/build_wasm.sh`
(needs `RUSTC`/`RUST_LLD` where cargo cannot spawn toolchains — see the
script header), then `sh tools/build_web.sh`.

### System Requirements
- Windows 10/11, 64-bit, any modern browser (Chrome/Edge/Firefox/Safari)
- Display: board fills its column up to ~112px squares at 1080p; verified
  click mapping at CSS-scaled sizes; 1280×720 to 2560×1440
- Native desktop packaging goes through Tauri — see `desktop/BUILD.md`

## Gameplay

Rules per [Wikipedia — Jungle (board_game)](https://en.wikipedia.org/wiki/Jungle_(board_game)) and board/terrain per [AncientChess PDF](https://veryspecial.us/free-downloads/AncientChess.com-DouShouQi.pdf). See `docs/RULES.md` for the exact interpretations locked for ambiguous cases.

- **Board:** 7×9, dens at centre of first rank, traps around den, two 2×3 rivers centre, single land columns at edges and between rivers.
- **Pieces:** 8 per side — Rat 1, Cat 2, Dog 3, Wolf 4, Leopard 5, Tiger 6, Lion 7, Elephant 8. Stronger captures weaker/equal, with exceptions:
  - Rat → Elephant only from land, not from water.
  - Elephant never captures Rat (except trapped Rat rank 0, which *can* be captured — documented variant).
  - Rat in water invulnerable to land pieces; only Rat in water can capture Rat in water.
  - Piece on opponent's trap rank → 0 (capturable by any).
- **Movement:** 1 orthogonal; only Rat may enter river; own den blocked; entering opponent den wins.
- **River jumps (prompt-clarified):** Lion jumps both horizontally (4 rows N-S) and vertically (3 cols E-W); Tiger jumps only vertically (3 cols E-W). Any rat in the river on the path blocks the jump.

An alternative win is capturing all opponent pieces (no legal moves).

## Controls

- **Menu** — choose AI difficulty (easy/medium/hard), who plays Blue first
  (you, by default), and optional **AI vs AI watch game**.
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
make test                         # == pytest -q
make lint                         # ruff over jungle, tests, tools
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

## Troubleshooting

- **Clicks do nothing:** hard-refresh (Ctrl+F5) to drop a stale cached worker,
  or open `diag.html` next to the game page for a self-test.
- **Engine failed to load:** the menu now says why (usually the wasm file
  missing from `public/js/` — rerun `tools/build_web.sh`).
- **Slow AI on old hardware:** set difficulty to Easy in the menu.

## Project Layout

```
engine/ bridge/ desktop/   shared Rust core + Tauri shell (the game)
ui/     shared vanilla-JS UI + worker/wasm transports
tools/  build_rust.sh build_wasm.sh build_web.sh, match.py ab.py agree.py golden.py
tests/js/  UI, worker-protocol, wasm-contract tests
public/ built site (gitignored; Pages deploys this dir only)
jungle/    rules/AI oracle (engine/, ai/, utils/) + parity tests (no GUI left)
tests/     test_board.py test_rules.py test_perft.py test_golden.py ...
assets/icon/app.ico   app icon (Tauri shell)
docs/RULES.md         locked rules interpretations
```

## Notes

- Own den is impassable; opponent den wins instantly.
- Only Rat enters water.
- Trapped piece rank → 0; leaving trap restores rank.
- The initial placement is rotationally symmetric (180°) matching the inexpensive Jungle set shown on Wikipedia; see `docs/RULES.md` and `jungle/engine/board.py:INITIAL_POSITIONS` for the exact 16 squares.

## License

Source is newly written for this task; third-party packages retain their own licenses.
