// Full-app smoke: boots the real UI scripts against stub DOM/canvas and a
// scripted (rule-free) bridge, plays moves incl. AI replies and a capture,
// then win, undo, flip, mute, rematch, and an AI-vs-AI watch game.
// Also pumps one queued rAF callback through a real render frame.
import { test } from "node:test";
import assert from "node:assert/strict";
import { createApp } from "../../ui/js/main.js";
import { Sfx } from "../../ui/js/audio.js";
import { makeDocument, makeCanvas, APP_IDS } from "./stubs.mjs";
import { computeLayout } from "../../ui/js/layout.js";
import { MockTransport } from "./mock-transport.mjs";

const tick = async (n = 8) => {
  for (let i = 0; i < n; i++) await new Promise((r) => setTimeout(r, 0));
};

function mk(fr, fc, tr, tc, piece, side, capture = false, jump = false) {
  return { fr, fc, tr, tc, piece, side, capture, jump };
}

function buildHarness() {
  const doc = makeDocument(APP_IDS);
  const log = [];
  const { el: canvas } = makeCanvas(log);
  const rafQ = [];
  const timers = [];
  let T = 1000;
  const EPOCH = 1_760_000_000_000;
  const mock = new MockTransport();
  const app = createApp({
    doc,
    canvas,
    ctx: canvas.getContext("2d"),
    transport: mock,
    sfx: new Sfx({}),
    raf: (cb) => { rafQ.push(cb); return rafQ.length; },
    now: () => T,
    epochNow: () => EPOCH,
    timer: (fn) => { timers.push(fn); return timers.length; },
    matchMedia: () => ({ matches: false }),
  });
  const els = doc.els;
  return {
    app, mock, els, log, rafQ, timers, canvas, EPOCH,
    advance: (ms) => { T += ms; },
    pumpRaf: async (t) => { const cb = rafQ.shift(); if (cb) await cb(t); },
    drainTimers: async () => { while (timers.length) await timers.shift()(); },
    click: async (id, evt) => { await els[id].fire("click", evt); },
  };
}

test("boot shows menu with engine info", async () => {
  const h = buildHarness();
  await h.app.boot();
  await tick();
  assert.equal(h.els["screen-menu"].hidden, false);
  assert.equal(h.els["screen-game"].hidden, true);
  assert.match(h.els["menu-info"].textContent, /0\.0-test/);
  assert.equal(h.els["btn-start"].disabled, false); // enabled once engine ready
  assert.match(h.els["loading-status"].textContent, /Ready/);
  assert.equal(h.els["opt-diff-medium"].getAttribute("aria-checked"), "true");
  await h.els["opt-diff-hard"].fire("click", {});
  assert.equal(h.els["setup-difficulty"].dataset.value, "hard");
  assert.equal(h.els["opt-diff-hard"].getAttribute("aria-checked"), "true");
});

test("only Hard sends a one-second request deadline", async () => {
  for (const difficulty of ["easy", "medium", "hard"]) {
    const h = buildHarness();
    await h.app.boot();
    h.els["setup-difficulty"].value = difficulty;
    h.els["setup-first"].value = "ai"; // AI plays Red and opens
    h.els["setup-aivai"].checked = false;
    h.mock.aiScript.push({ move: mk(6, 6, 5, 6, "RAT", "BOTTOM") });
    await h.click("btn-start");
    await tick();
    const aiCalls = h.mock.calls.filter(([method]) => method === "aiMove");
    assert.equal(aiCalls.length, 1, difficulty);
    if (difficulty === "hard") {
      assert.equal(aiCalls[0][1].deadlineEpochMs, h.EPOCH + 1000);
    } else {
      assert.equal(aiCalls[0][1].deadlineEpochMs, undefined, difficulty);
    }
  }
});

