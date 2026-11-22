// Node-side component loader: transpiles a Component Model .wasm with jco
// (@bytecodealliance/jco-transpile, pinned in this folder's package.json)
// into target/jco/<name>-<hash>/ and instantiates it with a caller-supplied
// jungle:arena/display@1.0.0 `present`. Used by tools/check_admission.mjs
// and tests/arena/*. Tests may skip when node_modules is absent.
import { transpile } from "@bytecodealliance/jco-transpile";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { dirname, resolve, sep } from "node:path";
import { pathToFileURL } from "node:url";
import { ROOT } from "./artifact.mjs";

export { ROOT, releaseArtifact } from "./artifact.mjs";

function assertInsideDir(dir, p, label) {
  const inside = p === dir || p.startsWith(dir + sep);
  if (!inside) throw new Error(`${label} escapes output dir: ${p}`);
  return p;
}

export function writeTranspiledFiles(files, dir) {
  const base = resolve(dir);
  for (const [name, bytes] of Object.entries(files)) {
    const p = assertInsideDir(base, resolve(base, name), `transpiled file ${name}`);
    mkdirSync(dirname(p), { recursive: true });
    writeFileSync(p, bytes);
  }
}

/** Transpile `wasmPath` into `outDir` (always fresh). Returns {files, imports, exports}. */
export async function transpileToDir(wasmPath, outDir, name, instantiation = "sync") {
  const out = await transpile(wasmPath, { name, instantiation });
  writeTranspiledFiles(out.files, outDir);
  return out;
}

/**
 * Load a component for synchronous Node use.
 * Returns { sha256, bytes, instantiate(onPresent) -> gameExports, transpileInfo }.
 * Each instantiate() call creates a fresh, isolated instance.
 */
export async function loadComponent(wasmPath, name) {
  if (!/^[A-Za-z0-9_-]+$/.test(name)) throw new Error(`invalid component cache name ${name}`);
  const bytes = readFileSync(wasmPath);
  const sha256 = createHash("sha256").update(bytes).digest("hex");
  const dir = resolve(ROOT, "target", "jco", `${name}-${sha256.slice(0, 12)}`);
  const jsPath = resolve(dir, `${name}.js`);
  const marker = resolve(dir, ".complete");
  let info = null;
  if (!existsSync(marker)) {
    // Concurrent shard processes may load the same component. Transpile into
    // a private directory and publish it with one rename, so no reader can
    // ever observe a half-written core module.
    const tmp = `${dir}.tmp-${process.pid}-${Date.now()}`;
    info = await transpileToDir(wasmPath, tmp, name, "sync");
    writeFileSync(resolve(tmp, ".complete"), "");
    try {
      if (existsSync(dir) && !existsSync(marker)) rmSync(dir, { recursive: true, force: true });
      renameSync(tmp, dir);
    } catch {
      // Another process published first; its copy is complete. Drop ours.
      rmSync(tmp, { recursive: true, force: true });
      if (!existsSync(marker)) throw new Error(`could not publish transpiled component to ${dir}`);
    }
  }
  const mod = await import(pathToFileURL(jsPath).href);
  const coreCache = new Map();
  function getCoreModule(path) {
    const p = assertInsideDir(dir, resolve(dir, path), `core module path ${path}`);
    if (!coreCache.has(p)) coreCache.set(p, new WebAssembly.Module(readFileSync(p)));
    return coreCache.get(p);
  }
  function instantiate(onPresent) {
    const display = {
      present(width, height, rgba) {
        onPresent(width, height, rgba);
      },
    };
    const root = mod.instantiate(getCoreModule, {
      // Generated glue keys the import by the unversioned name; the
      // versioned alias keeps the d.ts ImportObject shape satisfied too.
      "jungle:arena/display@1.0.0": display,
      "jungle:arena/display": display,
    });
    return root["jungle:arena/game@1.0.0"] || root.game;
  }
  return { sha256, bytes, instantiate, transpileInfo: info, dir };
}
