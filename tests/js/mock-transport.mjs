// Scripted bridge transport for UI smoke tests: board-string surgery only,
// no rules. The test script (not the mock) decides what is legal.
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const REPO = join(dirname(fileURLToPath(import.meta.url)), "..", "..");

export function loadInitialBoard() {
  const text = readFileSync(join(REPO, "tests", "golden", "corpus.txt"), "ascii");
  const line = text.split("\n").find((l) => !l.startsWith("#"));
  const board = JSON.parse(line).board;
  if (board.length !== 63) throw new Error("bad initial board");
  return board;
}

const NAMES = { R: "RAT", C: "CAT", D: "DOG", W: "WOLF", L: "LEOPARD", T: "TIGER", N: "LION", E: "ELEPHANT" };

function sideOf(ch) {
  return ch === ch.toUpperCase() ? "TOP" : "BOTTOM";
}

export class MockTransport {
  constructor() {
    this.initial = loadInitialBoard();
    this.calls = [];
    this.forMap = {}; // "r,c" -> [move, ...]
    this.aiScript = []; // [{move:{fr,fc,tr,tc,piece,side,capture,jump}, terminal, winner, draw}]
    this.rejectNextHuman = null;
    this.reset("TOP");
  }

  reset(first) {
    this.board = this.initial;
    this.side = first;
    this.history = [];
    this.captured = [];
    this.inverse = [];
    this.terminal = false;
    this.winner = null;
    this.draw = false;
  }

  status() {
    return {
      side: this.side,
      terminal: this.terminal,
      winner: this.winner,
      draw: this.draw,
      plies: this.history.length,
      since_capture: 0,
      captured: this.captured.map(([s, k]) => [s, k]),
    };
  }

  at(r, c) {
    return this.board[r * 7 + c];
  }

  applyMove(m) {
    const from = m.fr * 7 + m.fc;
    const to = m.tr * 7 + m.tc;
    const dest = this.board[to];
    if (dest !== ".") this.captured.push([sideOf(dest), NAMES[dest.toUpperCase()]]);
    const arr = this.board.split("");
    arr[to] = arr[from];
    arr[from] = ".";
    this.inverse.push({ m, dest, prevSide: this.side });
    this.board = arr.join("");
    this.history.push(m);
    this.side = this.side === "TOP" ? "BOTTOM" : "TOP";
  }

  response(move) {
    return {
      ok: true,
      move,
      side: this.side,
      terminal: this.terminal,
      winner: this.winner,
      draw: this.draw,
      board: this.board,
      captured: this.captured.map(([s, k]) => [s, k]),
    };
  }

  async invoke(method, params) {
    this.calls.push([method, params]);
    switch (method) {
      case "info":
        return { engineVersion: "0.0-test", backend: "mock" };
      case "setDifficulty":
        this.difficulty = params.difficulty;
        return { ok: true };
      case "newGame":
        this.reset(params.first);
        return this.status();
      case "legalMoves":
        return { moves: [] };
      case "movesFor": {
        const key = `${params.r},${params.c}`;
        return { moves: this.forMap[key] || [] };
      }
      case "humanMove": {
        if (this.rejectNextHuman) {
          const reason = this.rejectNextHuman;
          this.rejectNextHuman = null;
          return { ok: false, reason };
        }
        const ch = this.at(params.fr, params.fc);
        const dest = this.at(params.tr, params.tc);
        const m = {
          fr: params.fr, fc: params.fc, tr: params.tr, tc: params.tc,
          piece: NAMES[ch.toUpperCase()], side: sideOf(ch),
          capture: dest !== ".", jump: false,
        };
        this.applyMove(m);
        return this.response(m);
      }
      case "aiMove": {
        const step = this.aiScript.shift() || null;
        if (!step) return { move: null, ...this.status(), board: this.board, ok: true };
        this.applyMove(step.move);
        if (step.terminal) {
          this.terminal = true;
          this.winner = step.winner || null;
          this.draw = !!step.draw;
        }
        return this.response(step.move);
      }
      case "undo": {
        const inv = this.inverse.pop();
        if (!inv) return { move: null, ...this.status(), board: this.board, ok: true };
        const arr = this.board.split("");
        arr[inv.m.fr * 7 + inv.m.fc] = arr[inv.m.tr * 7 + inv.m.tc];
        arr[inv.m.tr * 7 + inv.m.tc] = inv.dest;
        this.board = arr.join("");
        if (inv.dest !== ".") this.captured.pop();
        this.history.pop();
        this.side = inv.prevSide;
        return { move: null, ...this.status(), board: this.board, ok: true };
      }
      case "status":
        return this.status();
      case "snapshot":
        return { board: this.board, side: this.side };
      default:
        throw new Error(`mock: unknown method ${method}`);
    }
  }
}