test("full game flow: select, move, AI reply, capture, undo, flip, mute", async () => {
  const h = buildHarness();
  await h.app.boot();
  h.els["setup-difficulty"].value = "medium";
  h.els["setup-first"].value = "human";
  h.els["setup-aivai"].checked = false;
  await h.click("btn-start");
  await tick();
  const { app: A, S } = { app: h.app, S: h.app.S };
  assert.equal(h.els["screen-game"].hidden, false);
  assert.equal(S.sideToMove, "BOTTOM"); // Red always opens
  assert.equal(S.humanSide, "BOTTOM"); // "human first" = human plays Red
  assert.equal(S.flip, false); // Red is already at the bottom
  assert.equal(S.board.filter(Boolean).length, 16);
  assert.match(h.els["turn-label"].textContent, /Red \(you\) to move/);

  // Select rat at (6,6), play 6,6-5,6.
  h.mock.forMap["6,6"] = [mk(6, 6, 5, 6, "RAT", "BOTTOM"), mk(6, 6, 7, 6, "RAT", "BOTTOM")];
  await A.onSquare(6, 6);
  assert.deepEqual(S.selected, { r: 6, c: 6 });
  assert.equal(S.hints.length, 2);
  h.mock.aiScript.push({ move: mk(2, 0, 3, 0, "RAT", "TOP") });
  await A.onSquare(5, 6);
  await tick();
  assert.equal(S.history.length, 2); // human + AI reply
  assert.equal(S.sideToMove, "BOTTOM");
  assert.equal(S.thinking, false);
  assert.match(h.els["move-list"].innerHTML, /6,6-5,6:RAT:0:0/); // wire kept in title
  assert.match(h.els["move-list"].innerHTML, /Rat g3-g4/); // readable notation shown
  assert.match(h.els["live-status"].textContent, /Red \(you\) to move/);

  // Undo returns to a fresh human turn.
  await h.click("btn-undo");
  await tick();
  assert.equal(S.history.length, 0);
  assert.equal(S.sideToMove, "BOTTOM");

  // Rematch, then a 10-ply script ending in an AI capture of our rat.
  await h.click("btn-rematch");
  await tick();
  assert.equal(S.history.length, 0);
  const H = [
    ["6,6", mk(6, 6, 5, 6, "RAT", "BOTTOM")],
    ["5,6", mk(5, 6, 4, 6, "RAT", "BOTTOM")],
    ["4,6", mk(4, 6, 4, 5, "RAT", "BOTTOM")],
    ["4,5", mk(4, 5, 4, 4, "RAT", "BOTTOM")],
    ["4,4", mk(4, 4, 4, 3, "RAT", "BOTTOM")],
  ];
  const AI = [
    mk(2, 0, 3, 0, "RAT", "TOP"),
    mk(3, 0, 4, 0, "RAT", "TOP"),
    mk(4, 0, 4, 1, "RAT", "TOP"),
    mk(4, 1, 4, 2, "RAT", "TOP"),
    { ...mk(4, 2, 4, 3, "RAT", "TOP"), capture: true },
  ];
  for (const [key, mv] of H) {
    h.mock.forMap[key] = [mv];
    h.mock.aiScript.push({ move: AI.shift() });
    await A.onSquare(mv.fr, mv.fc);
    await A.onSquare(mv.tr, mv.tc);
    await tick(12);
  }
  assert.equal(S.history.length, 10);
  assert.match(h.els["move-list"].innerHTML, /4,2-4,3:RAT:1:0/);
  assert.match(h.els["captured-tray"].innerHTML, /RAT/);
  assert.match(h.els["turn-label"].textContent, /Red \(you\) to move/);

  // Render frame exercises terrain, hints, pieces, names, animation.
  h.advance(50);
  await h.pumpRaf(1050);
  await h.pumpRaf(1250);
  const names = h.log.filter(([m, ...a]) => m === "fillText").map(([, t]) => t);
  assert.ok(names.includes("Rat"), "piece names drawn");
  assert.ok(names.includes("1") && names.includes("8"), "rank badges drawn");
  assert.ok(h.log.some(([m]) => m === "arc"), "piece discs drawn");

  // Flip is view-only: state untouched, mapping inverted through clicks.
  const before = JSON.stringify([S.sideToMove, S.history.length]);
  await h.click("btn-flip");
  assert.equal(S.flip, true);
  assert.equal(JSON.stringify([S.sideToMove, S.history.length]), before);
  await h.pumpRaf(1300);

  // Mute toggles label and persists in-app.
  assert.equal(h.els["btn-mute"].textContent, "Mute");
  await h.click("btn-mute");
  assert.equal(h.els["btn-mute"].textContent, "Unmute");
  await h.click("btn-mute");
  assert.equal(h.els["btn-mute"].textContent, "Mute");
});

test("transport error resync preserves history and Undo", async () => {
  const h = buildHarness();
  await h.app.boot();
  h.els["setup-first"].value = "human";
  await h.click("btn-start");
  await tick();
  const { app: A, S } = { app: h.app, S: h.app.S };
  h.mock.forMap["6,6"] = [mk(6, 6, 5, 6, "RAT", "BOTTOM")];
  h.mock.aiScript.push({ move: mk(2, 0, 3, 0, "RAT", "TOP") });
  await A.onSquare(6, 6);
  await A.onSquare(5, 6);
  await tick();
  assert.equal(S.history.length, 2);

  // Next human move fails at the transport. The board resync must not
  // discard the two plies already played or disable Undo.
  h.mock.forMap["5,6"] = [mk(5, 6, 4, 6, "RAT", "BOTTOM")];
  const orig = h.mock.invoke.bind(h.mock);
  h.mock.invoke = async (m, p) => {
    if (m === "humanMove") throw new Error("simulated transport drop");
    return orig(m, p);
  };
  await A.onSquare(5, 6);
  await A.onSquare(4, 6);
  await tick();
  assert.equal(S.history.length, 2);
  assert.match(h.els.thinking.textContent, /Engine error: simulated transport drop/);
  assert.equal(h.els["btn-undo"].disabled, false);
  h.mock.invoke = orig;
  await h.click("btn-undo");
  await tick();
  assert.equal(S.history.length, 0);
});

