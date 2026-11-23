// Paired component-vs-component A/B matches, refereed independently by
// conformance/referee.js. Every opening is played twice with colours
// swapped; pair score is the statistical unit. Example:
//   node tools/arena/ab-match.mjs --base target/baselines/jungle-muse-1.0.0.wasm \
//     --chal release/jungle-muse-wonder-full-1-0-contributor-deepseek-harness-official-1.2.0.wasm --pairs 200 --budget 5000
// Shard with --start-pair/--pairs and merge pairScores from --json outputs.
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { loadComponent } from "./load-component.mjs";
import { releaseArtifact, ROOT } from "./artifact.mjs";
import { commit, createGame, forfeit, legalMoves, toWire } from "../../conformance/referee.js";

function parseArgs(argv) {
  const out = {
    base: null,
    chal: releaseArtifact().path,
    pairs: 200,
    startPair: 0,
    budget: 20_000,
    seed: 20261121,
    difficulty: "hard",
    baseDifficulty: null,
    chalDifficulty: null,
    deadlineMs: 5000,
    maxPlies: 3000,
    openings: resolve(ROOT, "tests/golden/openings.txt"),
    json: null,
    render: false,
    progressEvery: 10,
  };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    const value = () => {
      if (i + 1 >= argv.length) throw new Error(`missing value for ${a}`);
      return argv[++i];
    };
    if (a === "--base") out.base = resolve(ROOT, value());
    else if (a === "--chal" || a === "--candidate") out.chal = resolve(ROOT, value());
    else if (a === "--pairs") out.pairs = Number(value());
    else if (a === "--start-pair") out.startPair = Number(value());
    else if (a === "--budget") out.budget = Number(value());
    else if (a === "--seed") out.seed = Number(value()) >>> 0;
    else if (a === "--difficulty") out.difficulty = value();
    else if (a === "--base-difficulty") out.baseDifficulty = value();
    else if (a === "--chal-difficulty") out.chalDifficulty = value();
    else if (a === "--deadline-ms") out.deadlineMs = Number(value());
    else if (a === "--max-plies") out.maxPlies = Number(value());
    else if (a === "--openings") out.openings = resolve(ROOT, value());
    else if (a === "--json") out.json = resolve(ROOT, value());
    else if (a === "--render") out.render = true;
    else if (a === "--progress-every") out.progressEvery = Number(value());
    else if (a === "--help" || a === "-h") {
      console.log("Usage: node tools/arena/ab-match.mjs --base OLD.wasm [--chal NEW.wasm] [--pairs N] [--budget N] [--json out.json]");
      process.exit(0);
    } else throw new Error(`unknown argument ${a}`);
  }
  if (!out.base) throw new Error("--base is required");
  // Per-seat difficulty lets the same harness demonstrate Easy < Medium < Hard.
  out.baseDifficulty ??= out.difficulty;
  out.chalDifficulty ??= out.difficulty;
  for (const d of [out.baseDifficulty, out.chalDifficulty]) {
    if (!["easy", "medium", "hard"].includes(d)) throw new Error(`bad difficulty ${d}`);
  }
  for (const p of [out.base, out.chal, out.openings]) {
    if (!existsSync(p)) throw new Error(`missing ${p}`);
  }
  if (!Number.isInteger(out.pairs) || out.pairs <= 0) throw new Error("--pairs must be positive");
  for (const [flag, v] of [["--start-pair", out.startPair], ["--budget", out.budget], ["--max-plies", out.maxPlies]]) {
    if (!Number.isInteger(v) || v < 0) throw new Error(`${flag} must be a non-negative integer`);
  }
  if (!(out.deadlineMs > 0)) throw new Error("--deadline-ms must be positive");
  return out;
}

function loadOpenings(path) {
  return readFileSync(path, "utf8")
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter((line) => line && !line.startsWith("#"))
    .map((line) => line.split(/\s+/).map((pair) => {
      const [src, dst] = pair.split("-").map(Number);
      if (!Number.isInteger(src) || !Number.isInteger(dst)) throw new Error(`bad opening move ${pair}`);
      return { src, dst };
    }));
}

