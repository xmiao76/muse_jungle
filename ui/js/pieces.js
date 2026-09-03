// Canvas piece art: side ring + cream face + ink animal glyph + name.
// Vector-drawn (no image assets), sized from the square so DPI scaling is
// free. Kinds use engine names: RAT CAT DOG WOLF LEOPARD TIGER LION ELEPHANT.

export const NAMES = {
  RAT: "Rat",
  CAT: "Cat",
  DOG: "Dog",
  WOLF: "Wolf",
  LEOPARD: "Leopard",
  TIGER: "Tiger",
  LION: "Lion",
  ELEPHANT: "Elephant",
};

export const SIDE_COLORS = {
  TOP: "#2563c4", // Blue — brighter for contrast on green felt
  BOTTOM: "#c23b32", // Red
};
// Dark rim shade per side (pre-mixed; canvas has no shade() helper).
export const SIDE_DARK = {
  TOP: "#163d7d",
  BOTTOM: "#7e231d",
};
// Combat ranks: higher captures lower (equal allowed). Shown as a badge so
// strength is readable without knowing every animal silhouette.
export const RANKS = {
  RAT: 1,
  CAT: 2,
  DOG: 3,
  WOLF: 4,
  LEOPARD: 5,
  TIGER: 6,
  LION: 7,
  ELEPHANT: 8,
};
export const FACE = "#f5edd9";
export const INK = "#241a10";

function ellipse(ctx, x, y, rx, ry) {
  ctx.beginPath();
  ctx.ellipse(x, y, rx, ry, 0, 0, Math.PI * 2);
  ctx.fill();
}

function circle(ctx, x, y, r) {
  ctx.beginPath();
  ctx.arc(x, y, r, 0, Math.PI * 2);
  ctx.fill();
}

function tri(ctx, x1, y1, x2, y2, x3, y3) {
  ctx.beginPath();
  ctx.moveTo(x1, y1);
  ctx.lineTo(x2, y2);
  ctx.lineTo(x3, y3);
  ctx.closePath();
  ctx.fill();
}

function poly(ctx, pts) {
  ctx.beginPath();
  ctx.moveTo(pts[0][0], pts[0][1]);
  for (let i = 1; i < pts.length; i++) ctx.lineTo(pts[i][0], pts[i][1]);
  ctx.closePath();
  ctx.fill();
}

/** Ink glyph for one animal, centered at (cx, cy) within radius r. */
export function drawAnimal(ctx, kind, cx, cy, r) {
  ctx.fillStyle = INK;
  ctx.strokeStyle = INK;
  const u = r / 10; // unit
  switch (kind) {
    case "RAT": // small body, long tail, round ears
      ellipse(ctx, cx, cy + u, 4.2 * u, 3 * u);
      circle(ctx, cx - 3 * u, cy - 2.4 * u, 1.4 * u);
      circle(ctx, cx + 3 * u, cy - 2.4 * u, 1.4 * u);
      ctx.lineWidth = 1.1 * u;
      ctx.beginPath();
      ctx.moveTo(cx + 4 * u, cy + 2 * u);
      ctx.quadraticCurveTo(cx + 8 * u, cy + 3 * u, cx + 7 * u, cy + 6.5 * u);
      ctx.stroke();
      break;
    case "CAT": // round head, triangle ears, whiskers
      circle(ctx, cx, cy + u, 4.4 * u);
      tri(ctx, cx - 4.4 * u, cy - 1 * u, cx - 3 * u, cy - 5.4 * u, cx - 1 * u, cy - 2 * u);
      tri(ctx, cx + 4.4 * u, cy - 1 * u, cx + 3 * u, cy - 5.4 * u, cx + 1 * u, cy - 2 * u);
      ctx.lineWidth = 0.7 * u;
      for (const s of [-1, 1]) {
        ctx.beginPath();
        ctx.moveTo(cx + s * 1 * u, cy + 1.5 * u);
        ctx.lineTo(cx + s * 6.5 * u, cy + 0.5 * u);
        ctx.moveTo(cx + s * 1 * u, cy + 2.5 * u);
        ctx.lineTo(cx + s * 6.5 * u, cy + 3.5 * u);
        ctx.stroke();
      }
      break;
    case "DOG": // head, floppy ears, snout
      ellipse(ctx, cx - 4.6 * u, cy, 1.6 * u, 3.4 * u);
      ellipse(ctx, cx + 4.6 * u, cy, 1.6 * u, 3.4 * u);
      circle(ctx, cx, cy, 4 * u);
      ellipse(ctx, cx, cy + 2.6 * u, 2.2 * u, 1.6 * u);
      break;
    case "WOLF": // angular head, pointed ears
      poly(ctx, [
        [cx - 4.4 * u, cy + 4 * u],
        [cx - 4.8 * u, cy - 4.6 * u],
        [cx - 1.6 * u, cy - 2 * u],
        [cx, cy - 3.4 * u],
        [cx + 1.6 * u, cy - 2 * u],
        [cx + 4.8 * u, cy - 4.6 * u],
        [cx + 4.4 * u, cy + 4 * u],
        [cx, cy + 5 * u],
      ]);
      break;
    case "LEOPARD": // sleek body + spots
      ellipse(ctx, cx, cy + u, 4.8 * u, 3.2 * u);
      circle(ctx, cx - 3.4 * u, cy - 2.6 * u, 1.2 * u);
      circle(ctx, cx + 0.4 * u, cy - 0.6 * u, 1.1 * u);
      circle(ctx, cx + 3 * u, cy + 2.4 * u, 1.2 * u);
      circle(ctx, cx - 0.6 * u, cy + 3 * u, 1 * u);
      break;
    case "TIGER": // head + stripes
      circle(ctx, cx, cy + u, 4.4 * u);
      tri(ctx, cx - 4.4 * u, cy - 1 * u, cx - 3 * u, cy - 5.2 * u, cx - 1 * u, cy - 2 * u);
      tri(ctx, cx + 4.4 * u, cy - 1 * u, cx + 3 * u, cy - 5.2 * u, cx + 1 * u, cy - 2 * u);
      ctx.fillStyle = FACE;
      for (const dy of [-1.5, 0.5, 2.5]) circle(ctx, cx, cy + dy * u, 3.4 * u - Math.abs(dy) * 0.5 * u);
      ctx.fillStyle = INK;
      ctx.fillRect(cx - 3 * u, cy - 2.4 * u, 6 * u, 0.9 * u);
      ctx.fillRect(cx - 3.4 * u, cy - 0.2 * u, 6.8 * u, 0.9 * u);
      ctx.fillRect(cx - 3 * u, cy + 2 * u, 6 * u, 0.9 * u);
      break;
    case "LION": // scalloped mane + face
      for (let i = 0; i < 10; i++) {
        const a = (i / 10) * Math.PI * 2;
        circle(ctx, cx + Math.cos(a) * 4.2 * u, cy + Math.sin(a) * 4.2 * u, 2.2 * u);
      }
      ctx.fillStyle = FACE;
      circle(ctx, cx, cy, 3.4 * u);
      ctx.fillStyle = INK;
      circle(ctx, cx - 1.3 * u, cy - 0.4 * u, 0.55 * u);
      circle(ctx, cx + 1.3 * u, cy - 0.4 * u, 0.55 * u);
      break;
    case "ELEPHANT": // bulk, ear, trunk
      ellipse(ctx, cx - 1 * u, cy, 4.6 * u, 4 * u);
      ellipse(ctx, cx - 4.6 * u, cy - 1 * u, 2 * u, 2.8 * u);
      ctx.lineWidth = 2.2 * u;
      ctx.beginPath();
      ctx.moveTo(cx + 2.4 * u, cy + 1 * u);
      ctx.quadraticCurveTo(cx + 3.4 * u, cy + 5 * u, cx + 0.6 * u, cy + 6.4 * u);
      ctx.stroke();
      break;
    default:
      circle(ctx, cx, cy, 3 * u);
  }
}

