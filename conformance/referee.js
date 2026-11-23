// Independent Jungle (desktop-jungle-v2) referee, written from
// jungle_prompt.md alone. Shared by the browser conformance host
// (conformance/host.js), tools/check_admission.mjs and tests/arena/*.
// Snapshots are immutable plain objects matching the WIT record. Board:
// 63 cells, null | { owner: "red"|"blue", kind: "rat".."elephant" }.

export const ANIMALS = ["rat", "cat", "dog", "wolf", "leopard", "tiger", "lion", "elephant"];
export const RANK = Object.fromEntries(ANIMALS.map((a, i) => [a, i + 1]));
export const WATER = new Set([22, 23, 25, 26, 29, 30, 32, 33, 36, 37, 39, 40]);
export const DEN = { red: 59, blue: 3 };
export const TRAPS = { red: new Set([52, 58, 60]), blue: new Set([2, 4, 10]) };
export const OPENING = {
  red: [48, 50, 54, 44, 46, 56, 62, 42],
  blue: [14, 12, 8, 18, 16, 6, 0, 20],
};
export const NO_CAPTURE_PLIES = 100;
export const opposite = (side) => (side === "red" ? "blue" : "red");
const rc = (sq) => [Math.floor(sq / 7), sq % 7];
const inBoard = (r, c) => r >= 0 && r < 9 && c >= 0 && c < 7;
const DIRS = [[-1, 0], [1, 0], [0, -1], [0, 1]];

export function initialBoard() {
  const board = Array(63).fill(null);
  for (const side of ["red", "blue"]) {
    OPENING[side].forEach((sq, i) => {
      board[sq] = { owner: side, kind: ANIMALS[i] };
    });
  }
  return board;
}

/** Build a board from { "21": "red:lion" } sparse specs (tests). */
export function boardFromSpec(spec) {
  const board = Array(63).fill(null);
  for (const [sq, v] of Object.entries(spec)) {
    const [owner, kind] = v.split(":");
    board[Number(sq)] = { owner, kind };
  }
  return board;
}

function trapOwner(sq) {
  if (TRAPS.red.has(sq)) return "red";
  if (TRAPS.blue.has(sq)) return "blue";
  return null;
}

export function effectiveRank(sq, piece) {
  const owner = trapOwner(sq);
  return owner !== null && owner !== piece.owner ? 0 : RANK[piece.kind];
}

/** Capture legality from src to dst (both occupied), canonical order. */
export function canCapture(board, src, dst) {
  const att = board[src];
  const def = board[dst];
  if (!att || !def || att.owner === def.owner) return false;
  const defEff = effectiveRank(dst, def);
  const attEff = effectiveRank(src, att);
  if (att.kind === "elephant" && def.kind === "rat") return defEff === 0;
  if (att.kind === "rat" && def.kind === "elephant") {
    if (WATER.has(src)) return false;
    return defEff === 0 || attEff > 0;
  }
  if (def.kind === "rat" && WATER.has(dst)) {
    return att.kind === "rat" && WATER.has(src);
  }
  if (att.kind === "rat" && WATER.has(src)) return false;
  return attEff >= defEff;
}

function destinationOk(board, side, src, dst) {
  if (dst === DEN[side]) return false; // own den forbidden
  const dest = board[dst];
  if (!dest) return true;
  if (dest.owner === side) return false;
  return canCapture(board, src, dst);
}

/** All legal moves for `side`, sorted numerically by (src, dst). */
export function legalMoves(board, side) {
  const moves = [];
  for (let src = 0; src < 63; src++) {
    const piece = board[src];
    if (!piece || piece.owner !== side) continue;
    const [r, c] = rc(src);
    for (const [dr, dc] of DIRS) {
      const [nr, nc] = [r + dr, c + dc];
      if (!inBoard(nr, nc)) continue;
      const dst = nr * 7 + nc;
      if (WATER.has(dst) && piece.kind !== "rat") continue;
      if (destinationOk(board, side, src, dst)) moves.push({ src, dst });
    }
    // River jumps: lion (2-3 water squares) / tiger (exactly 2).
    if ((piece.kind === "lion" || piece.kind === "tiger") && !WATER.has(src)) {
      for (const [dr, dc] of DIRS) {
        let [nr, nc] = [r + dr, c + dc];
        const waterRun = [];
        while (inBoard(nr, nc) && WATER.has(nr * 7 + nc)) {
          waterRun.push(nr * 7 + nc);
          nr += dr;
          nc += dc;
        }
        if (waterRun.length === 0 || !inBoard(nr, nc)) continue;
        const allowed = piece.kind === "lion" ? [2, 3] : [2];
        if (!allowed.includes(waterRun.length)) continue;
        if (waterRun.some((sq) => board[sq] && board[sq].kind === "rat")) continue;
        const dst = nr * 7 + nc;
        if (destinationOk(board, side, src, dst)) moves.push({ src, dst });
      }
    }
  }
  moves.sort((a, b) => a.src - b.src || a.dst - b.dst);
  return moves;
}

