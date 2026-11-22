// Canvas board renderer (presentation only; rules live in the engine).
// All coordinates here are CSS px relative to the canvas origin; the caller
// applies the devicePixelRatio transform. Board origin = layout.x/y.

import { ROWS, COLS, viewSquare } from "./coords.js";
import { drawPiece } from "./pieces.js";
import { THEME, SIDE_COLORS } from "./theme.js";

const LAND_LIGHT = "rgba(255, 255, 255, 0.07)";
const FOAM = "rgba(220, 240, 248, 0.75)";
const TRAP_MARK = "rgba(122, 58, 28, 0.8)";
const DEN_LINE = "rgba(94, 62, 12, 0.9)";
const GRID = "rgba(18, 28, 18, 0.5)";
const LAST_WASH = "rgba(255, 214, 110, 0.32)";

function terrainAt(r, c) {
  if ((r === 0 || r === 8) && c === 3) return "den";
  if (
    (r === 0 && (c === 2 || c === 4)) ||
    (r === 1 && c === 3) ||
    (r === 8 && (c === 2 || c === 4)) ||
    (r === 7 && c === 3)
  )
    return "trap";
  if (r >= 3 && r <= 5 && (c === 1 || c === 2 || c === 4 || c === 5)) return "river";
  return "land";
}

// Trap owner by engine square: rows 0-1 belong to TOP (Blue), rows 7-8 to
// BOTTOM (Red). A piece is trapped only on an opponent-owned trap.
function isTrappedAt(side, r, c) {
  if (terrainAt(r, c) !== "trap") return false;
  const owner = r <= 1 ? "TOP" : "BOTTOM";
  return owner !== side;
}

function squareXY(vr, vc, layout) {
  return { x: layout.x + vc * layout.sq, y: layout.y + vr * layout.sq };
}

function wave(ctx, x, y, sq, fy) {
  const wy = y + sq * fy;
  ctx.beginPath();
  ctx.moveTo(x + sq * 0.12, wy);
  ctx.quadraticCurveTo(x + sq * 0.31, wy - sq * 0.09, x + sq * 0.5, wy);
  ctx.quadraticCurveTo(x + sq * 0.69, wy + sq * 0.09, x + sq * 0.88, wy);
  ctx.stroke();
}

