// Arena admission checklist (jungle_prompt.md) run locally against a
// release component. Usage:
//   node tools/check_admission.mjs [path/to.wasm] [--dump-frames[=dir]]
// Requires tools/bin/wasm-tools(.exe) (or wasm-tools on PATH) and
// tools/arena/node_modules (npm install in tools/arena).
// Writes target/arena-info.json { filename, sha256, size, info }.
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { basename, resolve } from "node:path";
import { deflateSync } from "node:zlib";
import { componentModuleName, releaseArtifact, ROOT } from "./arena/artifact.mjs";
import { loadComponent } from "./arena/load-component.mjs";
import {
  commit, createGame, legalMoves, sparseSnapshot, toWire,
} from "../conformance/referee.js";

const args = process.argv.slice(2);
const dumpArg = args.find((a) => a.startsWith("--dump-frames"));
const dumpDir = dumpArg
  ? resolve(ROOT, dumpArg.includes("=") ? dumpArg.split("=")[1] : "target/frames")
  : null;
const wasmPath = args.find((a) => !a.startsWith("--"))
  ? resolve(ROOT, args.find((a) => !a.startsWith("--")))
  : releaseArtifact().path;
const name = componentModuleName(wasmPath);

let passed = 0;
function check(label, cond, extra = "") {
  if (!cond) throw new Error(`ADMISSION FAIL [${label}] ${extra}`);
  passed++;
  console.log(`  ok ${label}${extra ? ` — ${extra}` : ""}`);
}

// ---- 1. Size, 2. Header, 3. Identity --------------------------------------
const bytes = readFileSync(wasmPath);
const sha256 = createHash("sha256").update(bytes).digest("hex");
check("1 size <= 24 MiB", bytes.length <= 25_165_824, `${bytes.length} bytes`);
check(
  "2 component preamble",
  bytes.subarray(0, 8).equals(Buffer.from([0x00, 0x61, 0x73, 0x6d, 0x0d, 0x00, 0x01, 0x00])),
);
console.log(`  ok 3 sha256 — ${sha256}`);

// ---- 4. Contract (wasm-tools component wit) --------------------------------
const wasmTools =
  [resolve(ROOT, "tools/bin/wasm-tools.exe"), resolve(ROOT, "tools/bin/wasm-tools")]
    .find(existsSync) || "wasm-tools";
const wit = execFileSync(wasmTools, ["component", "wit", wasmPath], { encoding: "utf8" });
const importLines = wit.split("\n").filter((l) => /^\s*import\s/.test(l));
const exportLines = wit.split("\n").filter((l) => /^\s*export\s/.test(l));
check("4 exactly one import (display)",
  importLines.length === 1 && importLines[0].includes("jungle:arena/display@1.0.0"),
  importLines.join("; "));
check("4 exactly one export (game)",
  exportLines.length === 1 && exportLines[0].includes("jungle:arena/game@1.0.0"),
  exportLines.join("; "));
check("4 no WASI", !/wasi/i.test(wit));
const normalizeWit = (text) =>
  text
    .replace(/\r\n?/g, "\n")
    .split("\n")
    .map((line) => line.trimEnd())
    .join("\n")
    .trimEnd() + "\n";
// Golden expanded world generated with the pinned wasm-tools from a
// component built from wit/jungle.wit. The .txt extension is deliberate:
// a second .wit file in this directory would be parsed as part of the
// package by wit-bindgen. Regenerate deliberately only when the contract
// itself changes:
//   tools/bin/wasm-tools component wit release/<file>.wasm > wit/expected-world.txt
const expectedWit = readFileSync(resolve(ROOT, "wit", "expected-world.txt"), "utf8");
check(
  "4 exact expanded WIT world",
  normalizeWit(wit) === normalizeWit(expectedWit),
  "regenerate wit/expected-world.txt only for an intentional contract change",
);

// ---- 5. Transpilation --------------------------------------------------------
const t0 = Date.now();
const load = await loadComponent(wasmPath, name);
const transpileMs = Date.now() - t0;
check("5 jco transpiles < 30s", transpileMs < 30_000, `${transpileMs}ms (incl. instantiate prep)`);
check("3 loader sha matches", load.sha256 === sha256);

