# Prompt Template: Jungle (Dou Shou Qi) — Dual-Target Edition (Desktop + Web, Single Codebase)

## Variables (set before use — defaults are for this project)

- `model_base_name = muse`

Derived values (do not set separately): Pages project name
`{model_base_name}-jungle` (e.g. `muse-jungle`); site URL
`https://{model_base_name}-jungle.pages.dev` (e.g. `https://muse-jungle.pages.dev`).

> Copying this template to another project: change `model_base_name` above and
> delete this note; everything else follows.

Act as a senior software architect and technical lead.

Create a step-by-step development plan for a Jungle board game application with a GUI and built-in AI so a human can play against the computer on a visual board — built from a **single shared codebase that runs in both targets**:

1. **Local desktop app** (Windows `.exe`): the primary development, run, and test target. The game must be fully playable and verifiable locally first.
2. **Web browser game** (static site on **Cloudflare Pages free tier**): the same engine and the same UI code, deployed later to a public URL with zero hosting fees.

The desktop-first workflow is mandatory: every feature and every engine change must run and pass locally as the desktop app before it is accepted for web deployment.

## Engine language selection (for maximum playing strength)

No implementation language is prescribed. Select the engine/AI language and the UI approach that make the chess engine play **as strongly as possible** while meeting every other requirement in this prompt (single codebase for both targets, responsive play, static web deployment, packagable desktop app). Justify the choice with measurements, not assumptions:

- The engine must be a **single shared core** with thin per-target bridges, compiling to **native desktop speed** and to a **browser-runnable artifact** (e.g. WebAssembly) so the identical logic ships in both targets.
- Compare serious candidate languages/approaches on identical bench positions at a fixed budget: search depth reached, nodes/sec, head-to-head Elo with confidence intervals, shipped payload size, and startup time. Record passes and failures in a strength log (e.g. `STRENGTH.md`).
- Reject any option that cannot keep the UI responsive under the per-difficulty budgets below, or that forces rule logic to be duplicated in the UI layer.
- Choose one rendering approach (e.g. Canvas vs DOM/SVG) and one desktop shell (e.g. an embedded webview hosting the same UI assets byte-for-byte) with justification. The desktop backend must call the engine at native speed; the UI code must be unchanged between targets.
- The web runtime must run AI search **off the UI thread** (e.g. a dedicated Worker owning the authoritative position, communicating with the main thread via messages) so the page never freezes while the AI thinks. Pin all toolchain versions and document them.

Use the standard Jungle / Dou Shou Qi rules from this page as the main game specification and reference:
https://en.wikipedia.org/wiki/Jungle_(board_game)

If the board layout, terrain layout, or initial piece positions are unclear from the wiki page, also refer to:
https://veryspecial.us/free-downloads/AncientChess.com-DouShouQi.pdf

Do not restate the full rules in detail unless needed. Instead, refer to the source materials above, lock one clear standard interpretation for every ambiguous rule in `docs/RULES.md`, and keep the implementation consistent. The authoritative rule interpretation is whatever the shared engine implements — desktop and web must behave identically by construction, never by parallel reimplementation.

## Architecture requirements

- **No server-side compute.** The deployed web artifact is a static site: markup, styles, UI code, built engine artifacts, and image/audio assets. All game logic and AI search run on the player's machine in both targets.
- Recommended split (adjust with justification if a better structure exists):
  - Shared UI (both targets): board rendering, input handling, animations, audio, menus, game-state display, coordinate mapping (board↔pixel, including flipped mode).
  - Desktop: a backend/shell owns the authoritative position natively and serves the shared UI assets locally.
  - Web: a dedicated worker hosting the built engine owns the authoritative position; the main thread communicates via messages.
- **One rules implementation.** There is exactly one source of truth for the rules (the shared engine core). **No rule logic in the UI layer** — the UI never reimplements rules, so rules cannot drift between targets.
- Reuse existing piece/tile art and sound assets from the repository if present, unless regenerated art is justified.

