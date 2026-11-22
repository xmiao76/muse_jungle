// Human-readable move notation in unflipped (engine) coordinates.
// Files a-g run left to right (columns 0-6); ranks 9-1 run top to bottom
// (rows 0-8), so square 0 (top-left) is a9 and square 62 is g1. Notation
// never follows the flipped view: the same move reads identically for both
// players and in replays.

import { NAMES } from "./pieces.js";

export function squareLabel(r, c) {
  if (!Number.isInteger(r) || !Number.isInteger(c) || r < 0 || r > 8 || c < 0 || c > 6) return "?";
  return `${"abcdefg"[c]}${9 - r}`;
}

/**
 * Format one committed move: "Rat g3-g4", "Tiger c7xf7 (Dog)" for a jump
 * capture ("x" marks any capture, the wide dash marks a river jump, a
 * trailing " den!" marks entering the enemy den). `victim` is the engine
 * kind name of the captured piece, when known.
 */
export function moveLabel(move, victim = null) {
  const name = NAMES[move.piece] || move.piece || "Piece";
  const from = squareLabel(move.fr, move.fc);
  const to = squareLabel(move.tr, move.tc);
  const sep = move.capture ? "x" : move.jump ? "»" : "-";
  let out = `${name} ${from}${sep}${to}`;
  if (move.capture && victim) out += ` (${NAMES[victim] || victim})`;
  const denRow = move.side === "TOP" ? 8 : 0;
  if (move.tr === denRow && move.tc === 3) out += " den!";
  return out;
}

/** Parse the stored wire form "fr,fc-tr,tc:KIND:cap:jump" back to a move. */
export function parseWireMove(wire) {
  const m = /^(\d),(\d)-(\d),(\d):([A-Z]+):([01]):([01])$/.exec(String(wire || ""));
  if (!m) return null;
  return {
    fr: Number(m[1]), fc: Number(m[2]), tr: Number(m[3]), tc: Number(m[4]),
    piece: m[5], capture: m[6] === "1", jump: m[7] === "1",
  };
}

export function wireToLabel(wire) {
  const move = parseWireMove(wire);
  return move ? moveLabel(move) : String(wire || "");
}
