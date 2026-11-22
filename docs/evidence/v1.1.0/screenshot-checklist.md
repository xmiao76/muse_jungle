# v1.1.0 screenshot checklist

Harness: `node tools/screenshots/screenshots.mjs --browser <path>`, run
against `release/index.html` via `file://` in headless Chrome (Windows),
writing the PNGs and `manifest.json` (with the exact `index.html` SHA-256)
into [`screenshots/`](screenshots/). Arena frames are the exact 448×576
RGBA frames from `release/jungle-muse-1.1.0.wasm`, captured through
`tools/arena/load-component.mjs`. Every shot was reviewed at 100% and at
thumbnail size.

Standalone (release/index.html via file://):
- [x] loading-or-menu-early: status line is truthful ("Ready — pick your game and start" once the engine answers). Start is disabled until then.
- [x] menu (1280×720, 390×844, 720×600): segmented radio controls and a styled AI-vs-AI switch, with no native selects. The identity block wraps at word boundaries on phones, and the GitHub repository link (`https://github.com/xmiao76/muse_jungle`, the same URL `info()` reports) is readable and wraps without overflow.
- [x] arena-download: the filename, full SHA-256 and GitHub URL are readable, and the upload steps are short and don't crowd the menu.
- [x] help: covers the goal, moving, ranks with the rat/elephant exception, river, leaps, traps, den, controls, rank ladder, terrain legend, and keyboard & touch.
- [x] opening: all 16 pieces show their name and rank badge, and dens, traps and river are distinct.
- [x] selection: corner brackets and pale cream quiet-move dots (captures are red rings, so shape differs as well as colour); Undo is disabled when nothing can be undone.
- [x] after-first-exchange: last-move wash on both squares, and the move list reads `Rat g3-g4 Lion a9-b9`.
- [x] game at 360×640 / 768×1024 / 1920×1080: no horizontal scroll, coordinate labels are not clipped, and the board stays portrait with the panel beside it or below it.
- [x] ai-vs-ai: turn chip, move list and cursor stay legible while both sides are AI.
- [x] terminal: result card with emblem, winner, and plain-language reason ("Blue walked into the Red den"); the captured animals are grouped by side.
- [x] error: an engine-load failure states the reason, Start is disabled, and **Retry engine** is offered.

Arena component frames (448×576, exact):
- [x] arena-opening / arena-opening-flipped
- [x] arena-midgame / arena-midgame-flipped
- [x] arena-mid-animation / arena-mid-animation-flipped (the jumping lion is drawn mid-arc)
- [x] arena-terminal / arena-terminal-flipped ("RED WINS · DEN" banner)

Quality bar for every shot: no placeholder or default-looking controls, no
raw wire notation as primary text (wire moves appear only in tooltips), no
ink-on-ink animal details, no clipped labels, no dead canvas margins, and no
obvious misalignment. Animal name and rank must be readable at the smallest
square, and captures must not be conveyed by colour alone (ring vs dot,
trap cross, swim wave).

Fixed during review: the help text called quiet-move markers "green dots"
(they are pale cream), and the phone menu broke words mid-line
(`word-break: break-all` was replaced by `overflow-wrap: anywhere`).

Known, accepted: at 1920×1080 the side panel keeps its fixed compact width
beside the large board; the tiny name labels on the decorative menu parade
pieces are not meant to be read.

Reviewed: Claude Opus 5.5 (Claude Code), 2026-11-21. Final visual sign-off
is the repository owner's — accepted by the owner on 2026-11-22 on the basis
of that review. The set was regenerated the same day for the `github-url`
contract update and the changed menu/arena-download shots were re-reviewed
in DeepSeek Harness.