## Requirements

- Phase 1 must deliver a working **desktop** app where a human can play against the AI; the web deployment comes only after the desktop app is playable, stable, and tested.
- The engine must be responsive and suitable for smooth local play in both targets. Use bounded search (e.g. time- or node-limited iterative deepening) with per-difficulty budgets; re-budget web difficulties for browser speed (slower than native) without changing desktop behavior.
- Three difficulty levels (Easy / Medium / Hard) and human-vs-AI plus AI-vs-AI (watch/demo) modes.
- Support choosing who moves first before a game starts, including human first or AI first. (Blue always opens; the option decides who controls Blue.)
- Web: show a clear loading screen with progress while the engine initializes; the game must be interactive immediately after initialization completes.
- Web: the site must work when served from any static host path (no absolute-path assumptions).
- All source code for the engine, AI, and UI must be newly written for this application.
- The app must be easy to build, run, test, and package locally.
- Testing must be integrated throughout development; automated tests must be created and maintained; bugs found in testing or gameplay must be fixed and regression-tested until stable.
- The final application must complete full Jungle games correctly in **both** targets.

## Rule clarification (lock in docs/RULES.md, implement once in the shared core)

- Past documents or implementations may disagree on river jumps (e.g. which of lion/tiger jump horizontally vs vertically, and over how many squares). Do not inherit any single source blindly: implement one explicit interpretation in the shared core, document it in `docs/RULES.md`, and hold desktop and web to it with shared perft counts and a golden move corpus.
- The locked interpretation must cover at minimum: lion/tiger river-jump directions and distances, rat-blocking of jumps (either colour on any water square along the path), rat/water boundary and capture rules, the Rat-vs-Elephant exception, trap rank-zeroing scope (defence-only vs fully disarmed), the own-den restriction, both win conditions (den entry, capturing all enemy pieces), stalemate (no legal move loses), and the no-capture draw rule (ply limit).

## UI requirements

- The final UI must be polished and attractive, not just functional — suitable for both a desktop release and a public web demo.
- The board should visually show river, trap, den, land, and other terrain clearly.
- Each piece should look like its animal, not just a letter or plain marker, and each piece must also display the animal's short English name (e.g. "Rat", "Lion") in a small font readable on both sides' colors at any board size and following the piece during move animations.
- The main menu must display the engine version and runtime info.
- The main menu must include a "How to play" section with simple but complete guidance for a brand-new player: the two win conditions, how to select and move pieces with the UI's input model and move/capture indicators, the full rank order and the Rat-vs-Elephant exception, river/swimming rules, lion and tiger river jumps (including rat-blocking), trap behavior, the own-den restriction, the stalemate loss and the no-capture draw rule, and the in-game controls (undo, board flip, mute).
- Include good usability details: piece selection highlights, legal move indicators, capture feedback, move animations, turn display, move history panel, captured-piece list, undo, and win/loss messaging.
- Support flipping the board upside down as a view option. This must only change the visual mapping of squares to pixels (and pointer coordinates back to squares). It must not change game state, must not swap sides internally, and must not change whose turn it is. It must compose correctly with the first-player chooser.
- Support a clear UI option to choose whether the human player or the AI moves first; it must work correctly together with the board-flip option.
- Sound effects for move / capture / win with a mute toggle (browsers require a user gesture before audio — handle this gracefully).
- Responsive layout: excellent on desktop window sizes; usable on tablet/mobile touch input (two-click select-then-move) is a stretch goal, not Phase 1.
- Desktop: the window must render well across different Windows screen resolutions, window sizes, DPI scaling settings, and common display aspect ratios — no clipped controls, distorted board graphics, overlapping UI elements, or unreadable text.
- Avoid placeholder-style visuals in the final release except optionally in debug mode.

## Testing requirements