test("win overlay, rematch, and AI-vs-AI watch game", async () => {
  const h = buildHarness();
  await h.app.boot();
  h.els["setup-first"].value = "human";
  await h.click("btn-start");
  await tick();

  // Human wins on the next move (scripted terminal reply).
  h.mock.forMap["6,0"] = [mk(6, 0, 5, 0, "ELEPHANT", "BOTTOM")];
  const orig = h.mock.invoke.bind(h.mock);
  h.mock.invoke = async (m, p) => {
    const r = await orig(m, p);
    if (m === "humanMove") {
      r.terminal = true;
      r.winner = "BOTTOM";
      h.mock.terminal = true;
      h.mock.winner = "BOTTOM";
    }
    return r;
  };
  await h.app.onSquare(6, 0);
  await h.app.onSquare(5, 0);
  await tick();
  assert.equal(h.els["overlay-end"].hidden, false);
  assert.match(h.els["end-text"].textContent, /You win/);

  await h.click("btn-rematch");
  await tick();
  assert.equal(h.els["overlay-end"].hidden, true);
  assert.equal(h.app.S.history.length, 0);

  // AI-vs-AI: scripted 3-ply watch game (Red opens) ending in a Red win.
  h.mock.aiScript.push(
    { move: mk(6, 6, 5, 6, "RAT", "BOTTOM") },
    { move: mk(2, 0, 3, 0, "RAT", "TOP") },
    { move: mk(5, 6, 4, 6, "RAT", "BOTTOM"), terminal: true, winner: "BOTTOM" },
  );
  h.els["setup-aivai"].checked = true;
  await h.click("btn-start");
  await tick();
  await h.drainTimers();
  await tick();
  assert.equal(h.app.S.history.length, 3);
  assert.equal(h.els["overlay-end"].hidden, false);
  assert.match(h.els["end-text"].textContent, /Red wins the watch game/);

  // Leaving to the menu cancels pending AI work: drained timers change nothing.
  const frozen = h.app.S.history.length;
  await h.click("btn-menu2");
  await h.drainTimers();
  await tick();
  assert.equal(h.app.S.history.length, frozen);
  assert.equal(h.els["screen-menu"].hidden, false);
});

test("clicks map through a CSS-scaled canvas", async () => {
  // Regression: the backing store is vw×vh but flex CSS displays it
  // smaller; unscaled clicks landed on wrong squares (dead pieces).
  const h = buildHarness();
  await h.app.boot();
  h.els["setup-first"].value = "human";
  await h.click("btn-start");
  await tick();
  // boot did resize(800,600,1): the layout reserves the frame band.
  const L = computeLayout(800, 600);
  assert.deepEqual(
    { sq: h.app.S.layout.sq, x: h.app.S.layout.x, y: h.app.S.layout.y },
    { sq: L.sq, x: L.x, y: L.y },
  );
  // Backing matches display by construction (resize pins canvas style).
  assert.equal(h.canvas.style.width, "800px");
  assert.equal(h.canvas.style.height, "600px");
  // Display at half size: rect 400×300 over an 800×600 store (safety path).
  h.canvas.getBoundingClientRect = () => ({ left: 0, top: 0, width: 400, height: 300 });
  h.mock.forMap["6,6"] = [mk(6, 6, 5, 6, "RAT", "BOTTOM")];
  // Engine (6,6), unflipped view (6,6) → its board centre → display half.
  const cx = L.x + 6.5 * L.sq;
  const cy = L.y + 6.5 * L.sq;
  await h.canvas.fire("pointerdown", { button: 0, clientX: cx / 2, clientY: cy / 2 });
  assert.deepEqual(h.app.S.selected, { r: 6, c: 6 });
  assert.equal(h.app.S.hints.length, 1);
});

test("keyboard-only move: arrows, Enter, Esc", async () => {
  const h = buildHarness();
  await h.app.boot();
  h.els["setup-first"].value = "human";
  await h.click("btn-start");
  await tick();
  const S = h.app.S;
  const key = async (k) => { await h.canvas.fire("keydown", { key: k }); await tick(); };
  assert.deepEqual(S.focusSq, { r: 4, c: 3 });
  await key("ArrowDown"); await key("ArrowDown");
  await key("ArrowRight"); await key("ArrowRight"); await key("ArrowRight");
  assert.deepEqual(S.focusSq, { r: 6, c: 6 });
  h.mock.forMap["6,6"] = [mk(6, 6, 5, 6, "RAT", "BOTTOM")];
  await key("Enter");
  assert.deepEqual(S.selected, { r: 6, c: 6 });
  await key("Escape");
  assert.equal(S.selected, null);
  await key("Enter");
  h.mock.aiScript.push({ move: mk(2, 0, 3, 0, "RAT", "TOP") });
  await key("ArrowUp");
  assert.deepEqual(S.focusSq, { r: 5, c: 6 });
  await key("Enter");
  await tick();
  assert.equal(S.history.length, 2);
});
