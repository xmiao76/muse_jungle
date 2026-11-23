// Single-file release page (release/index.html): no external references,
// embedded payloads hash-match the built artifacts, and the app boots and
// plays the opening on the EMBEDDED engine bytes (main-thread transport,
// the same fallback the page uses when a Blob worker is unavailable).
// Gated on the built artifacts; build_release.sh runs it after building.
import { test } from "node:test";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createApp } from "../../ui/js/main.js";
import { Sfx } from "../../ui/js/audio.js";
import { createWasmTransport } from "../../ui/js/wasm-transport.js";
import { createSingleTransport, decodeB64 } from "../../ui/js/single-main.js";
import { makeDocument, makeCanvas, APP_IDS } from "./stubs.mjs";
import { computeLayout } from "../../ui/js/layout.js";

const REPO = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
const HTML_PATH = join(REPO, "release", "index.html");
const ENGINE_PATH = join(REPO, "target", "hand", "wasm", "jungle_engine.wasm");
const sha256 = (buf) => createHash("sha256").update(buf).digest("hex");

function extractB64(html, name) {
  // globalThis.NAME = "chunk" +\n  "chunk"...;
  const start = html.indexOf(`globalThis.${name} =`);
  assert.ok(start >= 0, `${name} injected`);
  const end = html.indexOf(";", start);
  const expr = html.slice(start, end);
  const chunks = [...expr.matchAll(/"([A-Za-z0-9+/=]+)"/g)].map((m) => m[1]);
  assert.ok(chunks.length > 1, `${name} has payload chunks`);
  return decodeB64(chunks.join(""), (s) => Buffer.from(s, "base64").toString("binary"));
}

function extractJson(html, name) {
  const start = html.indexOf(`globalThis.${name} =`);
  assert.ok(start >= 0, `${name} injected`);
  const objStart = html.indexOf("{", start);
  const end = html.indexOf(";\n", objStart);
  return JSON.parse(html.slice(objStart, end));
}

