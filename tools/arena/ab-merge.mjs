// Merge sharded ab-match.mjs --json outputs into one paired result.
//   node tools/arena/ab-merge.mjs target/ab/run-*.json
// All shards must share base/candidate hashes, budget and difficulty.
import { readFileSync } from "node:fs";

const files = process.argv.slice(2);
if (!files.length) throw new Error("usage: ab-merge.mjs shard.json [...]");
const shards = files.map((f) => JSON.parse(readFileSync(f, "utf8")));
const seats = (s) => `${s.baseDifficulty ?? s.difficulty}/${s.chalDifficulty ?? s.difficulty}`;
const key = (s) =>
  [s.baseSha256, s.candidateSha256, s.budget, seats(s), s.seed, s.deadlineMs, s.maxPlies ?? "", s.openings].join("|");
for (const s of shards) {
  if (key(s) !== key(shards[0])) throw new Error("shards are from different matchups");
}
const starts = new Set();
for (const s of shards) {
  for (let i = 0; i < s.pairScores.length; i++) {
    const pair = s.startPair + i;
    if (starts.has(pair)) throw new Error(`pair ${pair} appears in two shards`);
    starts.add(pair);
  }
}

const pairScores = shards.flatMap((s) => s.pairScores);
const eloFromP = (p) => -400 * Math.log10(1 / Math.min(0.999, Math.max(0.001, p)) - 1);
const n = pairScores.length;
const means = pairScores.map((x) => x / 2);
const mean = means.reduce((a, b) => a + b, 0) / n;
const variance = n > 1 ? means.reduce((a, b) => a + (b - mean) ** 2, 0) / (n - 1) : 0;
const se = Math.sqrt(variance / n);
const outcomes = {};
const forfeits = {};
let slowest = 0;
let p95 = 0;
for (const s of shards) {
  for (const [k, v] of Object.entries(s.outcomes)) outcomes[k] = (outcomes[k] || 0) + v;
  for (const [k, v] of Object.entries(s.forfeits)) forfeits[k] = (forfeits[k] || 0) + v;
  slowest = Math.max(slowest, s.timingMs.slowest);
  p95 = Math.max(p95, s.timingMs.p95);
}
const pentanomial = { "0": 0, "0.5": 0, "1": 0, "1.5": 0, "2": 0 };
for (const x of pairScores) pentanomial[String(x)]++;
const fmt = (x) => `${x >= 0 ? "+" : ""}${x.toFixed(1)}`;
console.log(
  `MERGED pairs=${n} games=${2 * n} budget=${shards[0].budget} difficulty=${seats(shards[0])} ` +
  `score=${(mean * 100).toFixed(1)}% elo=${fmt(eloFromP(mean))} ` +
  `95%CI=[${fmt(eloFromP(mean - 1.96 * se))}, ${fmt(eloFromP(mean + 1.96 * se))}]`,
);
console.log(`pentanomial=${JSON.stringify(pentanomial)} outcomes=${JSON.stringify(outcomes)} forfeits=${JSON.stringify(forfeits)}`);
console.log(`max shard p95=${p95.toFixed(1)}ms slowest=${slowest.toFixed(1)}ms`);
console.log(`base=${shards[0].baseSha256.slice(0, 12)} candidate=${shards[0].candidateSha256.slice(0, 12)}`);
