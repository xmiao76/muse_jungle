// Central release-artifact resolution: the Arena component version lives
// in arena/Cargo.toml and nowhere else. Kept dependency-free (unlike
// load-component.mjs, which imports jco) so tests and build scripts can
// resolve the release filename even when tools/arena/node_modules is absent.
import { readFileSync } from "node:fs";
import { basename, dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

export const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");

export function arenaVersion(root = ROOT) {
  const toml = readFileSync(resolve(root, "arena", "Cargo.toml"), "utf8");
  const match = toml.match(/^version\s*=\s*"([^"]+)"/m);
  if (!match) throw new Error("arena/Cargo.toml: package version not found");
  return match[1];
}

export function releaseArtifact(root = ROOT) {
  const version = arenaVersion(root);
  const filename = `jungle-muse-${version}.wasm`;
  return {
    version,
    filename,
    path: resolve(root, "release", filename),
    // jco module/file base name used by loaders.hosts.
    moduleName: "jungle-muse",
  };
}

export function componentModuleName(wasmPath) {
  return basename(wasmPath, ".wasm").replace(/[^a-zA-Z0-9_-]/g, "-");
}
