// Transpile the release + fixture components for the browser conformance
// host into conformance/gen/ (gitignored). Async instantiation: the host
// fetches core modules (main-thread sync compile is size-limited).
import { existsSync } from "node:fs";
import { relative, resolve } from "node:path";
import { releaseArtifact, ROOT } from "./arena/artifact.mjs";
import { transpileToDir } from "./arena/load-component.mjs";

const release = releaseArtifact();
const targets = [
  [release.path, release.moduleName],
  [resolve(ROOT, "target/fixture/jungle-fixture.wasm"), "jungle-fixture"],
];
for (const [wasm, name] of targets) {
  if (!existsSync(wasm)) {
    throw new Error(`missing ${relative(ROOT, wasm)} — run sh tools/build_arena.sh first`);
  }
  const out = resolve(ROOT, "conformance/gen", name);
  await transpileToDir(wasm, out, name, "async");
  console.log(`${name}: ${relative(ROOT, wasm)} -> conformance/gen/${name}/`);
}