/** Full piece: shadow, side ring, cream face, glyph, name, rank badge. */
export function drawPiece(ctx, kind, side, cx, cy, r) {
  const base = SIDE_COLORS[side] || "#666";
  const dark = SIDE_DARK[side] || "#444";
  // Drop shadow lifts the disc off the felt.
  ctx.fillStyle = "rgba(8, 18, 10, 0.35)";
  ellipse(ctx, cx + r * 0.09, cy + r * 0.13, r * 0.95, r * 0.88);
  // Side ring with a dark rim for depth.
  ctx.beginPath();
  ctx.arc(cx, cy, r, 0, Math.PI * 2);
  ctx.fillStyle = dark;
  ctx.fill();
  ctx.beginPath();
  ctx.arc(cx, cy, r * 0.93, 0, Math.PI * 2);
  ctx.fillStyle = base;
  ctx.fill();
  // Cream face.
  ctx.beginPath();
  ctx.arc(cx, cy, r * 0.74, 0, Math.PI * 2);
  ctx.fillStyle = FACE;
  ctx.fill();
  // Gloss arc, top-left.
  ctx.strokeStyle = "rgba(255, 255, 255, 0.5)";
  ctx.lineWidth = Math.max(1, r * 0.07);
  ctx.beginPath();
  ctx.arc(cx, cy, r * 0.6, Math.PI * 1.02, Math.PI * 1.42);
  ctx.stroke();
  // Glyph, slightly larger than before, and the English name.
  drawAnimal(ctx, kind, cx, cy - r * 0.1, r * 0.56);
  ctx.fillStyle = INK;
  ctx.font = `700 ${Math.max(6, r * 0.3)}px Georgia, serif`;
  ctx.textAlign = "center";
  ctx.textBaseline = "middle";
  ctx.fillText(NAMES[kind] || kind, cx, cy + r * 0.52);
  // Rank badge pinned on the rim: strength at a glance.
  const rank = RANKS[kind];
  if (rank) {
    const bx = cx + r * 0.64;
    const by = cy - r * 0.64;
    const br = Math.max(4, r * 0.3);
    ctx.beginPath();
    ctx.arc(bx, by, br, 0, Math.PI * 2);
    ctx.fillStyle = dark;
    ctx.fill();
    ctx.beginPath();
    ctx.arc(bx, by, br * 0.76, 0, Math.PI * 2);
    ctx.fillStyle = base;
    ctx.fill();
    ctx.fillStyle = "#fff6e2";
    ctx.font = `700 ${br * 1.05}px Verdana, sans-serif`;
    ctx.fillText(String(rank), bx, by + br * 0.06);
  }
}