function drawTerrain(ctx, vr, vc, kind, owner, x, y, sq) {
  if (kind === "river") {
    ctx.fillStyle = THEME.river;
    ctx.fillRect(x, y, sq, sq);
    // Deeper channel in the middle third.
    ctx.fillStyle = THEME.riverDeep;
    ctx.fillRect(x, y + sq * 0.3, sq, sq * 0.4);
    // Banks catch the light.
    ctx.fillStyle = LAND_LIGHT;
    ctx.fillRect(x, y, sq, Math.max(1, sq * 0.05));
    ctx.strokeStyle = THEME.riverLine;
    ctx.lineWidth = Math.max(1, sq * 0.035);
    ctx.globalAlpha = 0.85;
    wave(ctx, x, y, sq, 0.3);
    wave(ctx, x, y, sq, 0.55);
    wave(ctx, x, y, sq, 0.78);
    ctx.globalAlpha = 1;
    // Foam flecks.
    ctx.fillStyle = FOAM;
    ctx.beginPath();
    ctx.arc(x + sq * 0.24, y + sq * 0.44, sq * 0.035, 0, Math.PI * 2);
    ctx.arc(x + sq * 0.72, y + sq * 0.66, sq * 0.028, 0, Math.PI * 2);
    ctx.fill();
  } else if (kind === "trap") {
    ctx.fillStyle = THEME.trap;
    ctx.fillRect(x, y, sq, sq);
    ctx.fillStyle = LAND_LIGHT;
    ctx.fillRect(x, y, sq, Math.max(1, sq * 0.05));
    // Crossed jaws: a trap reads as dangerous, not decorative.
    ctx.strokeStyle = TRAP_MARK;
    ctx.lineWidth = Math.max(1.5, sq * 0.06);
    ctx.lineCap = "round";
    const m = sq * 0.24;
    ctx.beginPath();
    ctx.moveTo(x + m, y + m);
    ctx.lineTo(x + sq - m, y + sq - m);
    ctx.moveTo(x + sq - m, y + m);
    ctx.lineTo(x + m, y + sq - m);
    ctx.stroke();
    ctx.lineCap = "butt";
  } else if (kind === "den") {
    ctx.fillStyle = THEME.den;
    ctx.fillRect(x, y, sq, sq);
    ctx.fillStyle = LAND_LIGHT;
    ctx.fillRect(x, y, sq, Math.max(1, sq * 0.05));
    const cx = x + sq / 2;
    const cy = y + sq / 2;
    // Owner-side ring: you can see at a glance whose den this is.
    ctx.strokeStyle = SIDE_COLORS[owner] || DEN_LINE;
    ctx.lineWidth = Math.max(2, sq * 0.06);
    ctx.beginPath();
    ctx.arc(cx, cy, sq * 0.32, 0, Math.PI * 2);
    ctx.stroke();
    ctx.strokeStyle = DEN_LINE;
    ctx.lineWidth = Math.max(1, sq * 0.03);
    ctx.beginPath();
    ctx.arc(cx, cy, sq * 0.24, 0, Math.PI * 2);
    ctx.stroke();
    // Center diamond.
    ctx.fillStyle = DEN_LINE;
    const d = sq * 0.1;
    ctx.beginPath();
    ctx.moveTo(cx, cy - d);
    ctx.lineTo(cx + d, cy);
    ctx.lineTo(cx, cy + d);
    ctx.lineTo(cx - d, cy);
    ctx.closePath();
    ctx.fill();
  } else {
    ctx.fillStyle = (vr + vc) % 2 === 0 ? THEME.landA : THEME.landB;
    ctx.fillRect(x, y, sq, sq);
    ctx.fillStyle = LAND_LIGHT;
    ctx.fillRect(x, y, sq, Math.max(1, sq * 0.05));
  }
}

/**
 * view = {
 *   board: array[63] of {side, kind} | null (engine order),
 *   flipped: bool, layout: {x, y, sq},
 *   selected: {r, c} | null (engine squares),
 *   hints: [{tr, tc, capture}] (engine squares),
 *   lastMove: {fr, fc, tr, tc} | null,
 *   hover: {r, c} | null,
 *   focusSq: {r, c} | null (keyboard cursor, engine squares),
 *   anim: {fr, fc, tr, tc, t, jump, victim} | null (t eased 0..1),
 * }
 */