test("single-file HTML: self-contained, payload hashes match artifacts", async (t) => {
  if (!existsSync(HTML_PATH)) {
    t.skip("release/index.html not built");
    return;
  }
  const html = readFileSync(HTML_PATH, "utf8");
  // No external references (the Arena upload URL is plain text, not a fetch).
  const refs = [...html.matchAll(/(?:src|href)\s*=\s*"(?!data:)([^"]+)"/g)].map((m) => m[1]);
  assert.deepEqual(refs, []);
  assert.ok(!html.includes('fetch("jungle_engine.wasm")'), "no engine fetch");
  assert.ok(html.includes("<style>"), "css inlined");

  const engineEmbedded = extractB64(html, "ENGINE_WASM_B64");
  if (existsSync(ENGINE_PATH)) {
    assert.equal(sha256(engineEmbedded), sha256(readFileSync(ENGINE_PATH)));
  }

  const arenaEmbedded = extractB64(html, "ARENA_WASM_B64");
  const info = extractJson(html, "ARENA_INFO");
  const wasmFiles = readdirSync(join(REPO, "release")).filter((f) => f.endsWith(".wasm"));
  assert.deepEqual(wasmFiles, [info.filename]);
  const componentBytes = readFileSync(join(REPO, "release", info.filename));
  assert.equal(sha256(arenaEmbedded), sha256(componentBytes));
  assert.equal(info.sha256, sha256(componentBytes), "injected SHA-256 is the file's");
  assert.equal(info.info.rulesId, "desktop-jungle-v2");
  assert.equal(info.info.githubUrl, "https://github.com/xmiao76/muse_jungle");
  assert.equal(info.info.model, "muse-wonder-full-1.0-contributor");
  assert.equal(info.info.codeAgent, "DeepSeek Harness");
  assert.equal(info.info.modelPlatform, "official");
  assert.equal(
    info.info.title,
    "Jungle — muse-wonder-full-1.0-contributor · DeepSeek Harness · official",
  );
  assert.equal(info.info.engineVersion, "0.3.0");

  // Boot the app on the embedded engine bytes and play the Red opening.
  globalThis.__jungleArenaInfo = { ...info, bytesB64: "stub" };
  try {
    const transport = await createWasmTransport({
      bytes: engineEmbedded,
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
    assert.ok(
      els["menu-info"].textContent.includes(`${info.info.title} ${info.info.gameVersion}`),
      "menu shows the component's composed title + game-version",
    );
    assert.match(els["menu-info"].textContent, /muse-wonder-full-1\.0-contributor/);
    assert.match(els["menu-info"].textContent, /Platform official/);
    assert.equal(els["github-link"].hidden, false);
    assert.equal(els["github-link"].href, info.info.githubUrl);
    assert.match(els["github-link"].textContent, /xmiao76\/muse_jungle/);
    assert.equal(els["arena-box"].hidden, false);
    assert.match(els["arena-info"].textContent, new RegExp(info.sha256));
    els["setup-difficulty"].value = "easy";
    els["setup-first"].value = "human";
    await els["btn-start"].fire("click");
    for (let i = 0; i < 12; i++) await new Promise((r) => setTimeout(r, 0));
    assert.equal(app.S.sideToMove, "BOTTOM", "Red opens");
    await app.onSquare(6, 6); // Red rat selects
    assert.ok(app.S.hints.length >= 1);
  } finally {
    delete globalThis.__jungleArenaInfo;
  }
});

test("generated single-file bundle executes and plays its opening", async (t) => {
  if (!existsSync(HTML_PATH)) {
    t.skip("release/index.html not built");
    return;
  }
  const html = readFileSync(HTML_PATH, "utf8");
  const startTag = '<script type="module">\n';
  const start = html.indexOf(startTag);
  const end = html.lastIndexOf("</script>");
  assert.ok(start >= 0 && end > start, "inline module script present");
  const script = html.slice(start + startTag.length, end);
  const execPath = join(REPO, "target", `single-bundle-exec-${process.pid}.mjs`);
  mkdirSync(join(REPO, "target"), { recursive: true });
  writeFileSync(execPath, script);

  const doc = makeDocument({ ...APP_IDS, "board-col": "div" });
  const { el: canvas } = makeCanvas([]);
  doc.els.board = canvas;
  doc.els["board-col"].clientWidth = 800;
  const keys = [
    "window", "document", "innerWidth", "innerHeight", "devicePixelRatio",
    "requestAnimationFrame", "addEventListener", "matchMedia",
    "__jungleTransport", "__jungleArenaInfo", "__jungleBackendNote",
    "ENGINE_WASM_B64", "ARENA_WASM_B64", "ARENA_INFO", "WORKER_SOURCE",
  ];
  const saved = new Map(keys.map((k) => [k, Object.getOwnPropertyDescriptor(globalThis, k)]));
  const ticks = async (n = 30) => {
    for (let i = 0; i < n; i++) await new Promise((r) => setTimeout(r, 0));
  };
  try {
    globalThis.window = globalThis;
    globalThis.document = doc;
    globalThis.innerWidth = 1280;
    globalThis.innerHeight = 800;
    globalThis.devicePixelRatio = 1;
    globalThis.requestAnimationFrame = () => 0;
    globalThis.addEventListener = () => {};
    globalThis.matchMedia = () => ({ matches: false });

    await import(`${pathToFileURL(execPath).href}?run=${Date.now()}`);
    await ticks(60);
    const els = doc.els;
    assert.match(els["menu-info"].textContent, /Jungle — muse-wonder-full-1\.0-contributor/);
    assert.equal(els["github-link"].href, "https://github.com/xmiao76/muse_jungle");
    assert.equal(els["arena-box"].hidden, false);
    assert.equal(globalThis.__jungleTransport.usingFallback, true, "Node has no Worker; generated bundle uses its embedded fallback");

    els["setup-difficulty"].value = "easy";
    els["setup-first"].value = "human";
    els["setup-aivai"].checked = false;
    await els["btn-start"].fire("click");
    await ticks(60);
    assert.equal(els["screen-game"].hidden, false);
    assert.match(els["turn-label"].textContent, /Red \(you\) to move/);

    // Generated bootstrap fit() lays out an 800x752 canvas.
    const L = computeLayout(800, 752);
    const center = (r, c) => ({ clientX: L.x + (c + 0.5) * L.sq, clientY: L.y + (r + 0.5) * L.sq });
    await canvas.fire("pointerdown", { button: 0, ...center(6, 6) });
    await ticks(20);
    await canvas.fire("pointerdown", { button: 0, ...center(5, 6) });
    await ticks(80);
    // Human-readable notation is shown; the wire move is kept in the title.
    assert.match(els["move-list"].textContent, /Rat g3-g4/);
    assert.match(els["move-list"].innerHTML, /title="6,6-5,6:RAT:0:0"/);
  } finally {
    for (const [key, desc] of saved) {
      if (desc) Object.defineProperty(globalThis, key, desc);
      else delete globalThis[key];
    }
    rmSync(execPath, { force: true });
  }
});

test("createSingleTransport falls back permanently when the worker times out", async () => {
  let fallbackCalls = 0;
  const transport = createSingleTransport({
    workerTransport: { invoke: () => new Promise(() => {}) }, // never answers
    getFallback: async () => ({
      invoke: async (m) => {
        fallbackCalls++;
        return { via: "fallback", m };
      },
    }),
    timeoutMs: 20,
  });
  assert.deepEqual(await transport.invoke("info", {}), { via: "fallback", m: "info" });
  assert.equal(transport.usingFallback, true);
  assert.deepEqual(await transport.invoke("status", {}), { via: "fallback", m: "status" });
  assert.equal(fallbackCalls, 2);
});

test("createSingleTransport queues calls behind one shared readiness probe", async () => {
  const calls = [];
  let releaseProbe;
  const probeGate = new Promise((resolve) => { releaseProbe = resolve; });
  let first = true;
  const transport = createSingleTransport({
    workerTransport: {
      invoke: async (m) => {
        calls.push(m);
        if (first) {
          first = false;
          await probeGate;
        }
        return { via: "worker", m };
      },
    },
    getFallback: async () => { throw new Error("fallback must not be built"); },
    timeoutMs: 1000,
  });
  const p1 = transport.invoke("newGame", {});
  const p2 = transport.invoke("status", {});
  await new Promise((r) => setTimeout(r, 10));
  assert.deepEqual(calls, ["info"], "only the probe is dispatched while undecided");
  releaseProbe();
  assert.deepEqual(await p1, { via: "worker", m: "newGame" });
  assert.deepEqual(await p2, { via: "worker", m: "status" });
  assert.deepEqual(calls, ["info", "newGame", "status"]);
});

test("createSingleTransport never replays a dispatched stateful call on fallback", async () => {
  let fallbackBuilds = 0;
  const transport = createSingleTransport({
    workerTransport: {
      invoke: async (m) => {
        if (m === "humanMove") throw new Error("worker died");
        return { via: "worker", m };
      },
    },
    getFallback: async () => {
      fallbackBuilds++;
      return { invoke: async () => ({ via: "fallback" }) };
    },
    timeoutMs: 1000,
    callTimeoutMs: 1000,
  });
  assert.deepEqual(await transport.invoke("newGame", {}), { via: "worker", m: "newGame" });
  await assert.rejects(() => transport.invoke("humanMove", {}), /worker died/);
  assert.equal(fallbackBuilds, 0);
  assert.equal(transport.usingFallback, false);
});

test("createSingleTransport surfaces a post-probe call timeout without fallback", async () => {
  let fallbackBuilds = 0;
  const transport = createSingleTransport({
    workerTransport: {
      invoke: (m) => (m === "aiMove" ? new Promise(() => {}) : Promise.resolve({ m })),
    },
    getFallback: async () => {
      fallbackBuilds++;
      return { invoke: async () => ({}) };
    },
    timeoutMs: 1000,
    callTimeoutMs: 20,
  });
  await assert.rejects(() => transport.invoke("aiMove", {}), /worker call timeout: aiMove/);
  assert.equal(fallbackBuilds, 0);
});

test("createSingleTransport uses the worker when it answers", async () => {
  const transport = createSingleTransport({
    workerTransport: { invoke: async (m) => ({ via: "worker", m }) },
    getFallback: async () => {
      throw new Error("fallback must not be built");
    },
    timeoutMs: 1000,
  });
  assert.deepEqual(await transport.invoke("info", {}), { via: "worker", m: "info" });
  assert.equal(transport.usingFallback, false);
});
