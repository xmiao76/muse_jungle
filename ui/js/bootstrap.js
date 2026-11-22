// Entry point for real hosts (desktop shell, static server).
// Wires the app to the live DOM/canvas; the transport is host-provided:
// desktop replaces this file's transport with the shell binding,
// web replaces it with the worker client (Phase 4).
import { createApp } from "./main.js";
import { Sfx } from "./audio.js";
import { FRAME_RATIO, PAD } from "./layout.js";

const canvas = document.getElementById("board");
// Accessing localStorage itself can throw (file://, private mode); the Sfx
// class only guards calls on the store, so resolve it defensively here.
function safeStorage() {
  try {
    return window.localStorage;
  } catch {
    return null;
  }
}
const app = createApp({
  doc: document,
  canvas,
  ctx: canvas.getContext("2d"),
  transport: window.__jungleTransport,
  sfx: new Sfx({
    ctxFactory: () =>
      new (window.AudioContext || window.webkitAudioContext)(),
    storage: safeStorage(),
  }),
  raf: (cb) => requestAnimationFrame(cb),
  now: () => performance.now(),
  timer: (fn, ms) => setTimeout(fn, ms),
  matchMedia: (q) => window.matchMedia(q),
});

function fit() {
  const dpr = window.devicePixelRatio || 1;
  // Size the backing store to the displayed column width (not the window):
  // that is what removes the old half-size shrink. While the game screen is
  // hidden the column measures 0 and we fall back to window math.
  const col = document.getElementById("board-col");
  const colW = col ? col.clientWidth : 0;
  const wide = window.innerWidth > 760;
  const vw = Math.max(320, colW > 100 ? colW : window.innerWidth - (wide ? 268 : 0) - 48);
  // Never make the canvas taller than the portrait board needs at this
  // width: on phones the board is width-bound and extra height is dead air.
  const boardAspect = (9 + 2 * FRAME_RATIO) / (7 + 2 * FRAME_RATIO);
  const vhNeeded = Math.ceil((vw - 2 * PAD) * boardAspect) + 2 * PAD;
  const vh = Math.max(320, Math.min(window.innerHeight - 48, vhNeeded));
  app.resize(vw, vh, dpr);
}

window.addEventListener("resize", fit);
if (typeof ResizeObserver !== "undefined") {
  // Refit when the game screen appears (column goes 0 → full width).
  const col = document.getElementById("board-col");
  if (col) new ResizeObserver(() => fit()).observe(col);
}
app.boot().then(fit).catch((err) => {
  document.getElementById("menu-info").textContent = `Startup failed: ${err}`;
});
