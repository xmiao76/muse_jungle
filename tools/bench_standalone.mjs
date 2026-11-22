// Standalone (timed) AI latency on the real core-Wasm engine, through the
// same wasm-transport the browser fallback uses, with a wall clock.
//   node tools/bench_standalone.mjs [difficulty=hard] [plies=60] [wasm]
// Plays AI-vs-AI from the opening for `plies` moves and reports per-move
// milliseconds (p50 / p95 / max). Hard targets a 1.2 s soft and 1.8 s hard
// deadline; Easy/Medium are capped lower (see Difficulty::budget).
import { readFileSync, existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { createWasmTransport } from "../ui/js/wasm-transport.js";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..");
const difficulty = process.argv[2] || "hard";
const plies = Number(process.argv[3] || 60);
const wasm = process.argv[4] || join(ROOT, "target", "hand", "wasm", "jungle_engine.wasm");
if (!existsSync(wasm)) throw new Error(`missing ${wasm}: run sh tools/build_wasm.sh`);

const t = await createWasmTransport({ bytes: readFileSync(wasm), clock: () => Date.now() });
await t.invoke("setDifficulty", { difficulty });
await t.invoke("newGame", { first: "BOTTOM" });
const times = [];
let status = "";
for (let i = 0; i < plies; i++) {
  const t0 = performance.now();
  const r = await t.invoke("aiMove", {});
  times.push(performance.now() - t0);
  status = r.status || r.result || "";
  if (!r.ok || (r.status && r.status !== "playing")) break;
}
times.sort((a, b) => a - b);
const pct = (q) => times[Math.min(times.length - 1, Math.floor(times.length * q))];
console.log(
  `standalone difficulty=${difficulty} moves=${times.length} p50=${pct(0.5).toFixed(0)}ms ` +
  `p95=${pct(0.95).toFixed(0)}ms max=${times[times.length - 1].toFixed(0)}ms end=${status || "playing"}`,
);