// ---- PNG dump helper (zlib, no deps) -----------------------------------------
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
  let c = 0xffffffff;
  for (const b of buf) c = CRC_TABLE[(c ^ b) & 0xff] ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
}
function png(rgba, w, h) {
  const chunk = (type, data) => {
    const len = Buffer.alloc(4);
    len.writeUInt32BE(data.length);
    const td = Buffer.concat([Buffer.from(type, "ascii"), data]);
    const crc = Buffer.alloc(4);
    crc.writeUInt32BE(crc32(td));
    return Buffer.concat([len, td, crc]);
  };
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(w, 0); ihdr.writeUInt32BE(h, 4);
  ihdr[8] = 8; ihdr[9] = 6; // 8-bit RGBA
  const raw = Buffer.alloc(h * (1 + w * 4));
  for (let y = 0; y < h; y++) {
    raw.set(rgba.subarray(y * w * 4, (y + 1) * w * 4), y * (1 + w * 4) + 1);
  }
  return Buffer.concat([
    Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]),
    chunk("IHDR", ihdr), chunk("IDAT", deflateSync(raw)), chunk("IEND", Buffer.alloc(0)),
  ]);
}

// ---- 6+7. Metadata & smoke ---------------------------------------------------
function frameCollector() {
  const frames = [];
  return {
    frames,
    onPresent(w, h, rgba) {
      frames.push({ w, h, rgba: Uint8Array.from(rgba) });
    },
  };
}
function assertFrame(f, label) {
  check(`${label}: 448x576`, f.w === 448 && f.h === 576, `${f.w}x${f.h}`);
  check(`${label}: exactly 1032192 bytes`, f.rgba.length === 1_032_192, `${f.rgba.length}`);
  let opaque = true;
  for (let i = 3; i < f.rgba.length; i += 4) if (f.rgba[i] !== 255) { opaque = false; break; }
  check(`${label}: all alpha 255`, opaque);
}

const col1 = frameCollector();
const inst = load.instantiate(col1.onPresent);
const info = inst.info();
check("6 rules-id exact", info.rulesId === "desktop-jungle-v2", JSON.stringify(info.rulesId));
check("6 rules-digest exact",
  info.rulesDigest === "a457bbc009e975a9eafe5ff1f8fa40ca2548f2a689b121c8c4ed99dd0f3fdc57");
check("6 model-platform field present (string, may be empty)",
  typeof info.modelPlatform === "string", JSON.stringify(info.modelPlatform));
// Required shape mirrors the Arena loader: the game's public GitHub repo.
check("6 github-url is a GitHub repository URL",
  typeof info.githubUrl === "string" &&
  /^https:\/\/github\.com\/[A-Za-z0-9](?:[A-Za-z0-9-]*[A-Za-z0-9])?\/[A-Za-z0-9._-]+\/?$/.test(info.githubUrl),
  JSON.stringify(info.githubUrl));
for (const [k, v] of Object.entries(info)) {
  if (k !== "engineVersion" && k !== "modelPlatform") check(`6 metadata ${k} non-empty`, typeof v === "string" && v.length > 0);
  check(`6 metadata ${k} <= 160 chars, no controls`,
    typeof v === "string" && v.length <= 160 && !/[\u0000-\u001f\u007f]/.test(v));
}
console.log("  info:", info);

inst.init({ seat: "red", difficulty: "medium", seed: 1 });
const opening = createGame("red");
const openingWire = toWire(opening);
const openingLegal = legalMoves(opening.board, "red");
const tMove = Date.now();
const idx = inst.chooseMove(openingWire, openingLegal, 1_000);
check("7 opening choose-move with 1000 nodes in 0..23",
  Number.isInteger(idx) && idx >= 0 && idx <= 23, `idx=${idx} in ${Date.now() - tMove}ms`);
check("7 render does not present before called", col1.frames.length === 0);
inst.render(openingWire, false, 1000);
check("7 render unflipped presents exactly once", col1.frames.length === 1);
assertFrame(col1.frames[0], "7 opening unflipped");
inst.render(openingWire, true, 1000);
check("7 render flipped presents exactly once", col1.frames.length === 2);
assertFrame(col1.frames[1], "7 opening flipped");
check("flip changes the view",
  !Buffer.from(col1.frames[0].rgba).equals(Buffer.from(col1.frames[1].rgba)));
