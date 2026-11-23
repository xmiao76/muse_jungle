// Central release-artifact resolution: the Arena component version lives
// in arena/Cargo.toml and the release identity in arena/src/identity.rs,
// nowhere else. Kept dependency-free (unlike load-component.mjs, which
// imports jco) so tests and build scripts can resolve the identity-derived
// release filename even when tools/arena/node_modules is absent.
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

function identityConstant(source, name) {
  const match = source.match(new RegExp(`pub const ${name}: &str = "([^"]*)";`));
  if (!match) throw new Error(`arena/src/identity.rs: ${name} string constant not found`);
  return match[1];
}

/** The platform segment named in title/filename: empty and `official` omit it. */
export function namedPlatform(modelPlatform) {
  const platform = String(modelPlatform ?? "").trim();
  return platform && platform !== "official" ? platform : "";
}

/** The identity constants from arena/src/identity.rs, the one source. */
export function releaseIdentity(root = ROOT) {
  const source = readFileSync(resolve(root, "arena", "src", "identity.rs"), "utf8");
  const model = identityConstant(source, "MODEL").trim();
  const codeAgent = identityConstant(source, "CODE_AGENT").trim();
  const modelPlatform = identityConstant(source, "MODEL_PLATFORM").trim();
  const githubUrl = identityConstant(source, "GITHUB_URL").trim();
  const named = namedPlatform(modelPlatform);
  const title = named
    ? `${model} · ${codeAgent} · ${named}`
    : `${model} · ${codeAgent}`;
  return { model, codeAgent, modelPlatform, githubUrl, title };
}

/** Brief slug rule: lowercase; non-[a-z0-9] runs collapse to one hyphen. */
export function slugifySegment(segment) {
  return String(segment)
    .trim()
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+|-+$/g, "");
}

export function releaseFilename(identity, version) {
  const parts = [
    slugifySegment(identity.model),
    slugifySegment(identity.codeAgent),
    slugifySegment(namedPlatform(identity.modelPlatform)),
  ].filter(Boolean);
  return `${parts.join("-")}-${version}.wasm`;
}

export function releaseArtifact(root = ROOT) {
  const version = arenaVersion(root);
  const identity = releaseIdentity(root);
  const filename = releaseFilename(identity, version);
  return {
    version,
    identity,
    title: identity.title,
    filename,
    path: resolve(root, "release", filename),
    // jco module/file base name used by loaders/hosts (internal, stable).
    moduleName: "jungle-muse",
  };
}

export function componentModuleName(wasmPath) {
  return basename(wasmPath, ".wasm").replace(/[^a-zA-Z0-9_-]/g, "-");
}