function replayOpening(opening) {
  let snap = createGame("red");
  for (const move of opening) snap = commit(snap, move);
  return snap;
}

function makeGame(load, seat, difficulty, opts, renderStats) {
  const game = load.instantiate((w, h, rgba) => {
    renderStats.frames++;
    if (w !== 448 || h !== 576 || rgba.length !== 1_032_192) {
      throw new Error(`bad frame ${w}x${h}/${rgba.length}`);
    }
  });
  game.init({ seat, difficulty, seed: opts.seedForGame });
  return game;
}

function playGame({ redLoad, blueLoad, redDifficulty, blueDifficulty, opening, opts, stats }) {
  let snap = replayOpening(opening);
  const red = makeGame(redLoad, "red", redDifficulty, opts, stats);
  const blue = makeGame(blueLoad, "blue", blueDifficulty, opts, stats);
  const render = () => {
    if (!opts.render) return;
    const wire = toWire(snap);
    red.render(wire, false, 1000);
    blue.render(wire, true, 1000);
  };
  render();
  let guard = 0;
  while (snap.status === "playing") {
    if (++guard > opts.maxPlies) {
      snap = { ...snap, status: "drawn", winner: null, reason: "harness-cap" };
      break;
    }
    const game = snap.toPlay === "red" ? red : blue;
    const legal = legalMoves(snap.board, snap.toPlay);
    const started = performance.now();
    let idx;
    try {
      idx = game.chooseMove(toWire(snap), legal, opts.budget);
    } catch (err) {
      stats.lastTrap = String(err && err.message ? err.message : err).slice(0, 200);
      snap = forfeit(snap, snap.toPlay, "trap");
      stats.forfeits[snap.reason] = (stats.forfeits[snap.reason] || 0) + 1;
      break;
    }
    const elapsed = performance.now() - started;
    stats.slowestMs = Math.max(stats.slowestMs, elapsed);
    stats.moveMs.push(elapsed);
    if (elapsed > opts.deadlineMs) {
      snap = forfeit(snap, snap.toPlay, "timeout");
      stats.forfeits.timeout = (stats.forfeits.timeout || 0) + 1;
      break;
    }
    if (!Number.isInteger(idx) || idx < 0 || idx >= legal.length) {
      snap = forfeit(snap, snap.toPlay, "invalid-move");
      stats.forfeits["invalid-move"] = (stats.forfeits["invalid-move"] || 0) + 1;
      break;
    }
    snap = commit(snap, legal[idx]);
    render();
  }
  return snap;
}

function candidateScore(finalSnap, candidateSeat) {
  if (finalSnap.status === "drawn") return 0.5;
  return finalSnap.winner === candidateSeat ? 1 : 0;
}

function eloFromP(p) {
  const clipped = Math.min(0.999, Math.max(0.001, p));
  return -400 * Math.log10(1 / clipped - 1);
}

function summarize(pairScores) {
  const pairMeans = pairScores.map((x) => x / 2);
  const games = pairScores.length * 2;
  const points = pairScores.reduce((a, b) => a + b, 0);
  const p = points / games;
  const mean = pairMeans.reduce((a, b) => a + b, 0) / pairMeans.length;
  const variance = pairMeans.length > 1
    ? pairMeans.reduce((a, b) => a + (b - mean) ** 2, 0) / (pairMeans.length - 1)
    : 0;
  const se = Math.sqrt(variance / pairMeans.length);
  const loP = Math.max(0.001, p - 1.96 * se);
  const hiP = Math.min(0.999, p + 1.96 * se);
  const pentanomial = { "0": 0, "0.5": 0, "1": 0, "1.5": 0, "2": 0 };
  for (const x of pairScores) pentanomial[String(x)]++;
  return {
    pairs: pairScores.length,
    games,
    points,
    scoreRate: p,
    elo: eloFromP(p),
    elo95: [eloFromP(loP), eloFromP(hiP)],
    pentanomial,
  };
}

