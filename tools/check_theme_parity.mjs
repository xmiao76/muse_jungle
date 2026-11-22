// Fail the release if design tokens drift between the three mirrors:
// ui/js/theme.js (canonical hex), ui/css/style.css (custom properties),
// arena/src/theme.rs (RGB triples).
//   node tools/check_theme_parity.mjs
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const read = (p) => readFileSync(resolve(ROOT, p), "utf8");

// [theme.js key, css variable, theme.rs const]
const TOKENS = [
  ["felt", "--felt", "FELT"], ["feltDark", "--felt-dark", "FELT_DARK"],
  ["walnut", "--walnut", "WALNUT"], ["frame", "--frame", "FRAME"],
  ["cream", "--cream", "CREAM"], ["face", "--face", "FACE"],
  ["ink", "--ink", "INK"], ["gold", "--gold", "GOLD"],
  ["landA", "--land-a", "LAND_A"], ["landB", "--land-b", "LAND_B"],
  ["river", "--river", "RIVER"], ["riverDeep", "--river-deep", "RIVER_DEEP"],
  ["riverLine", "--river-line", "RIVER_LINE"], ["trap", "--trap", "TRAP"],
  ["trapMark", "--trap-mark", "TRAP_MARK"], ["den", "--den", "DEN"],
  ["denLine", "--den-line", "DEN_LINE"], ["grid", "--grid", "GRID"],
  ["blue", "--blue", "BLUE"], ["blueDark", "--blue-dark", "BLUE_DARK"],
  ["red", "--red", "RED"], ["redDark", "--red-dark", "RED_DARK"],
  ["select", "--select", "SELECT"], ["capture", "--capture", "CAPTURE"],
  ["badgeText", "--badge-text", "BADGE_TEXT"], ["band", "--band", "BAND"],
  ["error", "--error", "ERROR"], ["focus", "--focus", "FOCUS"],
];

const hexToRgb = (hex) => {
  const m = /^#([0-9a-f]{6})$/i.exec(hex.trim());
  if (!m) return null;
  const n = parseInt(m[1], 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
};

const js = read("ui/js/theme.js");
const css = read("ui/css/style.css");
const rs = read("arena/src/theme.rs");

let failures = 0;
for (const [key, cssVar, rsConst] of TOKENS) {
  const jsM = new RegExp(`\\b${key}:\\s*"(#[0-9a-fA-F]{6})"`).exec(js);
  const cssM = new RegExp(`${cssVar.replace(/-/g, "\\-")}:\\s*(#[0-9a-fA-F]{6})`).exec(css);
  const rsM = new RegExp(`pub const ${rsConst}: Rgb = \\[(\\d+), (\\d+), (\\d+)\\]`).exec(rs);
  if (!jsM) { console.error(`theme.js: missing ${key}`); failures++; continue; }
  const want = hexToRgb(jsM[1]);
  if (!cssM) { console.error(`style.css: missing ${cssVar}`); failures++; }
  else if (JSON.stringify(hexToRgb(cssM[1])) !== JSON.stringify(want)) {
    console.error(`style.css: ${cssVar}=${cssM[1]} != theme.js ${key}=${jsM[1]}`); failures++;
  }
  if (!rsM) { console.error(`theme.rs: missing ${rsConst}`); failures++; }
  else {
    const got = [Number(rsM[1]), Number(rsM[2]), Number(rsM[3])];
    if (JSON.stringify(got) !== JSON.stringify(want)) {
      console.error(`theme.rs: ${rsConst}=[${got}] != theme.js ${key}=${jsM[1]} ([${want}])`); failures++;
    }
  }
}

if (failures) {
  console.error(`theme parity: ${failures} drift(s)`);
  process.exit(1);
}
console.log(`theme parity: ${TOKENS.length} tokens agree across theme.js, style.css, theme.rs`);
