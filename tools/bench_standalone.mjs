// Standalone (timed) AI latency on the real core-Wasm engine, through the
// same wasm-transport the browser fallback uses, with a wall clock.
//   node tools/bench_standalone.mjs [difficulty=hard] [plies=60] [wasm]
// Plays AI-vs-AI from the opening for up to `plies` moves (stopping at a
// terminal result) and reports per-move milliseconds (p50 / p95 / max).
// Hard mirrors the UI: every request carries an absolute one-second
// deadline (Date.now() + 1000), and any Hard reply slower than that fails
// the run. Easy/Medium use their engine presets (see Difficulty::budget).
import { readFileSync, existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { createWasmTransport } from "../ui/js/wasm-transport.js";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..");
const difficulty = process.argv[2] || "hard";
if (!["easy", "medium", "hard"].includes(difficulty)) {
  throw new Error(`bad difficulty ${difficulty}`);
}
const plies = Number(process.argv[3] || 60);
if (!Number.isInteger(plies) || plies <= 0) throw new Error("plies must be a positive integer");
const wasm = process.argv[4] || join(ROOT, "target", "hand", "wasm", "jungle_engine.wasm");
if (!existsSync(wasm)) throw new Error(`missing ${wasm}: run sh tools/build_wasm.sh`);

const HARD_THINK_MS = 1000;
const t = await createWasmTransport({ bytes: readFileSync(wasm), clock: () => Date.now() });
await t.invoke("setDifficulty", { difficulty });
await t.invoke("newGame", { first: "BOTTOM" });
const times = [];
let end = "ply-cap";
for (let i = 0; i < plies; i++) {
  const opts = difficulty === "hard" ? { deadlineEpochMs: Date.now() + HARD_THINK_MS } : {};
  const t0 = performance.now();
  const r = await t.invoke("aiMove", opts);
  times.push(performance.now() - t0);
  if (!r.ok) throw new Error(`aiMove failed at ply ${i}: ${JSON.stringify(r)}`);
  if (!r.move || r.terminal) {
    end = r.terminal
      ? (r.draw ? "draw" : `won/${r.winner || "?"}`)
      : "no-move";
    break;
  }
}
times.sort((a, b) => a - b);
const pct = (q) => times[Math.min(times.length - 1, Math.floor(times.length * q))];
const max = times[times.length - 1];
console.log(
  `standalone difficulty=${difficulty} moves=${times.length} p50=${pct(0.5).toFixed(0)}ms ` +
  `p95=${pct(0.95).toFixed(0)}ms max=${max.toFixed(0)}ms end=${end}`,
);
if (difficulty === "hard" && max > HARD_THINK_MS) {
  console.error(`FAIL: Hard move took ${max.toFixed(1)}ms > ${HARD_THINK_MS}ms request ceiling`);
  process.exit(1);
}
