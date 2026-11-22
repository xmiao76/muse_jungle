// Board coordinate mapping (pure, no DOM).
//
// Engine squares: r 0..8 top→bottom, c 0..6 left→right, Red/BOTTOM opens.
// flip=false shows Blue at the top (Red at the bottom); flip=true rotates
// the view 180°. Playing Blue starts flipped so your pieces sit at the bottom.
// Flip is display-only: it never touches game state or turn order.

export const ROWS = 9;
export const COLS = 7;

/** View square for an engine square under flip. */
export function viewSquare(r, c, flip) {
  if (!flip) return { r, c };
  return { r: ROWS - 1 - r, c: COLS - 1 - c };
}

/** Engine square for a view square under flip (self-inverse). */
export function engineSquare(vr, vc, flip) {
  return viewSquare(vr, vc, flip);
}

/** Center point (CSS px, relative to board origin) of an engine square. */
export function squareToPoint(r, c, sq) {
  return { x: (c + 0.5) * sq, y: (r + 0.5) * sq };
}

/**
 * Engine square at a point (CSS px, relative to board origin).
 * Returns {r, c} or null when outside the board.
 */
export function pointToSquare(x, y, sq, flip) {
  const vc = Math.floor(x / sq);
  const vr = Math.floor(y / sq);
  if (vr < 0 || vr >= ROWS || vc < 0 || vc >= COLS) return null;
  return engineSquare(vr, vc, flip);
}

/** All 63 engine squares in scan order. */
export function allSquares() {
  const out = [];
  for (let r = 0; r < ROWS; r++) {
    for (let c = 0; c < COLS; c++) out.push({ r, c });
  }
  return out;
}