- Engine tests in the chosen language: rules, move generation, frozen perft counts, golden rules corpus (legal moves, terminal status, winner over thousands of positions — regenerable byte-for-byte), evaluation symmetry, and the bridge protocol.
- UI unit tests for the coordinate mapping (board↔pixel, including flipped mode) and the worker/backend message protocol.
- A smoke test plus bench against the real built browser engine artifact to catch target-specific breakage and track nodes/sec.
- A desktop smoke test: headless AI-vs-AI plies with no GUI (e.g. `--smoke`), plus GUI-logic tests where the framework allows.
- At least one end-to-end browser test (e.g. Playwright) that loads the bundle, waits for engine init, plays a scripted sequence against the AI, and asserts a valid game progression/terminal state.
- Engine strength work must be measured, not assumed: gate every search/evaluation change behind a parameter flag, run bench plus A/B matches (SPRT or fixed-game matches with Elo confidence intervals), and record passes and failures in a strength log. Prefer node-limited matches for determinism; price pure speedups with bench nodes/sec.
- CI should cover at minimum: engine tests and lint, desktop build/smoke, and web (build, UI tests, engine smoke, E2E).

## Desktop release requirements

- Produce a packaged Windows `.exe` in a release folder.
- The release folder must also include README.txt or README.md with launch, gameplay, controls, and notes.
- The packaged `.exe` must be tested after packaging, not only during development (headless smoke plus GUI launch at several DPI/scaling settings). If packaging defects are found, fix, rebuild, and retest until the packaged executable passes.
- Save this prompt in the codebase and state its path.

## Web deployment requirements

- Deploy to **Cloudflare Pages free tier** as a static site (no Functions, no paid features). Only the static site directory (e.g. `public/`, including built engine artifacts) is deployed — nothing outside it.
- Name the Pages project `{model_base_name}-jungle` (lowercase, hyphenated — DNS subdomains cannot contain underscores), served at `https://{model_base_name}-jungle.pages.dev`. Document this naming derivation in the README.
- Provide the exact local build + deploy workflow: local dev server command, production build command (including the engine build step — leaving it out ships a site with no engine), and deployment via either Cloudflare Pages git integration or `wrangler pages deploy`.
- Verify the deployed site after each deployment, not only the local build: load the public URL in a browser, complete at least one game segment (full game where practical), and confirm the engine and assets load correctly.
- The repository must include a `README.md` with: live demo URL, how to run locally (desktop + web dev server), how to deploy, gameplay/controls notes, and an architecture overview (shared engine core + shared UI, native desktop backend vs browser worker).

## Please provide

- recommended tech stack and justification (engine language, UI approach, desktop shell, browser runtime — with measured strength evidence)
- architecture and module breakdown (shared core vs bridges vs shared UI; desktop backend vs web worker; message protocol)
- engine plan (single source of truth, board representation, search features, evaluation tuning)
- phased roadmap (desktop playable first, web deployment after — with gates between them)
- test plan for each phase
- automated testing strategy (engine tests, perft, golden corpus, UI unit tests, engine smoke/bench, desktop smoke, browser E2E)
- AI/engine performance plan for both targets (search budgets per difficulty, worker/backend lifecycle, first-load experience on web)
- local build, run, and test workflow (desktop and web dev servers)
- bug-fix and regression-test workflow
- desktop packaging plan and release validation plan (including DPI/scaling matrix)
- Cloudflare Pages deployment plan and post-deploy validation plan
- expected repository contents and release folder contents
- suggested README.txt or README.md contents
- where this prompt file should be stored
- completion criteria

Completion is only achieved when the game is playable and stable as a local desktop app AND in the browser from the same codebase, completes full games correctly in both, passes required automated tests, includes a tested packaged `.exe` in the release folder, is deployed and verified on a public Cloudflare Pages URL, includes README in the codebase, includes this prompt file in the codebase, and renders correctly across different Windows resolutions and DPI/display scaling settings.
