// Deterministic screenshot evidence for the standalone game + Arena frames.
//
//   node tools/screenshots/screenshots.mjs --browser <chrome|edge path>
//   JUNGLE_BROWSER=... node tools/screenshots/screenshots.mjs
//
// Drives system Chrome/Edge over CDP (Node global WebSocket, no npm deps),
// fixed viewports/DPR, against release/index.html via file:// (the exact
// committed single-file build). Arena frames are rendered by the actual
// release component through tools/arena/load-component.mjs and encoded as
// PNG here (node:zlib). Output: docs/evidence/<version>/screenshots/ plus
// manifest.json (state, viewport, build hash, how the state was produced).
// Exits 2 with a clear message when no browser is available — screenshots
// are local release evidence, not a generic-CI gate.
import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { accessSync, constants, existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { deflateSync } from "node:zlib";
import { fileURLToPath, pathToFileURL } from "node:url";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
const sha256 = (buf) => createHash("sha256").update(buf).digest("hex");
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

function parseArgs(argv) {
  const out = { browser: process.env.JUNGLE_BROWSER || null, out: null, port: 9333 };
  for (let i = 0; i < argv.length; i++) {
    if (argv[i] === "--browser") out.browser = argv[++i];
    else if (argv[i] === "--out") out.out = resolve(ROOT, argv[++i]);
    else if (argv[i] === "--port") out.port = Number(argv[++i]);
    else throw new Error(`unknown argument ${argv[i]}`);
  }
  return out;
}

function findBrowser(explicit) {
  const candidates = explicit ? [explicit] : ["chrome", "chromium", "chromium-browser", "msedge", "google-chrome"];
  for (const cand of candidates) {
    if (cand.includes("/") || cand.includes("\\")) {
      if (existsSync(cand)) return cand;
      continue;
    }
    for (const dir of (process.env.PATH || "").split(process.platform === "win32" ? ";" : ":")) {
      for (const name of process.platform === "win32" ? [`${cand}.exe`, cand] : [cand]) {
        const p = join(dir, name);
        try { accessSync(p, constants.X_OK); return p; } catch { /* keep looking */ }
      }
    }
  }
  return null;
}

// --- minimal PNG encoder (RGBA8) -------------------------------------------
const CRC_TABLE = (() => {
  const t = new Int32Array(256);
  for (let n = 0; n < 256; n++) {
    let c = n;
    for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    t[n] = c;
  }
  return t;
})();
function crc32(buf) {
  let c = -1;
  for (const b of buf) c = CRC_TABLE[(c ^ b) & 255] ^ (c >>> 8);
  return (c ^ -1) >>> 0;
}
function pngChunk(type, data) {
  const len = Buffer.alloc(4);
  len.writeUInt32BE(data.length);
  const body = Buffer.concat([Buffer.from(type, "ascii"), data]);
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(crc32(body));
  return Buffer.concat([len, body, crc]);
}
function encodePng(rgba, width, height) {
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(width, 0);
  ihdr.writeUInt32BE(height, 4);
  ihdr[8] = 8; ihdr[9] = 6; // 8-bit RGBA
  const raw = Buffer.alloc(height * (1 + width * 4));
  for (let y = 0; y < height; y++) {
    raw[y * (1 + width * 4)] = 0; // filter: none
    Buffer.from(rgba.buffer, rgba.byteOffset + y * width * 4, width * 4)
      .copy(raw, y * (1 + width * 4) + 1);
  }
  return Buffer.concat([
    Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]),
    pngChunk("IHDR", ihdr),
    pngChunk("IDAT", deflateSync(raw, { level: 9 })),
    pngChunk("IEND", Buffer.alloc(0)),
  ]);
}

// --- CDP plumbing ------------------------------------------------------------
async function waitForCdp(port, timeoutMs = 15000) {
  const deadline = Date.now() + timeoutMs;
  while (Date.now() < deadline) {
    try {
      const res = await fetch(`http://127.0.0.1:${port}/json/version`);
      if (res.ok) return await res.json();
    } catch { /* not up yet */ }
    await sleep(250);
  }
  throw new Error("browser CDP endpoint did not come up");
}