const opts = parseArgs(process.argv.slice(2));
const openings = loadOpenings(opts.openings);
if (!openings.length) throw new Error("no openings found");
const base = await loadComponent(opts.base, "ab-base");
const chal = await loadComponent(opts.chal, "ab-chal");
const stats = { frames: 0, slowestMs: 0, moveMs: [], forfeits: {} };
const pairScores = [];
const outcomes = {};
const startedAll = performance.now();

for (let n = 0; n < opts.pairs; n++) {
  const pairIndex = opts.startPair + n;
  const opening = openings[pairIndex % openings.length];
  const seedForGame = (opts.seed + pairIndex) >>> 0;
  const gameOpts = { ...opts, seedForGame };
  const cd = opts.chalDifficulty;
  const bd = opts.baseDifficulty;
  const asRed = playGame({ redLoad: chal, blueLoad: base, redDifficulty: cd, blueDifficulty: bd, opening, opts: gameOpts, stats });
  const asBlue = playGame({ redLoad: base, blueLoad: chal, redDifficulty: bd, blueDifficulty: cd, opening, opts: gameOpts, stats });
  for (const s of [asRed, asBlue]) {
    const key = `${s.status}/${s.reason}`;
    outcomes[key] = (outcomes[key] || 0) + 1;
  }
  pairScores.push(candidateScore(asRed, "red") + candidateScore(asBlue, "blue"));
  if (opts.progressEvery > 0 && (n + 1) % opts.progressEvery === 0) {
    const s = summarize(pairScores);
    console.error(
      `pairs ${pairIndex + 1} score=${(s.scoreRate * 100).toFixed(1)}% elo=${s.elo >= 0 ? "+" : ""}${s.elo.toFixed(0)} elapsed=${((performance.now() - startedAll) / 1000).toFixed(0)}s`,
    );
  }
}

stats.moveMs.sort((a, b) => a - b);
const percentile = (q) => stats.moveMs.length
  ? stats.moveMs[Math.min(stats.moveMs.length - 1, Math.floor(stats.moveMs.length * q))]
  : 0;
const summary = summarize(pairScores);
const result = {
  base: opts.base,
  candidate: opts.chal,
  baseSha256: base.sha256,
  candidateSha256: chal.sha256,
  budget: opts.budget,
  difficulty: opts.difficulty,
  baseDifficulty: opts.baseDifficulty,
  chalDifficulty: opts.chalDifficulty,
  seed: opts.seed,
  startPair: opts.startPair,
  deadlineMs: opts.deadlineMs,
  openings: opts.openings,
  pairScores,
  summary,
  outcomes,
  forfeits: stats.forfeits,
  timingMs: {
    p50: percentile(0.5),
    p95: percentile(0.95),
    p99: percentile(0.99),
    slowest: stats.slowestMs,
    totalSeconds: (performance.now() - startedAll) / 1000,
  },
  renderedFrames: stats.frames,
  lastTrap: stats.lastTrap || null,
};
console.log(
  `RESULT pairs=${summary.pairs} games=${summary.games} cand=${summary.points}/${summary.games} ` +
  `elo=${summary.elo >= 0 ? "+" : ""}${summary.elo.toFixed(1)} ` +
  `95%CI=[${summary.elo95[0].toFixed(1)}, ${summary.elo95[1].toFixed(1)}] ` +
  `p95=${result.timingMs.p95.toFixed(1)}ms slowest=${result.timingMs.slowest.toFixed(1)}ms`,
);
console.log(`outcomes=${JSON.stringify(outcomes)} forfeits=${JSON.stringify(stats.forfeits)} pentanomial=${JSON.stringify(summary.pentanomial)}`);
if (opts.json) writeFileSync(opts.json, `${JSON.stringify(result, null, 2)}\n`);
