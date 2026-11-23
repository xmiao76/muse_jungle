// Headless full matches of the RELEASE component (via jco) against the
// fixture opponent and itself, refereed by conformance/referee.js:
// medium, seed 20261120, 20,000 nodes — the prompt's match settings.
// Skips when artifacts or jco tooling are not built/installed.
import { test } from "node:test";
import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { commit, createGame, legalMoves, toWire } from "../../conformance/referee.js";
import { releaseArtifact } from "../../tools/arena/artifact.mjs";

const REPO = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
const RELEASE = releaseArtifact(REPO).path;
const FIXTURE = join(REPO, "target", "fixture", "jungle-fixture.wasm");
const JCO = join(REPO, "tools", "arena", "node_modules", "@bytecodealliance", "jco-transpile");
const READY = existsSync(RELEASE) && existsSync(FIXTURE) && existsSync(JCO);

let loadComponent = null;
if (READY) {
  ({ loadComponent } = await import("../../tools/arena/load-component.mjs"));
}

function makePane(load, seat, difficulty, seed) {
  let frames = 0;
  const game = load.instantiate((w, h, rgba) => {
    frames++;
    assert.equal(w, 448);
    assert.equal(h, 576);
    assert.equal(rgba.length, 1_032_192);
  });
  game.init({ seat, difficulty, seed });
  return { game, frames: () => frames };
}

/** Play one full game; entrants: {red: load, blue: load}. Returns final snapshot + stats. */
function runMatch(redLoad, blueLoad, label) {
  const seed = 20261120;
  const budget = 20_000;
  const red = makePane(redLoad, "red", "medium", seed);
  const blue = makePane(blueLoad, "blue", "medium", seed);
  let snap = createGame("red");
  const renderBoth = () => {
    const wire = toWire(snap);
    red.game.render(wire, false, 1000);
    blue.game.render(wire, true, 1000);
  };
  renderBoth(); // rev 0
  let maxMs = 0;
  let guard = 0;
  while (snap.status === "playing") {
    assert.ok(++guard < 5000, `${label}: game did not terminate`);
    const pane = snap.toPlay === "red" ? red : blue;
    const legal = legalMoves(snap.board, snap.toPlay);
    assert.ok(legal.length > 0, `${label}: playing snapshot has legal moves`);
    const t0 = Date.now();
    const idx = pane.game.chooseMove(toWire(snap), legal, budget);
    maxMs = Math.max(maxMs, Date.now() - t0);
    assert.ok(
      Number.isInteger(idx) && idx >= 0 && idx < legal.length,
      `${label}: choose-move index ${idx} within 0..${legal.length - 1} (no forfeit)`,
    );
    snap = commit(snap, legal[idx]);
    renderBoth();
  }
  assert.ok(["won", "drawn"].includes(snap.status), `${label}: referee result, got ${snap.status}`);
  assert.ok(
    ["den", "elimination", "immobilization", "repetition", "no-capture"].includes(snap.reason),
    `${label}: reason ${snap.reason}`,
  );
  assert.equal(red.frames(), snap.rev + 1, `${label}: red rendered every revision`);
  assert.equal(blue.frames(), snap.rev + 1, `${label}: blue rendered every revision`);
  assert.ok(maxMs < 5000, `${label}: slowest move ${maxMs}ms < 5s deadline`);
  console.log(`${label}: ${snap.status}/${snap.reason} winner=${snap.winner} plies=${snap.rev} slowest=${maxMs}ms`);
  return snap;
}

test("full matches: release as Red, as Blue, and vs itself", { timeout: 900_000 }, async (t) => {
  if (!READY) {
    t.skip("release/fixture wasm or jco tooling missing (run tools/build_arena.sh + npm install in tools/arena)");
    return;
  }
  const release = await loadComponent(RELEASE, "jungle-muse");
  const fixture = await loadComponent(FIXTURE, "jungle-fixture");
  runMatch(release, fixture, "release(red) vs fixture(blue)");
  runMatch(fixture, release, "fixture(red) vs release(blue)");
  runMatch(release, release, "release vs release");
});

test("fixture opponent always returns index 0 and renders a distinct board", { timeout: 120_000 }, async (t) => {
  if (!READY) {
    t.skip("artifacts/tooling missing");
    return;
  }
  const fixture = await loadComponent(FIXTURE, "jungle-fixture");
  const release = await loadComponent(RELEASE, "jungle-muse");
  const frames = { fixture: [], release: [] };
  const fixt = fixture.instantiate((w, h, rgba) => frames.fixture.push(Uint8Array.from(rgba)));
  const rel = release.instantiate((w, h, rgba) => frames.release.push(Uint8Array.from(rgba)));
  fixt.init({ seat: "red", difficulty: "medium", seed: 1 });
  rel.init({ seat: "red", difficulty: "medium", seed: 1 });
  assert.equal(fixt.info().title, "Fixture Index-0");
  assert.equal(fixt.info().githubUrl, "https://github.com/xmiao76/muse_jungle");
  assert.equal(rel.info().githubUrl, "https://github.com/xmiao76/muse_jungle");
  const g = createGame("red");
  const legal = legalMoves(g.board, "red");
  assert.equal(fixt.chooseMove(toWire(g), legal, 1000), 0);
  fixt.render(toWire(g), false, 1000);
  rel.render(toWire(g), false, 1000);
  assert.equal(frames.fixture[0].length, 1_032_192);
  assert.ok(
    !Buffer.from(frames.fixture[0]).equals(Buffer.from(frames.release[0])),
    "fixture board is distinguishable from the release board",
  );
});