export function createGame(firstSide = "red") {
  return {
    rev: 0,
    board: initialBoard(),
    firstSide,
    toPlay: firstSide,
    history: [],
    noCapturePlies: 0,
    status: "playing",
    winner: null,
    reason: "",
  };
}

/** Snapshot helper for sparse test positions (Red to move, quiet as given). */
export function sparseSnapshot(spec, { toPlay = "red", noCapturePlies = 0 } = {}) {
  return {
    rev: 0,
    board: boardFromSpec(spec),
    firstSide: "red",
    toPlay,
    history: [],
    noCapturePlies,
    status: "playing",
    winner: null,
    reason: "",
  };
}

const countPieces = (board, side) => board.filter((p) => p && p.owner === side).length;

export const REPETITION_LIMIT = 3;

const samePiece = (a, b) =>
  (a ?? null) === (b ?? null) || (!!a && !!b && a.owner === b.owner && a.kind === b.kind);
const sameBoard = (a, b) => a.every((piece, square) => samePiece(piece, b[square]));

/** Undo one non-capturing move: the piece on `dst` goes back to `src`. */
function undoQuiet(board, { src, dst }) {
  return board.map((piece, square) =>
    square === src ? (board[dst] ?? null) : square === dst ? null : piece);
}

/**
 * How many times the current position has occurred, this occurrence
 * included. No extra state is needed: only positions since the last
 * capture can repeat, and stepping those quiet moves back from the
 * current board recreates each earlier position exactly (the starting
 * board of a synthetic position counts as its first occurrence).
 */
export function positionOccurrences(board, history, noCapturePlies) {
  const reversible = Math.min(noCapturePlies, history.length);
  let earlier = board;
  let count = 1;
  for (let back = 1; back <= reversible; back++) {
    earlier = undoQuiet(earlier, history[history.length - back]);
    // Only an even number of plies back has the same side to move.
    if (back % 2 === 0 && sameBoard(earlier, board)) count += 1;
  }
  return count;
}

/** Validate and commit a legal move, returning a new snapshot. Throws on illegal moves. */
export function commit(snapshot, move) {
  if (snapshot.status !== "playing") throw new Error("commit on terminal snapshot");
  const legal = legalMoves(snapshot.board, snapshot.toPlay);
  if (!legal.some((m) => m.src === move.src && m.dst === move.dst)) {
    throw new Error(`illegal move ${move.src}->${move.dst}`);
  }
  const mover = snapshot.toPlay;
  const foe = opposite(mover);
  const captured = snapshot.board[move.dst] !== null;
  const board = snapshot.board.slice();
  board[move.dst] = board[move.src];
  board[move.src] = null;
  const quiet = captured ? 0 : snapshot.noCapturePlies + 1;
  const history = [...snapshot.history, { src: move.src, dst: move.dst }];
  let status = "playing";
  let winner = null;
  let reason = "";
  if (move.dst === DEN[foe]) {
    status = "won"; winner = mover; reason = "den";
  } else if (countPieces(board, foe) === 0) {
    status = "won"; winner = mover; reason = "elimination";
  } else if (legalMoves(board, foe).length === 0) {
    status = "won"; winner = mover; reason = "immobilization";
  } else if (positionOccurrences(board, history, quiet) >= REPETITION_LIMIT) {
    status = "drawn"; reason = "repetition";
  } else if (quiet >= NO_CAPTURE_PLIES) {
    status = "drawn"; reason = "no-capture";
  }
  return {
    rev: snapshot.rev + 1,
    board,
    firstSide: snapshot.firstSide,
    toPlay: foe,
    history,
    noCapturePlies: quiet,
    status,
    winner,
    reason,
  };
}

/** Forfeit: retains board/turn/counters/history, rev bumps once. */
export function forfeit(snapshot, loser, reason) {
  return {
    ...snapshot,
    rev: snapshot.rev + 1,
    status: "forfeited",
    winner: opposite(loser),
    reason,
  };
}

/** Convert to the exact shape generated jco bindings accept. */
export function toWire(snapshot) {
  return {
    rev: snapshot.rev,
    board: snapshot.board.map((p) => (p ? { owner: p.owner, kind: p.kind } : undefined)),
    firstSide: snapshot.firstSide,
    toPlay: snapshot.toPlay,
    history: snapshot.history.map((m) => ({ src: m.src, dst: m.dst })),
    noCapturePlies: snapshot.noCapturePlies,
    status: snapshot.status,
    winner: snapshot.winner ?? undefined,
    reason: snapshot.reason,
  };
}
