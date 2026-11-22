// Pure layout math (no DOM/canvas): board rect for a viewport.
//
// Board is 7 cols × 9 rows. The board is centered with padding; panels and
// menus are HTML around the canvas, so layout only sizes the board itself.

export const PAD = 12;
/**
 * The renderer draws a walnut frame band with coordinate labels around the
 * 7x9 grid (about 0.22 sq wide). Reserve that band, plus a little air, on
 * every side so labels are never clipped by the canvas edge.
 */
export const FRAME_RATIO = 0.26;

/**
 * Compute layout for a CSS-pixel viewport.
 * Returns {x, y, w, h, sq} with sq = integer square size (crisp lines).
 */
export function computeLayout(vw, vh, pad = PAD) {
  const vw2 = Math.max(0, vw - pad * 2);
  const vh2 = Math.max(0, vh - pad * 2);
  const sq = Math.max(
    8,
    Math.floor(Math.min(vw2 / (7 + 2 * FRAME_RATIO), vh2 / (9 + 2 * FRAME_RATIO))),
  );
  const w = sq * 7;
  const h = sq * 9;
  return { x: Math.floor((vw - w) / 2), y: Math.floor((vh - h) / 2), w, h, sq };
}

/** Minimum sensible window: board stays usable, page scrolls below this. */
export const MIN_W = 7 * 24 + PAD * 2;
export const MIN_H = 9 * 24 + PAD * 2;
