# Jungle — Dou Shou Qi (Windows Desktop)

Human vs AI Jungle (Dou Shou Qi) board game — polished Windows desktop app with GUI and built-in AI.

## Model & Code Agent Statement

Built with **Muse Spark** via **Muse Code** (CLI) — Meta's agentic coding assistant (`muse` / `tbh`).  
All engine, AI, and GUI source is newly written for this application per the task requirements.

## Quick Start (Windows)

Double-click `release/Jungle.exe` — no Python required, no installer.

If SmartScreen warns "Windows protected your PC", click **More info → Run anyway** (unsigned build).

### System Requirements
- Windows 10/11, 64-bit
- 2 GB RAM, ~90 MB disk for the unpacked one-file exe (first launch slower while unpacking to temp)
- Display: tested at 100%, 125%, 150%, 200% scaling; 1280×720 to 2560×1440; 16:9, 16:10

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

- **New Game…** — dialog to choose **Human first** or **AI first**, AI difficulty (easy/medium/hard), and optional **AI vs AI demo**.
- **Flip Board** — rotates the visual board 180° for display only; does not change game state, side to move, or move history. Composes correctly with the first-player chooser.
- **Board interaction:**
  - Click your piece → gold highlight + green dots for legal moves (red ring for captures, tiny jump arrow for lion/tiger jumps).
  - Click a dot/ring to move. Right-click or clicking the same piece again cancels selection.
  - Last move highlighted in gold; hover shows subtle light.
- **Status bar:** shows whose turn (Human / AI), piece counts, and thinking indicator.
- **Win/Loss banner** + dialog on game end; **New Game** to restart.

### AI vs AI
Enable in New Game dialog or via the checkbox. AI plays both sides with a short pause between moves. You can stop it with **New Game** or by toggling the checkbox off. The board remains responsive.

## Developer — Build, Run, Test

```bash
# clone
git clone <repo> && cd muse_mc_jungle

# env (Windows: .venv\Scripts\activate, WSL/Linux: source .venv/bin/activate)
python -m venv .venv
# Windows
.venv\Scripts\activate
# WSL/Linux
source .venv/bin/activate

pip install -r requirements.txt
pip install -r requirements-dev.txt  # pytest, pytest-qt, pyinstaller, ruff, pillow

# run dev (needs Python + PySide6)
python -m jungle
# or
make run

# tests
pytest -q                                 # engine + AI (headless)
QT_QPA_PLATFORM=offscreen pytest -v       # including GUI logic
pytest --cov=jungle --cov-report=term-missing

# lint
ruff check jungle tests

# smoke (AI vs AI 20 plies, no GUI)
python -m jungle --smoke
```

### Packaging (Windows .exe)

The release exe must be built **on Windows** (or `windows-latest` CI). Building on Linux/WSL produces a Linux ELF, not a Windows PE.

**On Windows (PowerShell or CMD):**

```powershell
.venv\Scripts\activate
pip install -r requirements.txt -r requirements-dev.txt
pyinstaller packaging/jungle.spec --noconfirm
copy dist\Jungle.exe release\Jungle.exe
copy README.md release\README.md
# test the packaged exe (no Python needed)
.\release\Jungle.exe --smoke   # headless AI check, exits 0 on success
.\release\Jungle.exe           # GUI smoke
```

**On WSL/Linux (for smoke only):**

```bash
source .venv/bin/activate
pyinstaller packaging/jungle.spec --noconfirm  # produces dist/Jungle (ELF)
# smoke via python, not exe
python -m jungle --smoke
```

A `release/` folder with `Jungle.exe` + `README.md` is the deliverable. The exe is `windowed` (no console), ~50–90 MB for the one-file bundle.

### DPI / Scaling / Resizing

- Qt High-DPI is enabled (`PassThrough` rounding). Pieces and board are drawn vectorially and scale with `devicePixelRatioF`; the board keeps a 7:9 aspect and centers with padding.
- Tested at 100%, 125%, 150%, 200% on Windows and at 1280×720, 1920×1080, 2560×1440. If text looks small at high DPI, increase Windows Display Scale rather than just resizing the window.

## Troubleshooting

- **Launch fails / missing VCRUNTIME140.dll:** Install Microsoft Visual C++ Redistributable.
- **Antivirus flag:** One-file exe unpacks to temp; some AVs flag it. Allow-list `Jungle.exe` or use the onedir build (`pyinstaller --onedir`) if provided.
- **Slow AI on old hardware:** Set difficulty to Easy (depth 2, 0.5 s) in New Game dialog.
- **Board looks clipped after resize:** Drag to minimum 720×600; the board enforces a minimum size and scroll is not needed — resize larger.

## Project Layout

```
jungle/
  engine/  board.py pieces.py move.py rules.py game.py
  ai/      evaluator.py search.py ai_player.py
  gui/     main_window.py board_widget.py assets.py theme.py
  utils/   coords.py
  app.py  __main__.py  config.py
tests/    test_board.py test_rules.py test_river_jump.py ...
packaging/jungle.spec
assets/icon/app.ico
docs/RULES.md
release/  Jungle.exe  README.md
```

## Notes

- Own den is impassable; opponent den wins instantly.
- Only Rat enters water.
- Trapped piece rank → 0; leaving trap restores rank.
- The initial placement is rotationally symmetric (180°) matching the inexpensive Jungle set shown on Wikipedia; see `docs/RULES.md` and `jungle/engine/board.py:INITIAL_POSITIONS` for the exact 16 squares.

## License

Source is newly written for this task; third-party libraries (PySide6, pip packages) retain their own licenses.
