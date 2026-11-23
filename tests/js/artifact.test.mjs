// Release identity resolution: filename/title derive from the one Rust
// identity module (arena/src/identity.rs) plus the arena crate version.
import { test } from "node:test";
import assert from "node:assert/strict";
import {
  namedPlatform, releaseArtifact, releaseFilename, releaseIdentity, slugifySegment,
} from "../../tools/arena/artifact.mjs";

test("slugify follows the brief's segment rule", () => {
  assert.equal(slugifySegment(" Claude-Opus-5.5 "), "claude-opus-5-5");
  assert.equal(slugifySegment("A + B/C__D"), "a-b-c-d");
  assert.equal(slugifySegment("--1050--"), "1050");
  assert.equal(slugifySegment(" + "), "");
  assert.equal(namedPlatform("  official "), "");
  assert.equal(namedPlatform(""), "");
  assert.equal(namedPlatform(" SomeProvider "), "SomeProvider");
  assert.equal(
    releaseFilename(
      { model: "Claude-Opus-5.5", codeAgent: "ClaudeCode", modelPlatform: "official" },
      "1.1.0",
    ),
    "claude-opus-5-5-claudecode-1.1.0.wasm",
  );
  assert.equal(
    releaseFilename(
      { model: "Claude-Opus-5.5", codeAgent: "ClaudeCode", modelPlatform: "SomeProvider" },
      "1.1.0",
    ),
    "claude-opus-5-5-claudecode-someprovider-1.1.0.wasm",
  );
  assert.equal(
    releaseFilename({ model: "M", codeAgent: "A", modelPlatform: "" }, "1.2.0"),
    "m-a-1.2.0.wasm",
  );
});

test("release artifact derives from the selected identity", () => {
  const identity = releaseIdentity();
  assert.deepEqual(identity, {
    model: "muse-wonder-full-1.0-contributor",
    codeAgent: "DeepSeek Harness",
    modelPlatform: "official",
    githubUrl: "https://github.com/xmiao76/muse_jungle",
    title: "muse-wonder-full-1.0-contributor · DeepSeek Harness",
  });
  const artifact = releaseArtifact();
  assert.equal(artifact.version, "1.2.0");
  assert.equal(artifact.title, identity.title);
  assert.equal(
    artifact.filename,
    "muse-wonder-full-1-0-contributor-deepseek-harness-1.2.0.wasm",
  );
  assert.ok(artifact.path.endsWith(artifact.filename));
});
