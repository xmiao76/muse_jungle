// Time `choose-move` of Arena components on a fixed position set.
//   node tools/arena/bench-component.mjs [--budget N] [--positions N] a.wasm [b.wasm ...]
// Positions: every 10th of the paired openings in tests/golden/openings.txt
// replayed from the canonical start (4/6/8-ply prefixes), plus a few plies
// of a deterministic self-play continuation with the first component, so
// opening and early-middlegame shapes are both covered. Reports per
// component: mean / p50 / p95 / max milliseconds per call at the budget.
// The component reports no node count, so "budget / mean time" is an upper
// bound on nodes per second (equal when every search exhausts its budget).
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { loadComponent, ROOT } from "./load-component.mjs";
import { commit, createGame, legalMoves, toWire } from "../../conformance/referee.js";

const args = process.argv.slice(2);
let budget = 20_000;
let count = 40;
const files = [];
for (let i = 0; i < args.length; i++) {
  if (args[i] === "--budget") budget = Number(args[++i]);
  else if (args[i] === "--positions") count = Number(args[++i]);
  else files.push(resolve(ROOT, args[i]));
}
if (!files.length) throw new Error("usage: bench-component.mjs [--budget N] [--positions N] a.wasm [b.wasm ...]");

const openings = readFileSync(resolve(ROOT, "tests/golden/openings.txt"), "utf8")
  .split(/\r?\n/)
  .filter((l) => l.trim() && !l.startsWith("#"))
  .map((l) => l.trim().split(/\s+/).map((p) => {
    const [src, dst] = p.split("-").map(Number);
    return { src, dst };
  }));

const loads = [];
for (const [i, f] of files.entries()) loads.push(await loadComponent(f, `bench${i}`));
const driver = loads[0].instantiate(() => {});
driver.init({ seat: "red", difficulty: "hard", seed: 1 });

const positions = [];
for (let i = 0; positions.length < count && i < openings.length; i += 10) {
  let snap = createGame("red");
  for (const m of openings[i]) snap = commit(snap, m);
  const extra = (i / 10) % 12;
  for (let k = 0; k < extra && snap.status === "playing"; k++) {
    const legal = legalMoves(snap.board, snap.toPlay);
    snap = commit(snap, legal[driver.chooseMove(toWire(snap), legal, 2000)]);
  }
  if (snap.status === "playing") positions.push(snap);
}

const pct = (xs, q) => xs[Math.min(xs.length - 1, Math.floor(xs.length * q))];
for (const [i, load] of loads.entries()) {
  const times = [];
  for (const snap of positions) {
    const game = load.instantiate(() => {});
    game.init({ seat: snap.toPlay, difficulty: "hard", seed: 7 });
    const legal = legalMoves(snap.board, snap.toPlay);
    const t0 = performance.now();
    game.chooseMove(toWire(snap), legal, budget);
    times.push(performance.now() - t0);
  }
  times.sort((a, b) => a - b);
  const mean = times.reduce((a, b) => a + b, 0) / times.length;
  console.log(
    `${files[i].split(/[\\/]/).pop()} sha=${load.sha256.slice(0, 12)} budget=${budget} positions=${times.length} ` +
    `mean=${mean.toFixed(1)}ms p50=${pct(times, 0.5).toFixed(1)}ms p95=${pct(times, 0.95).toFixed(1)}ms ` +
    `max=${times[times.length - 1].toFixed(1)}ms nps<=${Math.round(budget / (mean / 1000))}`,
  );
}
