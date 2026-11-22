// End-to-end UI flow against the REAL engine: boots main.js with
// wasm-transport (the same pair the browser runs, minus the Worker hop),
// starts a human-Red game, selects a piece, plays it, and takes the AI
// reply. Any silent transport/state-machine breakage that leaves clicks
// dead fails here. Needs the built wasm (skips when absent).
import { test } from "node:test";
import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { createApp } from "../../ui/js/main.js";
import { Sfx } from "../../ui/js/audio.js";
import { makeDocument, makeCanvas, APP_IDS } from "./stubs.mjs";
import { createWasmTransport } from "../../ui/js/wasm-transport.js";

const REPO = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
const WASM = process.env.JUNGLE_WASM ||
  join(REPO, "target", "hand", "wasm", "jungle_engine.wasm");

const tick = async (n = 12) => {
  for (let i = 0; i < n; i++) await new Promise((r) => setTimeout(r, 0));
};

test("real engine: select, move, AI reply through the UI state machine", async (t) => {
  if (!existsSync(WASM)) {
    t.skip(`no wasm artifact at ${WASM}`);
    return;
  }
  const transport = await createWasmTransport({
    bytes: readFileSync(WASM),
    clock: () => Date.now(),
  });
  const doc = makeDocument(APP_IDS);
  const { el: canvas } = makeCanvas([]);
  const app = createApp({
    doc,
    canvas,
    ctx: canvas.getContext("2d"),
    transport,
    sfx: new Sfx({}),
    raf: () => 0,
    now: () => Date.now(),
    timer: (fn) => setTimeout(fn, 0),
    matchMedia: () => ({ matches: false }),
  });
  const els = doc.els;
  await app.boot();
  assert.match(els["menu-info"].textContent, /Engine 0\.2\.0/);

  els["setup-difficulty"].value = "easy"; // fast AI reply
  els["setup-first"].value = "human";
  els["setup-aivai"].checked = false;
  await els["btn-start"].fire("click");
  await tick();
  const S = app.S;
  assert.equal(els["screen-game"].hidden, false);
  assert.equal(S.humanSide, "BOTTOM"); // human first = human plays Red
  assert.equal(S.flip, false); // Red is already at the bottom
  assert.equal(S.sideToMove, "BOTTOM"); // Red always opens
  assert.match(els["turn-label"].textContent, /Red \(you\) to move/);

  // Click the BOTTOM rat at engine (6,6): selects with 3 real hints.
  await app.onSquare(6, 6);
  assert.deepEqual(S.selected, { r: 6, c: 6 });
  assert.equal(S.hints.length, 3);

  // Click its destination: human move applies, AI replies, turn returns.
  await app.onSquare(5, 6);
  await tick(40); // real easy-AI search runs inside
  assert.equal(S.history.length, 2);
  assert.equal(S.sideToMove, "BOTTOM");
  assert.equal(S.thinking, false);
  assert.match(els["turn-label"].textContent, /Red \(you\) to move/);
});
