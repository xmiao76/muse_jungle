// Transport-agnostic bridge client.
//
// A transport implements `invoke(method, params) => Promise<value>`:
// desktop maps it to backend calls, web maps it to worker messages.
// The client adds a generation guard: starting a new game invalidates
// in-flight AI replies so stale moves can never land on a fresh board.
//
// MoveDto: {fr,fc,tr,tc,piece,side,capture,jump}, piece/side are names.
// Board snapshot: the 63-char corpus alphabet ('.' or piece letter,
// upper = TOP/Blue, lower = BOTTOM/Red), row-major.

export const SIDES = { TOP: "TOP", BOTTOM: "BOTTOM" };

const LETTER_NAMES = {
  R: "RAT",
  C: "CAT",
  D: "DOG",
  W: "WOLF",
  L: "LEOPARD",
  T: "TIGER",
  N: "LION",
  E: "ELEPHANT",
};

export function encodeMove(m) {
  return `${m.fr},${m.fc}-${m.tr},${m.tc}:${m.piece}:${m.capture ? 1 : 0}:${m.jump ? 1 : 0}`;
}

/**
 * Parse a 63-char snapshot into [{side, kind} | null] (kind = engine piece
 * name, e.g. "RAT"), or null on bad input.
 */
export function parseSnapshot(board) {
  if (typeof board !== "string" || board.length !== 63) return null;
  const out = [];
  for (const ch of board) {
    if (ch === ".") {
      out.push(null);
      continue;
    }
    const kind = LETTER_NAMES[ch.toUpperCase()];
    if (!kind || ch.toLowerCase() === ch.toUpperCase()) return null;
    out.push({ side: ch === ch.toUpperCase() ? "TOP" : "BOTTOM", kind });
  }
  return out;
}

export class BridgeClient {
  constructor(transport) {
    this.transport = transport;
    this.gen = 0;
  }

  info() {
    return this.transport.invoke("info", {});
  }

  async newGame(first) {
    this.gen += 1;
    return this.transport.invoke("newGame", { first });
  }

  setDifficulty(difficulty) {
    return this.transport.invoke("setDifficulty", { difficulty });
  }

  legalMoves() {
    return this.transport.invoke("legalMoves", {});
  }

  movesFor(r, c) {
    return this.transport.invoke("movesFor", { r, c });
  }

  humanMove(fr, fc, tr, tc) {
    return this.transport.invoke("humanMove", { fr, fc, tr, tc });
  }

  /** AI move; resolves to null when superseded by a newer game. */
  async aiMove(opts = {}) {
    const gen = this.gen;
    const res = await this.transport.invoke("aiMove", opts);
    return gen === this.gen ? res : null;
  }

  undo() {
    return this.transport.invoke("undo", {});
  }

  status() {
    return this.transport.invoke("status", {});
  }

  snapshot() {
    return this.transport.invoke("snapshot", {});
  }
}
