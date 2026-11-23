# v1.2.0 screenshot checklist

Harness: `node tools/screenshots/screenshots.mjs --browser <path>`, run
against `release/index.html` via `file://` in headless Chrome (Windows),
writing the PNGs and `manifest.json` (with the exact `index.html` SHA-256)
into [`screenshots/`](screenshots/). Arena frames are the exact 448×576
RGBA frames from
`release/muse-wonder-full-1-0-contributor-deepseek-harness-1.2.0.wasm`,
captured through `tools/arena/load-component.mjs`. The changed menu,
Arena-download, phone-menu, help, and first-exchange shots were reviewed
at 100%; the remaining shots were regenerated from the same deterministic
states as the v1.1.0 reviewed set.

Standalone (release/index.html via file://):
- [x] loading-or-menu-early: status line is truthful ("Ready — pick your game and start" once the engine answers). Start is disabled until then.
- [x] menu (1280×720, 390×844, 720×600): segmented radio controls and a styled AI-vs-AI switch, with no native selects. The composed identity title, model/code-agent/platform line, engine 0.3.0, rules-v2 identity, and GitHub repository link wrap at word boundaries without overflow, including on phones.
- [x] arena-download: the identity-derived filename, full SHA-256 and GitHub URL are readable, and the upload steps are short and don't crowd the menu.
- [x] help: covers the goal including both draws (100 plies without a capture and the same position for the third time), moving, ranks with the rat/elephant exception, river, leaps, traps, den, controls, rank ladder, terrain legend, and keyboard & touch.
- [x] opening: all 16 pieces show their name and rank badge, and dens, traps and river are distinct.
- [x] selection: corner brackets and pale cream quiet-move dots (captures are red rings, so shape differs as well as colour); Undo is disabled when nothing can be undone.
- [x] after-first-exchange: last-move wash on both squares, and the move list reads `Rat g3-g4 Lion a9-b9`.
- [x] game at 360×640 / 768×1024 / 1920×1080: no horizontal scroll, coordinate labels are not clipped, and the board stays portrait with the panel beside it or below it.
- [x] ai-vs-ai: turn chip, move list and cursor stay legible while both sides are AI.
- [x] terminal: result card with emblem, winner, and plain-language reason; the captured animals are grouped by side.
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

Known, accepted: at 1920×1080 the side panel keeps its fixed compact width
beside the large board; the tiny name labels on the decorative menu parade
pieces are not meant to be read. On the 390×844 menu the GitHub link sits
below the fold and is reached by scrolling, as before.

Reviewed in DeepSeek Harness, 2026-11-23, for the identity/rules-v2
changes, and regenerated/re-reviewed the same day for the simplified
title/filename (no `Jungle` prefix; no `official` segment). Final visual
sign-off for this changed set remains the repository owner's.
