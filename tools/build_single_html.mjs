// Build release/index.html: the whole standalone game in ONE file that
// opens via file:// (no server, no network, no sibling files).
//
//   node tools/build_single_html.mjs
//
// Node stdlib only. The repo's ES modules use a uniform style (single-line
// named imports, `export const|class|function` only), so bundling is a
// mechanical concatenation: import lines are dropped, `export` prefixes
// stripped, and everything shares one scope. The bundler FAILS LOUDLY if
// that stops being true (surviving import/export/dynamic import, name
// collisions, `</script>` in source) and syntax-checks its output.
// The page embeds BOTH binaries: the core engine wasm (for play) and the
// exact release component bytes (for the Download Arena .wasm action).
// Requires target/hand/wasm/jungle_engine.wasm, release/*.wasm and
// target/arena-info.json (run tools/build_wasm.sh + tools/build_arena.sh).
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, readFileSync, readdirSync, writeFileSync, mkdirSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const read = (p) => readFileSync(resolve(ROOT, p), "utf8");
const sha256 = (buf) => createHash("sha256").update(buf).digest("hex");

function transformModule(relPath) {
  const src = read(relPath);
  const out = [];
  const imports = [];
  const exports = [];
  for (const line of src.split("\n")) {
    if (/^\s*import\s/.test(line)) {
      const m = line.match(/^\s*import\s+\{([^}]*)\}\s+from\s+["']\.\/([^"']+)["'];?\s*$/);
      if (!m) {
        throw new Error(`${relPath}: unsupported import form: ${line}`);
      }
      const names = m[1]
        .split(",")
        .map((part) => part.trim())
        .filter(Boolean);
      if (names.some((part) => /\s+as\s+/.test(part))) {
        throw new Error(`${relPath}: aliased imports are not bundleable: ${line}`);
      }
      imports.push({ file: m[2], names });
      continue; // names come from the shared bundle scope
    }
    const exported = line.match(
      /^export\s+(?:const|let|var|class|function|async\s+function)\s+([A-Za-z_$][\w$]*)/,
    );
    if (exported) exports.push(exported[1]);
    const stripped = line.replace(
      /^export\s+(?=(const|let|var|class|function|async\s+function)\b)/,
      "",
    );
    out.push(stripped);
  }
  const code = out.join("\n");
  if (/^\s*export\b/m.test(code)) throw new Error(`${relPath}: surviving export statement`);
  if (/\bimport\s*\(/.test(code)) throw new Error(`${relPath}: dynamic import() not bundleable`);
  if (/<\/script/i.test(code)) throw new Error(`${relPath}: contains </script>`);
  return { code, imports, exports };
}

function topLevelNames(code, relPath, into) {
  for (const m of code.matchAll(/^(?:const|let|var|class|function|async\s+function)\s+([A-Za-z_$][\w$]*)/gm)) {
    const name = m[1];
    if (into.has(name)) {
      throw new Error(`top-level name collision: ${name} in ${into.get(name)} and ${relPath}`);
    }
    into.set(name, relPath);
  }
}

function bundle(relPaths, label) {
  const names = new Map();
  const transformed = relPaths.map((p) => {
    if (typeof p === "object") return { path: "(entry)", code: p.raw, imports: [], exports: [] };
    return { path: p, ...transformModule(p) };
  });
  const byFile = new Map(
    transformed
      .filter((m) => m.path !== "(entry)")
      .map((m) => [m.path.split("/").pop(), m]),
  );
  for (const mod of transformed) {
    for (const imp of mod.imports) {
      const target = byFile.get(imp.file);
      if (!target) {
        throw new Error(`${mod.path}: imports ${imp.file}, which is not in the ${label} bundle`);
      }
      for (const name of imp.names) {
        if (!target.exports.includes(name)) {
          throw new Error(`${mod.path}: imports { ${name} } from ${imp.file}, but it does not export it`);
        }
      }
    }
  }
  const sections = transformed.map((mod) => {
    if (mod.path !== "(entry)") topLevelNames(mod.code, mod.path, names);
    return `// ----- ${label}: ${mod.path} -----\n${mod.code}`;
  });
  return sections.join("\n");
}

function assertBundleCoverage() {
  const included = new Set([
    "theme.js", "coords.js", "layout.js", "pieces.js", "notation.js", "renderer.js", "audio.js",
    "client.js", "wasm-transport.js", "worker-client.js", "main.js",
    "single-main.js", "bootstrap.js", "worker-handler.js", "single-worker-shell.js",
  ]);
  const explicitlyExcluded = new Set([
    "web-main.js", // hosted entry: fetch + real worker; single-main replaces it
    "worker.js", // hosted worker shell; single-worker-shell replaces it
  ]);
  const actual = readdirSync(resolve(ROOT, "ui/js")).filter((f) => f.endsWith(".js"));
  for (const file of actual) {
    if (!included.has(file) && !explicitlyExcluded.has(file)) {
      throw new Error(`ui/js/${file} is neither bundled nor explicitly excluded in build_single_html.mjs`);
    }
  }
}