class Cdp {
  constructor(ws) {
    this.ws = ws;
    this.id = 0;
    this.pending = new Map();
    ws.addEventListener("message", (evt) => {
      const msg = JSON.parse(evt.data);
      if (msg.id && this.pending.has(msg.id)) {
        const { ok, err } = this.pending.get(msg.id);
        this.pending.delete(msg.id);
        if (msg.error) err(new Error(msg.error.message));
        else ok(msg.result);
      }
    });
  }
  send(method, params = {}) {
    const id = ++this.id;
    return new Promise((ok, err) => {
      this.pending.set(id, { ok, err });
      this.ws.send(JSON.stringify({ id, method, params }));
    });
  }
  async evaluate(expression) {
    const r = await this.send("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true });
    if (r.exceptionDetails) throw new Error(`page eval failed: ${r.exceptionDetails.text}`);
    return r.result.value;
  }
}

// --- main ----------------------------------------------------------------------
const opts = parseArgs(process.argv.slice(2));
const browser = findBrowser(opts.browser);
if (!browser) {
  console.error("browser unavailable: pass --browser <path> or set JUNGLE_BROWSER (Chrome/Edge/Chromium)");
  process.exit(2);
}
const version = (readFileSync(resolve(ROOT, "arena/Cargo.toml"), "utf8").match(/^version = "(.*)"/m) || [])[1] || "dev";
const OUT = opts.out || resolve(ROOT, "docs/evidence", `v${version}`, "screenshots");
mkdirSync(OUT, { recursive: true });
const releaseHtml = resolve(ROOT, "release/index.html");
if (!existsSync(releaseHtml)) throw new Error("release/index.html missing — run the release build first");
const buildHash = sha256(readFileSync(releaseHtml));
const manifest = { version, build: "release/index.html", buildSha256: buildHash, browser, shots: [] };

try {
  await fetch(`http://127.0.0.1:${opts.port}/json/version`);
  console.error(`port ${opts.port} already serves a DevTools endpoint; close it or pass --port`);
  process.exit(2);
} catch {
  // Nothing listening: the browser below owns the port.
}
const proc = spawn(browser, [
  "--headless=new", "--disable-gpu", "--hide-scrollbars",
  `--remote-debugging-port=${opts.port}`, "--remote-debugging-address=127.0.0.1",
  `--user-data-dir=${resolve(ROOT, "target/cdp-profile")}`, "about:blank",
], { stdio: "ignore" });

try {
  await waitForCdp(opts.port);
  const targets = await (await fetch(`http://127.0.0.1:${opts.port}/json/list`)).json();
  const page = targets.find((t) => t.type === "page");
  const ws = new WebSocket(page.webSocketDebuggerUrl);
  await new Promise((ok, err) => { ws.addEventListener("open", ok); ws.addEventListener("error", err); });
  const cdp = new Cdp(ws);
  await cdp.send("Page.enable");
  await cdp.send("Runtime.enable");
  await cdp.send("Emulation.setDeviceMetricsOverride", { width: 1280, height: 720, deviceScaleFactor: 1, mobile: false });
  await cdp.send("Page.navigate", { url: pathToFileURL(releaseHtml).href });

  const waitFor = async (expr, label, timeoutMs = 20000) => {
    const deadline = Date.now() + timeoutMs;
    while (Date.now() < deadline) {
      if (await cdp.evaluate(`!!(${expr})`)) return;
      await sleep(150);
    }
    throw new Error(`timeout waiting for ${label}`);
  };
  const shot = async (state, note, vp = null) => {
    if (vp) {
      await cdp.send("Emulation.setDeviceMetricsOverride", { width: vp[0], height: vp[1], deviceScaleFactor: 1, mobile: vp[0] < 500 });
      await sleep(350);
    }
    const { data } = await cdp.send("Page.captureScreenshot", { format: "png" });
    const name = vp ? `${state}-${vp[0]}x${vp[1]}.png` : `${state}.png`;
    writeFileSync(join(OUT, name), Buffer.from(data, "base64"));
    manifest.shots.push({ file: name, state, viewport: vp, note });
    console.log(`shot ${name}`);
  };
  const click = (id) => cdp.evaluate(`document.getElementById(${JSON.stringify(id)}).click()`);
  const tapSquare = (r, c) => cdp.evaluate(`(() => {
    const cv = document.getElementById("board");
    const rect = cv.getBoundingClientRect();
    const sq = Math.min(rect.width / 7, rect.height / 9);
    const ox = rect.left + (rect.width - sq * 7) / 2, oy = rect.top + (rect.height - sq * 9) / 2;
    const x = ox + (${c} + 0.5) * sq, y = oy + (${r} + 0.5) * sq;
    cv.dispatchEvent(new PointerEvent("pointerdown", { clientX: x, clientY: y, button: 0, bubbles: true }));
  })()`);

  await waitFor(`document.getElementById("btn-start")`, "menu DOM");
  await shot("loading-or-menu-early", "captured as soon as the menu DOM exists (loading status visible until engine info returns)");
  await waitFor(`!document.getElementById("btn-start").disabled`, "engine ready");
  await shot("menu", "menu with segmented controls, engine ready");
  await shot("menu", "menu, phone viewport", [390, 844]);
  await shot("menu", "menu, desktop minimum", [720, 600]);
  await cdp.send("Emulation.setDeviceMetricsOverride", { width: 1280, height: 720, deviceScaleFactor: 1, mobile: false });
  await sleep(300);
  await cdp.evaluate(`document.getElementById("arena-box").scrollIntoView()`);
  await sleep(250);
  await shot("arena-download", "menu scrolled to the Arena download card (filename + SHA-256)");
  await cdp.evaluate(`window.scrollTo(0, 0)`);
  await click("btn-help");
  await sleep(250);
  await shot("help", "How to Play dialog");
  await click("btn-close-help");
  await click("btn-start");
  await waitFor(`!document.getElementById("screen-game").hidden`, "game screen");
  await sleep(400);
  await shot("opening", "Human vs AI opening, Red to move");
  await tapSquare(6, 6); // Red rat (unflipped view, human is Red)
  await sleep(300);
  await shot("selection", "piece selected with legal-move hints");
  await tapSquare(5, 6);
  await sleep(900); // human move + AI reply + animation tail
  await shot("after-first-exchange", "one human move and the AI reply");
  for (const vp of [[360, 640], [768, 1024], [1920, 1080]]) {
    await shot("game", `in-game at ${vp[0]}x${vp[1]}`, vp);
  }
  await cdp.send("Emulation.setDeviceMetricsOverride", { width: 1280, height: 720, deviceScaleFactor: 1, mobile: false });
  // AI-vs-AI watch game to a terminal state (Easy keeps it quick).
  await click("btn-menu2");
  await sleep(200);
  await click("opt-diff-easy");
  await cdp.evaluate(`document.getElementById("setup-aivai").checked = true`);
  await click("btn-start");
  await waitFor(`!document.getElementById("screen-game").hidden`, "watch game");
  await sleep(2500);
  await shot("ai-vs-ai", "AI vs AI watch game in progress (thinking state cycles)");
  try {
    await waitFor(`!document.getElementById("overlay-end").hidden`, "terminal overlay", 240000);
    await sleep(300);
    await shot("terminal", "end-of-game dialog after a full AI-vs-AI game");
  } catch {
    manifest.shots.push({ file: null, state: "terminal", viewport: null, note: "SKIPPED: watch game did not finish within 240s" });
  }
  // Genuine error state: same release page, WebAssembly disabled before
  // any page script runs, so the engine-load failure path renders.
  await cdp.send("Page.addScriptToEvaluateOnNewDocument", {
    source: "WebAssembly.instantiate = () => Promise.reject(new Error('wasm disabled for screenshot')); window.Worker = function () { throw new Error('worker disabled for screenshot'); };",
  });
  await cdp.send("Page.navigate", { url: pathToFileURL(releaseHtml).href });
  try {
    await waitFor(`!document.getElementById("btn-retry").hidden`, "error state", 15000);
    await shot("error", "engine failed to load: status text + Retry (WebAssembly blocked pre-boot)");
  } catch {
    manifest.shots.push({ file: null, state: "error", viewport: null, note: "SKIPPED: error state did not render" });
  }
  ws.close();
} finally {
  proc.kill();
}

// Arena frames from the actual release component (both orientations).
const { loadComponent } = await import("../arena/load-component.mjs");
const { createGame, commit, legalMoves, toWire } = await import("../../conformance/referee.js");
const wasmFiles = readdirSync(resolve(ROOT, "release")).filter((f) => f.endsWith(".wasm"));
if (wasmFiles.length !== 1) throw new Error(`expected exactly one release component, found ${wasmFiles.join(",")}`);
const compPath = resolve(ROOT, "release", wasmFiles[0]);
manifest.component = { file: wasmFiles[0], sha256: sha256(readFileSync(compPath)) };
const comp = await loadComponent(compPath, "screenshots");
let frame = null;
const game = comp.instantiate((w, h, rgba) => { frame = { w, h, rgba: Uint8Array.from(rgba) }; });
game.init({ seat: "red", difficulty: "medium", seed: 1 });
let snap = createGame("red");
const arenaShot = (name, flipped, progress, note) => {
  frame = null;
  game.render(toWire(snap), flipped, progress);
  if (!frame || frame.w !== 448 || frame.h !== 576) throw new Error(`bad arena frame for ${name}`);
  writeFileSync(join(OUT, name), encodePng(frame.rgba, frame.w, frame.h));
  manifest.shots.push({ file: name, state: `arena:${name}`, viewport: [448, 576], note });
  console.log(`shot ${name}`);
};
arenaShot("arena-opening.png", false, 1000, "settled opening, unflipped");
arenaShot("arena-opening-flipped.png", true, 1000, "settled opening, flipped");
// A few real plies (index 0 each time keeps it deterministic), then frames.
for (let i = 0; i < 12 && snap.status === "playing"; i++) {
  const legal = legalMoves(snap.board, snap.toPlay);
  const idx = game.chooseMove(toWire(snap), legal, 5000);
  snap = commit(snap, legal[idx]);
}
arenaShot("arena-midgame.png", false, 1000, "settled after 12 plies at 5k nodes");
arenaShot("arena-midgame-flipped.png", true, 1000, "same position, flipped");
arenaShot("arena-mid-animation.png", false, 500, "mid-animation interpolation of the last move");
arenaShot("arena-mid-animation-flipped.png", true, 500, "mid-animation, flipped");
const term = { ...snap, status: "won", winner: "red", reason: "den" };
const saved = snap;
snap = term;
arenaShot("arena-terminal.png", false, 1000, "terminal banner (synthetic won/den status on a real position)");
arenaShot("arena-terminal-flipped.png", true, 1000, "terminal banner, flipped");
snap = saved;

writeFileSync(join(OUT, "manifest.json"), `${JSON.stringify(manifest, null, 2)}\n`);
console.log(`manifest: ${manifest.shots.length} shots -> ${OUT}`);
