// Full-app smoke: boots the real UI scripts against stub DOM/canvas and a
// scripted (rule-free) bridge, plays moves incl. AI replies and a capture,
// then win, undo, flip, mute, rematch, and an AI-vs-AI watch game.
// Also pumps one queued rAF callback through a real render frame.
import { test } from "node:test";
import assert from "node:assert/strict";
import { createApp } from "../../ui/js/main.js";
import { Sfx } from "../../ui/js/audio.js";
import { makeDocument, makeCanvas, APP_IDS } from "./stubs.mjs";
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
  const mock = new MockTransport();
  const app = createApp({
    doc,
    canvas,
    ctx: canvas.getContext("2d"),
    transport: mock,
    sfx: new Sfx({}),
    raf: (cb) => { rafQ.push(cb); return rafQ.length; },
    now: () => T,
    timer: (fn) => { timers.push(fn); return timers.length; },
    matchMedia: () => ({ matches: false }),
  });
  const els = doc.els;
  return {
    app, mock, els, log, rafQ, timers, canvas,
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
  assert.equal(S.sideToMove, "TOP");
  assert.equal(S.humanSide, "TOP");
  assert.equal(S.flip, true); // Blue sits at the bottom by default
  assert.equal(S.board.filter(Boolean).length, 16);
  assert.match(h.els["turn-label"].textContent, /Blue \(you\) to move/);

  // Select rat at (2,0), play 2,0-3,0.
  h.mock.forMap["2,0"] = [mk(2, 0, 3, 0, "RAT", "TOP"), mk(2, 0, 1, 0, "RAT", "TOP")];
  await A.onSquare(2, 0);
  assert.deepEqual(S.selected, { r: 2, c: 0 });
  assert.equal(S.hints.length, 2);
  h.mock.aiScript.push({ move: mk(6, 6, 5, 6, "RAT", "BOTTOM") });
  await A.onSquare(3, 0);
  await tick();
  assert.equal(S.history.length, 2); // human + AI reply
  assert.equal(S.sideToMove, "TOP");
  assert.equal(S.thinking, false);
  assert.match(h.els["move-list"].innerHTML, /2,0-3,0:RAT:0:0/);

  // Undo returns to a fresh human turn.
  await h.click("btn-undo");
  await tick();
  assert.equal(S.history.length, 0);
  assert.equal(S.sideToMove, "TOP");

  // Rematch, then a 10-ply script ending in an AI capture of our rat.
  await h.click("btn-rematch");
  await tick();
  assert.equal(S.history.length, 0);
  const H = [
    ["2,0", mk(2, 0, 3, 0, "RAT", "TOP")],
    ["3,0", mk(3, 0, 4, 0, "RAT", "TOP")],
    ["4,0", mk(4, 0, 4, 1, "RAT", "TOP")],
    ["4,1", mk(4, 1, 4, 2, "RAT", "TOP")],
    ["4,2", mk(4, 2, 4, 3, "RAT", "TOP")],
  ];
  const AI = [
    mk(6, 6, 5, 6, "RAT", "BOTTOM"),
    mk(5, 6, 4, 6, "RAT", "BOTTOM"),
    mk(4, 6, 4, 5, "RAT", "BOTTOM"),
    mk(4, 5, 4, 4, "RAT", "BOTTOM"),
    { ...mk(4, 4, 4, 3, "RAT", "BOTTOM"), capture: true },
  ];
  for (const [key, mv] of H) {
    h.mock.forMap[key] = [mv];
    h.mock.aiScript.push({ move: AI.shift() });
    await A.onSquare(mv.fr, mv.fc);
    await A.onSquare(mv.tr, mv.tc);
    await tick(12);
  }
  assert.equal(S.history.length, 10);
  assert.match(h.els["move-list"].innerHTML, /4,4-4,3:RAT:1:0/);
  assert.match(h.els["captured-tray"].innerHTML, /RAT/);
  assert.match(h.els["turn-label"].textContent, /Blue \(you\) to move/);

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
  assert.equal(S.flip, false);
  assert.equal(JSON.stringify([S.sideToMove, S.history.length]), before);
  await h.pumpRaf(1300);

  // Mute toggles label and persists in-app.
  assert.equal(h.els["btn-mute"].textContent, "Mute");
  await h.click("btn-mute");
  assert.equal(h.els["btn-mute"].textContent, "Unmute");
  await h.click("btn-mute");
  assert.equal(h.els["btn-mute"].textContent, "Mute");
});

test("win overlay, rematch, and AI-vs-AI watch game", async () => {
  const h = buildHarness();
  await h.app.boot();
  h.els["setup-first"].value = "human";
  await h.click("btn-start");
  await tick();

  // Human wins on the next move (scripted terminal reply).
  h.mock.forMap["2,6"] = [mk(2, 6, 3, 6, "ELEPHANT", "TOP")];
  const orig = h.mock.invoke.bind(h.mock);
  h.mock.invoke = async (m, p) => {
    const r = await orig(m, p);
    if (m === "humanMove") {
      r.terminal = true;
      r.winner = "TOP";
      h.mock.terminal = true;
      h.mock.winner = "TOP";
    }
    return r;
  };
  await h.app.onSquare(2, 6);
  await h.app.onSquare(3, 6);
  await tick();
  assert.equal(h.els["overlay-end"].hidden, false);
  assert.match(h.els["end-text"].textContent, /You win/);

  await h.click("btn-rematch");
  await tick();
  assert.equal(h.els["overlay-end"].hidden, true);
  assert.equal(h.app.S.history.length, 0);

  // AI-vs-AI: scripted 3-ply watch game ending in a Red win.
  h.mock.aiScript.push(
    { move: mk(2, 0, 3, 0, "RAT", "TOP") },
    { move: mk(6, 6, 5, 6, "RAT", "BOTTOM") },
    { move: mk(3, 0, 4, 0, "RAT", "TOP"), terminal: true, winner: "BOTTOM" },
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
  // boot did resize(800,600,1): layout sq=64, x=176, y=12.
  assert.equal(h.app.S.layout.sq, 64);
  // Backing matches display by construction (resize pins canvas style).
  assert.equal(h.canvas.style.width, "800px");
  assert.equal(h.canvas.style.height, "600px");
  // Display at half size: rect 400×300 over an 800×600 store (safety path).
  h.canvas.getBoundingClientRect = () => ({ left: 0, top: 0, width: 400, height: 300 });
  h.mock.forMap["2,0"] = [mk(2, 0, 3, 0, "RAT", "TOP")];
  // Engine (2,0), flipped view → view (6,6) → board (592,428) → display half.
  await h.canvas.fire("click", { clientX: 296, clientY: 214 });
  assert.deepEqual(h.app.S.selected, { r: 2, c: 0 });
  assert.equal(h.app.S.hints.length, 1);
});