const idxAfterRenders = inst.chooseMove(openingWire, openingLegal, 1_000);
check("deterministic after renders", idxAfterRenders === idx);

// Second instance: identical choice and settled bytes (isolation).
const col2 = frameCollector();
const inst2 = load.instantiate(col2.onPresent);
inst2.init({ seat: "red", difficulty: "medium", seed: 1 });
const idx2 = inst2.chooseMove(openingWire, openingLegal, 1_000);
check("deterministic in second instance", idx2 === idx);
inst2.render(openingWire, false, 1000);
check("settled frame identical across instances",
  Buffer.from(col2.frames[0].rgba).equals(Buffer.from(col1.frames[0].rgba)));

// Progress / seek / jump / terminal renders.
const after1 = commit(opening, openingLegal[0]);
const col3 = frameCollector();
const inst3 = load.instantiate(col3.onPresent);
inst3.init({ seat: "blue", difficulty: "medium", seed: 1 });
inst3.render(toWire(after1), false, 500);
inst3.render(toWire(after1), false, 1000);
check("progress frames present once each", col3.frames.length === 2);
assertFrame(col3.frames[0], "progress 500");
check("mid-animation differs from settled",
  !Buffer.from(col3.frames[0].rgba).equals(Buffer.from(col3.frames[1].rgba)));
const jumpSnap = sparseSnapshot({ 21: "red:tiger", 24: "blue:dog", 0: "blue:rat", 62: "red:lion" });
const jumped = commit(jumpSnap, { src: 21, dst: 24 });
inst3.render(toWire(jumped), false, 1000);
assertFrame(col3.frames[2], "jump-capture settled");
const denSnap = sparseSnapshot({ 2: "red:cat", 0: "blue:rat" }, { noCapturePlies: 99 });
const terminal = commit(denSnap, { src: 2, dst: 3 });
inst3.render(toWire(terminal), false, 1000);
inst3.render(toWire(terminal), true, 1000);
assertFrame(col3.frames[3], "terminal (den win)");

// Runtime scale: 20k well under 1s, 500k Hard within the 5s deadline (Node).
const col4 = frameCollector();
const inst4 = load.instantiate(col4.onPresent);
inst4.init({ seat: "red", difficulty: "hard", seed: 20261120 });
let t = Date.now();
const i20 = inst4.chooseMove(openingWire, openingLegal, 20_000);
const ms20 = Date.now() - t;
check("20k nodes < 1s (Node)", ms20 < 1000 && i20 >= 0 && i20 <= 23, `${ms20}ms idx=${i20}`);
t = Date.now();
const i500 = inst4.chooseMove(openingWire, openingLegal, 500_000);
const ms500 = Date.now() - t;
check("500k nodes < 5s (Node)", ms500 < 5000 && i500 >= 0 && i500 <= 23, `${ms500}ms idx=${i500}`);

if (dumpDir) {
  mkdirSync(dumpDir, { recursive: true });
  const dumps = {
    "opening.png": col1.frames[0],
    "opening-flipped.png": col1.frames[1],
    "progress-500.png": col3.frames[0],
    "jump-capture.png": col3.frames[2],
    "terminal.png": col3.frames[3],
  };
  for (const [file, f] of Object.entries(dumps)) {
    writeFileSync(resolve(dumpDir, file), png(f.rgba, f.w, f.h));
  }
  console.log(`  frames written to ${dumpDir}`);
}

mkdirSync(resolve(ROOT, "target"), { recursive: true });
const arenaInfo = {
  filename: basename(wasmPath),
  sha256,
  size: bytes.length,
  info,
};
writeFileSync(resolve(ROOT, "target", "arena-info.json"), JSON.stringify(arenaInfo, null, 2) + "\n");
if (resolve(wasmPath) === releaseArtifact().path) {
  // Committed beside the canonical component so clean-checkout web builds
  // can verify and serve the download without recreating admissions state.
  writeFileSync(resolve(ROOT, "release", "arena-info.json"), JSON.stringify(arenaInfo, null, 2) + "\n");
}
console.log(`ADMISSION PASS (${passed} checks) ${basename(wasmPath)} sha256=${sha256}`);
