// Print release-identity values derived from arena/src/identity.rs for
// shell build scripts:
//   node tools/arena/release-filename.mjs           -> release filename
//   node tools/arena/release-filename.mjs --title   -> composed title
//   node tools/arena/release-filename.mjs --version -> game version
import { releaseArtifact } from "./artifact.mjs";

const artifact = releaseArtifact();
if (process.argv.includes("--title")) {
  console.log(artifact.title);
} else if (process.argv.includes("--version")) {
  console.log(artifact.version);
} else {
  console.log(artifact.filename);
}