export function renderBoard(ctx, view) {
  const { layout, flipped } = view;
  const sq = layout.sq;
  const W = COLS * sq;
  const H = ROWS * sq;

  ctx.clearRect(0, 0, layout.x * 2 + W, layout.y * 2 + H);
  // Frame: walnut band, gold pinstripe, dark felt seat, brass studs.
  const f = Math.max(6, sq * 0.22);
  ctx.fillStyle = THEME.frame;
  ctx.fillRect(layout.x - f, layout.y - f, W + 2 * f, H + 2 * f);
  ctx.strokeStyle = THEME.gold;
  ctx.lineWidth = Math.max(1, f * 0.12);
  ctx.strokeRect(layout.x - f * 0.72, layout.y - f * 0.72, W + f * 1.44, H + f * 1.44);
  ctx.fillStyle = THEME.feltDark;
  ctx.fillRect(layout.x - f * 0.4, layout.y - f * 0.4, W + f * 0.8, H + f * 0.8);
  ctx.fillStyle = THEME.gold;
  for (const [sx, sy] of [
    [layout.x - f * 0.7, layout.y - f * 0.7],
    [layout.x + W + f * 0.7, layout.y - f * 0.7],
    [layout.x - f * 0.7, layout.y + H + f * 0.7],
    [layout.x + W + f * 0.7, layout.y + H + f * 0.7],
  ]) {
    ctx.beginPath();
    ctx.arc(sx, sy, Math.max(1.5, f * 0.16), 0, Math.PI * 2);
    ctx.fill();
  }

  const hintAt = new Map((view.hints || []).map((h) => [`${h.tr},${h.tc}`, h]));
  const wash = (vr, vc, color) => {
    const { x, y } = squareXY(vr, vc, layout);
    ctx.fillStyle = color;
    ctx.fillRect(x, y, sq, sq);
  };

  for (let vr = 0; vr < ROWS; vr++) {
    for (let vc = 0; vc < COLS; vc++) {
      const { r, c } = (() => {
        // engine square for this view square
        const e = { r: vr, c: vc };
        if (!flipped) return e;
        return { r: ROWS - 1 - vr, c: COLS - 1 - vc };
      })();
      const { x, y } = squareXY(vr, vc, layout);
      const kind = terrainAt(r, c);
      // Den owner: row 0 is TOP's den, row 8 is BOTTOM's.
      drawTerrain(ctx, vr, vc, kind, r === 0 ? "TOP" : "BOTTOM", x, y, sq);
      const lm = view.lastMove;
      if (lm && ((lm.fr === r && lm.fc === c) || (lm.tr === r && lm.tc === c))) {
        wash(vr, vc, LAST_WASH);
      }
    }
  }

  // Grid
  ctx.strokeStyle = GRID;
  ctx.lineWidth = 1;
  ctx.beginPath();
  for (let i = 0; i <= COLS; i++) {
    ctx.moveTo(layout.x + i * sq + 0.5, layout.y);
    ctx.lineTo(layout.x + i * sq + 0.5, layout.y + H);
  }
  for (let i = 0; i <= ROWS; i++) {
    ctx.moveTo(layout.x, layout.y + i * sq + 0.5);
    ctx.lineTo(layout.x + W, layout.y + i * sq + 0.5);
  }
  ctx.stroke();

  // Coordinate labels in the frame band, naming engine squares so they
  // always match the move history (files a-g bottom, ranks left).
  ctx.fillStyle = THEME.cream;
  ctx.font = `700 ${Math.max(7, sq * 0.2)}px Georgia, serif`;
  ctx.textAlign = "center";
  ctx.textBaseline = "middle";
  for (let vc = 0; vc < COLS; vc++) {
    const ec = flipped ? COLS - 1 - vc : vc;
    ctx.fillText("abcdefg"[ec], layout.x + vc * sq + sq / 2, layout.y + H + f * 0.62);
  }
  for (let vr = 0; vr < ROWS; vr++) {
    const er = flipped ? ROWS - 1 - vr : vr;
    ctx.fillText(String(9 - er), layout.x - f * 0.62, layout.y + vr * sq + sq / 2);
  }

  if (view.hover) {
    const v = viewSquare(view.hover.r, view.hover.c, flipped);
    wash(v.r, v.c, "rgba(255, 255, 255, 0.10)");
  }
  if (view.focusSq) {
    // Keyboard cursor: a double outline, distinct from selection brackets.
    const v = viewSquare(view.focusSq.r, view.focusSq.c, flipped);
    const { x, y } = squareXY(v.r, v.c, layout);
    ctx.strokeStyle = THEME.cream;
    ctx.lineWidth = Math.max(2, sq * 0.05);
    ctx.strokeRect(x + 2, y + 2, sq - 4, sq - 4);
    ctx.strokeStyle = THEME.focus;
    ctx.lineWidth = Math.max(1, sq * 0.03);
    ctx.strokeRect(x + 5, y + 5, sq - 10, sq - 10);
  }
  if (view.selected) {
    // Corner brackets read as "active" without hiding the piece.
    const v = viewSquare(view.selected.r, view.selected.c, flipped);
    const { x, y } = squareXY(v.r, v.c, layout);
    const L = sq * 0.3;
    const o = 3;
    ctx.strokeStyle = THEME.select;
    ctx.lineWidth = Math.max(2, sq * 0.08);
    ctx.lineCap = "round";
    ctx.beginPath();
    ctx.moveTo(x + o, y + o + L);
    ctx.lineTo(x + o, y + o);
    ctx.lineTo(x + o + L, y + o);
    ctx.moveTo(x + sq - o - L, y + o);
    ctx.lineTo(x + sq - o, y + o);
    ctx.lineTo(x + sq - o, y + o + L);
    ctx.moveTo(x + sq - o, y + sq - o - L);
    ctx.lineTo(x + sq - o, y + sq - o);
    ctx.lineTo(x + sq - o - L, y + sq - o);
    ctx.moveTo(x + o + L, y + sq - o);
    ctx.lineTo(x + o, y + sq - o);
    ctx.lineTo(x + o, y + sq - o - L);
    ctx.stroke();
    ctx.lineCap = "butt";
  }
  for (const h of hintAt.values()) {
    const v = viewSquare(h.tr, h.tc, flipped);
    const { x, y } = squareXY(v.r, v.c, layout);
    const cx = x + sq / 2;
    const cy = y + sq / 2;
    if (h.capture) {
      // White halo outside, red ring inside: visible on any terrain.
      ctx.strokeStyle = "rgba(255, 246, 226, 0.85)";
      ctx.lineWidth = Math.max(2, sq * 0.1);
      ctx.beginPath();
      ctx.arc(cx, cy, sq * 0.42, 0, Math.PI * 2);
      ctx.stroke();
      ctx.strokeStyle = THEME.capture;
      ctx.lineWidth = Math.max(2, sq * 0.06);
      ctx.beginPath();
      ctx.arc(cx, cy, sq * 0.42, 0, Math.PI * 2);
      ctx.stroke();
    } else {
      ctx.fillStyle = "rgba(255, 246, 226, 0.4)";
      ctx.beginPath();
      ctx.arc(cx, cy, sq * 0.2, 0, Math.PI * 2);
      ctx.fill();
      ctx.fillStyle = "rgba(245, 234, 210, 0.95)";
      ctx.beginPath();
      ctx.arc(cx, cy, sq * 0.12, 0, Math.PI * 2);
      ctx.fill();
    }
  }

  // Pieces (animated piece drawn at its interpolated spot).
  const anim = view.anim;
  const pieceAt = (r, c, px, py, radius, alpha) => {
    const p = view.board[r * COLS + c];
    if (!p) return;
    if (alpha !== undefined) ctx.globalAlpha = alpha;
    drawPiece(ctx, p.kind, p.side, px, py, radius, {
      trapped: isTrappedAt(p.side, r, c),
      swimming: p.kind === "RAT" && terrainAt(r, c) === "river",
    });
    ctx.globalAlpha = 1;
  };
  for (let r = 0; r < ROWS; r++) {
    for (let c = 0; c < COLS; c++) {
      if (!view.board[r * COLS + c]) continue;
      if (anim && anim.tr === r && anim.tc === c) continue; // drawn below
      const v = viewSquare(r, c, flipped);
      const { x, y } = squareXY(v.r, v.c, layout);
      pieceAt(r, c, x + sq / 2, y + sq / 2, sq * 0.44);
    }
  }
  if (anim) {
    const a = viewSquare(anim.fr, anim.fc, flipped);
    const b = viewSquare(anim.tr, anim.tc, flipped);
    const pa = squareXY(a.r, a.c, layout);
    const pb = squareXY(b.r, b.c, layout);
    const t = Math.min(1, Math.max(0, anim.t));
    // The captured piece fades on its square while the attacker lands.
    if (anim.victim) {
      ctx.globalAlpha = Math.max(0, 1 - t * 1.4);
      drawPiece(ctx, anim.victim.kind, anim.victim.side, pb.x + sq / 2, pb.y + sq / 2, sq * 0.44 * (1 - t * 0.25), {});
      ctx.globalAlpha = 1;
    }
    // Steps glide low; river jumps arc high and swell mid-flight.
    const arcH = anim.jump ? sq * 0.85 : sq * 0.1;
    const lift = Math.sin(Math.PI * t);
    const x = pa.x + (pb.x - pa.x) * t + sq / 2;
    const y = pa.y + (pb.y - pa.y) * t + sq / 2 - arcH * lift;
    pieceAt(anim.tr, anim.tc, x, y, sq * 0.44 * (1 + lift * 0.14));
  }
}
