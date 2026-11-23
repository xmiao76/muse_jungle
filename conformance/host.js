// Browser conformance host: instantiates the jco-transpiled release and
// fixture components (conformance/gen/), supplies display.present to side
// canvases, and referees full matches with referee.js. Each seat is a
// fresh isolated instance per match. See index.html for how to run it.
import { instantiate as instantiateRelease } from "./gen/jungle-muse/jungle-muse.js";
import { instantiate as instantiateFixture } from "./gen/jungle-fixture/jungle-fixture.js";
import { commit, createGame, forfeit, legalMoves, opposite, toWire } from "./referee.js";

const SEED = 20261120;
const BUDGET = 20_000;
const MOVE_DEADLINE_MS = 5000;
const el = (id) => document.getElementById(id);
const logEl = el("log");
function log(msg) {
  logEl.textContent += `${msg}\n`;
  logEl.scrollTop = logEl.scrollHeight;
}
function setStatus(msg) {
  el("status").firstChild.textContent = `${msg} `;
}
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

const ENTRANTS = {
  release: { title: "Release", instantiate: instantiateRelease },
  fixture: { title: "Fixture", instantiate: instantiateFixture },
};

function makePane(canvas) {
  const ctx = canvas.getContext("2d");
  return {
    game: null,
    bad: false,
    present(w, h, rgba) {
      if (w !== 448 || h !== 576 || rgba.length !== 1_032_192) {
        this.bad = true;
        log(`BAD FRAME ${w}x${h} ${rgba.length} bytes`);
        return;
      }
      ctx.putImageData(new ImageData(new Uint8ClampedArray(rgba), 448, 576), 0, 0);
    },
  };
}

async function instantiateEntrant(entrant, pane) {
  const display = { present: (w, h, rgba) => pane.present(w, h, rgba) };
  const root = await entrant.instantiate(undefined, {
    "jungle:arena/display@1.0.0": display,
    "jungle:arena/display": display,
  });
  return root["jungle:arena/game@1.0.0"] || root.game;
}

async function freshInstance(entrant, pane, seat) {
  const game = await instantiateEntrant(entrant, pane);
  game.init({ seat, difficulty: "medium", seed: SEED });
  return game;
}

let runToken = 0;
let lastSnapshot = null;
let lastGames = null; // { red, blue } for flip re-renders

function renderBoth(snapshot, games, progress) {
  const wire = toWire(snapshot);
  for (const [game, flipped] of [
    [games.red, el("flip-left").checked],
    [games.blue, el("flip-right").checked],
  ]) {
    try {
      game.render(wire, flipped, progress);
    } catch (e) {
      log(`render error: ${e && e.message || e} (pane marked; resync by restarting)`);
    }
  }
}

async function runMatch(redKey, blueKey) {
  const token = ++runToken;
  el("btn-stop").disabled = false;
  const redPane = makePane(el("board-left"));
  const bluePane = makePane(el("board-right"));
  el("cap-left").textContent = `Red seat — ${ENTRANTS[redKey].title}`;
  el("cap-right").textContent = `Blue seat — ${ENTRANTS[blueKey].title}`;
  const red = await freshInstance(ENTRANTS[redKey], redPane, "red");
  const blue = await freshInstance(ENTRANTS[blueKey], bluePane, "blue");
  const games = { red, blue };
  lastGames = games;
  let snap = createGame("red");
  lastSnapshot = snap;
  log(`--- match: ${ENTRANTS[redKey].title}(red) vs ${ENTRANTS[blueKey].title}(blue), seed ${SEED}, ${BUDGET} nodes`);
  renderBoth(snap, games, 1000);
  const speed = el("speed").value;
  const steps = speed === "fast" ? [1000] : [250, 500, 750, 1000];
  const pause = speed === "slow" ? 260 : speed === "normal" ? 90 : 0;
  while (snap.status === "playing" && token === runToken) {
    const game = snap.toPlay === "red" ? red : blue;
    const legal = legalMoves(snap.board, snap.toPlay);
    let idx;
    const t0 = performance.now();
    try {
      idx = game.chooseMove(toWire(snap), legal, BUDGET);
    } catch (e) {
      log(`${snap.toPlay} trapped in choose-move: ${e && e.message || e} — forfeit`);
      snap = forfeit(snap, snap.toPlay, "trap");
      break;
    }
    const ms = performance.now() - t0;
    if (ms > MOVE_DEADLINE_MS) {
      log(`${snap.toPlay} exceeded ${MOVE_DEADLINE_MS}ms (${ms.toFixed(0)}ms) — timeout forfeit`);
      snap = forfeit(snap, snap.toPlay, "timeout");
      break;
    }
    if (!Number.isInteger(idx) || idx < 0 || idx >= legal.length) {
      log(`${snap.toPlay} returned out-of-range index ${idx} — invalid-move forfeit`);
      snap = forfeit(snap, snap.toPlay, "invalid-move");
      break;
    }
    const mv = legal[idx];
    snap = commit(snap, mv);
    lastSnapshot = snap;
    setStatus(`Rev ${snap.rev}: ${opposite(snap.toPlay)} played ${mv.src}→${mv.dst} (${ms.toFixed(0)}ms)`);
    for (const p of steps) {
      if (token !== runToken) break;
      renderBoth(snap, games, p);
      if (pause) await sleep(pause);
    }
    if (speed === "fast") await sleep(0); // keep the page responsive
  }
  if (token !== runToken) return;
  lastSnapshot = snap;
  renderBoth(snap, games, 1000);
  const result = snap.status === "drawn"
    ? `Draw (${snap.reason}) after ${snap.rev} plies`
    : `${snap.winner} wins (${snap.reason}, ${snap.status}) after ${snap.rev} plies`;
  setStatus(`Result: ${result}.`);
  log(`RESULT: ${result} | panes bad: red=${redPane.bad} blue=${bluePane.bad}`);
  el("btn-stop").disabled = true;
}

for (const [id, r, b] of [["btn-rf", "release", "fixture"], ["btn-fr", "fixture", "release"], ["btn-rr", "release", "release"]]) {
  el(id).addEventListener("click", () => {
    runMatch(r, b).catch((e) => log(`host error: ${e && e.stack || e}`));
  });
}
el("btn-stop").addEventListener("click", () => {
  runToken++;
  el("btn-stop").disabled = true;
  setStatus("Stopped.");
});
for (const id of ["flip-left", "flip-right"]) {
  el(id).addEventListener("change", () => {
    if (lastSnapshot && lastGames) renderBoth(lastSnapshot, lastGames, 1000);
  });
}

// Show the release metadata up front from a dedicated info-only instance:
// info() is called before any init, like admission. This instance is not a
// seat and is never registered for flip re-renders.
try {
  const pane = makePane(el("board-left"));
  const game = await instantiateEntrant(ENTRANTS.release, pane);
  const info = game.info();
  el("meta").textContent =
    `${info.title} ${info.gameVersion} · model ${info.model} · code agent ${info.codeAgent}` +
    (info.modelPlatform ? ` · platform ${info.modelPlatform}` : "") +
    ` · GitHub ${info.githubUrl} · engine ${info.engineVersion} · ${info.runtime} · ` +
    `rules ${info.rulesId} ${info.rulesDigest.slice(0, 12)}…`;
  game.render(toWire(createGame("red")), false, 1000);
} catch (e) {
  el("meta").textContent = `failed to load (run tools/build_conformance.sh): ${e && e.message || e}`;
}