function syntaxCheck(code, file) {
  const p = resolve(ROOT, "target", file);
  mkdirSync(dirname(p), { recursive: true });
  writeFileSync(p, code);
  execFileSync(process.execPath, ["--check", p], { stdio: "inherit" });
}

function jsStringChunks(s) {
  const chunks = [];
  for (let i = 0; i < s.length; i += 120) chunks.push(JSON.stringify(s.slice(i, i + 120)));
  return chunks.join(" +\n  ");
}

function jsonForInlineScript(value) {
  return JSON.stringify(value)
    .replaceAll("<", "\\u003c")
    .replaceAll(">", "\\u003e")
    .replaceAll("&", "\\u0026");
}

// ---- inputs ---------------------------------------------------------------
const enginePath = resolve(ROOT, "target/hand/wasm/jungle_engine.wasm");
if (!existsSync(enginePath)) throw new Error("missing engine wasm — run sh tools/build_wasm.sh");
const arenaInfoPath = resolve(ROOT, "target/arena-info.json");
if (!existsSync(arenaInfoPath)) throw new Error("missing target/arena-info.json — run sh tools/build_arena.sh");
const arenaInfo = JSON.parse(readFileSync(arenaInfoPath, "utf8"));
const componentPath = resolve(ROOT, "release", arenaInfo.filename);
if (!existsSync(componentPath)) throw new Error(`missing release component ${arenaInfo.filename}`);
const engineBytes = readFileSync(enginePath);
const componentBytes = readFileSync(componentPath);
if (sha256(componentBytes) !== arenaInfo.sha256) {
  throw new Error("arena-info.json is stale: sha256 does not match the release component (rerun build_arena.sh)");
}

// ---- bundles ---------------------------------------------------------------
assertBundleCoverage();
const workerBundle = bundle(
  ["ui/js/wasm-transport.js", "ui/js/worker-handler.js", "ui/js/single-worker-shell.js"],
  "worker",
);
syntaxCheck(workerBundle, "single-worker-check.js");

const mainBundle = bundle(
  [
    "ui/js/theme.js",
    "ui/js/coords.js",
    "ui/js/layout.js",
    "ui/js/pieces.js",
    "ui/js/notation.js",
    "ui/js/renderer.js",
    "ui/js/audio.js",
    "ui/js/client.js",
    "ui/js/wasm-transport.js",
    "ui/js/worker-client.js",
    "ui/js/main.js",
    "ui/js/single-main.js",
    { raw: "setupSingleFile();" },
    "ui/js/bootstrap.js",
  ],
  "main",
);
syntaxCheck(mainBundle, "single-bundle-check.mjs");
if (/fetch\s*\(/.test(mainBundle)) throw new Error("main bundle must not fetch (file://)");

const injections =
  `globalThis.ENGINE_WASM_B64 = ${jsStringChunks(engineBytes.toString("base64"))};\n` +
  `globalThis.ARENA_WASM_B64 = ${jsStringChunks(componentBytes.toString("base64"))};\n` +
  `globalThis.ARENA_INFO = ${jsonForInlineScript(arenaInfo)};\n` +
  `globalThis.WORKER_SOURCE = ${jsonForInlineScript(workerBundle)};\n`;
if (/<\/script/i.test(injections)) throw new Error("injected globals contain </script>");

// ---- assemble HTML ----------------------------------------------------------
let html = read("ui/index.html");
const css = read("ui/css/style.css");
if (/<\/style/i.test(css)) throw new Error("css contains </style>");
const linkTag = `<link rel="stylesheet" href="css/style.css">`;
if (!html.includes(linkTag)) throw new Error("index.html stylesheet link not found");
html = html.replace(linkTag, () => `<style>\n${css}\n</style>`);
const scriptTag = `<script type="module" src="js/bootstrap.js"></script>`;
if (!html.includes(scriptTag)) throw new Error("index.html bootstrap script not found");
html = html.replace(
  scriptTag,
  () => `<script type="module">\n${injections}${mainBundle}\n</script>`,
);
const external = [...html.matchAll(/(?:src|href)\s*=\s*"(?!data:)([^"]+)"/g)].map((m) => m[1]);
if (external.length) throw new Error(`single-file HTML has external references: ${external.join(", ")}`);

const outPath = resolve(ROOT, "release/index.html");
writeFileSync(outPath, html);
console.log(`release/index.html: ${Buffer.byteLength(html)} bytes`);
console.log(`  engine wasm   ${engineBytes.length} bytes sha256=${sha256(engineBytes)}`);
console.log(`  component     ${componentBytes.length} bytes sha256=${sha256(componentBytes)} (${arenaInfo.filename})`);
console.log(`  modules: ${readdirSync(resolve(ROOT, "ui/js")).length} files in ui/js, bundles syntax-checked`);
