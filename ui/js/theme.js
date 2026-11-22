// Design tokens: the single source for the lush storybook palette.
// Mirrored in ui/css/style.css (CSS custom properties) and
// arena/src/theme.rs (RGB triples). tools/check_theme_parity.mjs fails the
// release if the three drift apart. Hex values are canonical.

export const THEME = {
  felt: "#1e4632",
  feltDark: "#163626",
  walnut: "#5a3d24",
  frame: "#4a3120",
  cream: "#f3ead3",
  face: "#f5edd9",
  ink: "#241a10",
  gold: "#d9b64a",
  landA: "#41804a",
  landB: "#35703a",
  river: "#2b6b8c",
  riverDeep: "#215a78",
  riverLine: "#a8d8e8",
  trap: "#c9a26a",
  trapMark: "#7a3a1c",
  den: "#dcb84e",
  denLine: "#5e3e0c",
  grid: "#121c12",
  blue: "#2563c4",
  blueDark: "#163d7d",
  red: "#c23b32",
  redDark: "#7e231d",
  select: "#ffd66e",
  capture: "#d64545",
  badgeText: "#fff6e2",
  band: "#162218",
  error: "#a5271f",
  focus: "#2563c4",
};

export const SIDE_COLORS = { TOP: THEME.blue, BOTTOM: THEME.red };
export const SIDE_DARK = { TOP: THEME.blueDark, BOTTOM: THEME.redDark };

export const TYPE = {
  display: "Georgia, 'Times New Roman', serif",
  body: "-apple-system, 'Segoe UI', Verdana, sans-serif",
};

export const MOTION = {
  moveMs: 240,
  jumpMs: 380,
};
