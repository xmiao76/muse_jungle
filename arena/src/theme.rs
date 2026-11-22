//! Design tokens mirrored from `ui/js/theme.js` (hex there is canonical).
//! `tools/check_theme_parity.mjs` fails the release if these RGB triples,
//! the JS tokens, or the CSS custom properties drift apart.

pub type Rgb = [u8; 3];

pub const FELT: Rgb = [30, 70, 50]; // #1e4632
pub const FELT_DARK: Rgb = [22, 54, 38]; // #163626
pub const WALNUT: Rgb = [90, 61, 36]; // #5a3d24
pub const FRAME: Rgb = [74, 49, 32]; // #4a3120
pub const CREAM: Rgb = [243, 234, 211]; // #f3ead3
pub const FACE: Rgb = [245, 237, 217]; // #f5edd9
pub const INK: Rgb = [36, 26, 16]; // #241a10
pub const GOLD: Rgb = [217, 182, 74]; // #d9b64a
pub const LAND_A: Rgb = [65, 128, 74]; // #41804a
pub const LAND_B: Rgb = [53, 112, 58]; // #35703a
pub const RIVER: Rgb = [43, 107, 140]; // #2b6b8c
pub const RIVER_DEEP: Rgb = [33, 90, 120]; // #215a78
pub const RIVER_LINE: Rgb = [168, 216, 232]; // #a8d8e8
pub const TRAP: Rgb = [201, 162, 106]; // #c9a26a
pub const TRAP_MARK: Rgb = [122, 58, 28]; // #7a3a1c
pub const DEN: Rgb = [220, 184, 78]; // #dcb84e
pub const DEN_LINE: Rgb = [94, 62, 12]; // #5e3e0c
pub const GRID: Rgb = [18, 28, 18]; // #121c12
pub const BLUE: Rgb = [37, 99, 196]; // #2563c4
pub const BLUE_DARK: Rgb = [22, 61, 125]; // #163d7d
pub const RED: Rgb = [194, 59, 50]; // #c23b32
pub const RED_DARK: Rgb = [126, 35, 29]; // #7e231d
pub const SELECT: Rgb = [255, 214, 110]; // #ffd66e
pub const CAPTURE: Rgb = [214, 69, 69]; // #d64545
pub const BADGE_TEXT: Rgb = [255, 246, 226]; // #fff6e2
pub const BAND: Rgb = [22, 34, 24]; // #162218
pub const ERROR: Rgb = [165, 39, 31]; // #a5271f
pub const FOCUS: Rgb = [37, 99, 196]; // #2563c4
