// Contract tests for ui/js/wasm-transport.js against the REAL compiled
// engine. Needs target/hand/wasm/jungle_engine.wasm (sh tools/build_wasm.sh);
// skips with a clear message when the artifact is absent (it is gitignored).
import { test } from "node:test";
import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { createWasmTransport } from "../../ui/js/wasm-transport.js";

const REPO = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
// Overridable so CI (cargo layout) and sandbox (manual layout) share one test.
const WASM = process.env.JUNGLE_WASM ||
  join(REPO, "target", "hand", "wasm", "jungle_engine.wasm");

async function open() {
  if (!existsSync(WASM)) {
    console.log(`# skip: no wasm artifact at ${WASM} (sh tools/build_wasm.sh, or set JUNGLE_WASM)`);
    return null;
  }
  return createWasmTransport({ bytes: readFileSync(WASM), clock: () => 1_700_000_000_000 });
}

test("wasm transport plays a full scripted session", async () => {
  const t = await open();
  if (!t) return;
  const info = await t.invoke("info", {});
  assert.equal(info.backend, "web-worker");
  assert.match(info.engineVersion, /^\d+\.\d+\.\d+$/);

  const ng = await t.invoke("newGame", { first: "TOP" });
  assert.equal(ng.side, "TOP");
  assert.equal(ng.terminal, false);

  const lm = await t.invoke("legalMoves", {});
  assert.equal(lm.moves.length, 24);

  const mf = await t.invoke("movesFor", { r: 2, c: 0 });
  assert.equal(mf.moves.length, 3);

  const hm = await t.invoke("humanMove", { fr: 2, fc: 0, tr: 3, tc: 0 });
  assert.equal(hm.ok, true);
  assert.equal(hm.side, "BOTTOM");

  const ai = await t.invoke("aiMove", { maxDepth: 2, timeMs: 200 });
  assert.equal(ai.ok, true);
  assert.equal(ai.side, "TOP");

  const st = await t.invoke("status", {});
  assert.equal(st.plies, 2);

  const snap = await t.invoke("snapshot", {});
  assert.equal(snap.board.length, 63);

  const un = await t.invoke("undo", {});
  assert.equal(un.ok, true);
  assert.equal((await t.invoke("status", {})).plies, 1);
});

test("wasm transport rejects keep their shape", async () => {
  const t = await open();
  if (!t) return;
  await t.invoke("newGame", { first: "TOP" });
  // (3,3) is a water square: empty at the start.
  const e = await t.invoke("humanMove", { fr: 3, fc: 3, tr: 3, tc: 4 });
  assert.equal(e.ok, false);
  assert.equal(e.reason, "empty");
  const w = await t.invoke("humanMove", { fr: 6, fc: 0, tr: 5, tc: 0 });
  assert.equal(w.ok, false);
  assert.equal(w.reason, "wrong-side");
});
