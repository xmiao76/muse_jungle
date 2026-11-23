// JS referee conformance: the same 23 portable cases, adjudication table
// and opening handshake the Rust engine is tested against (ground truth is
// jungle_prompt.md, so referee/engine disagreements surface here).
import { test } from "node:test";
import assert from "node:assert/strict";
import {
  boardFromSpec, commit, createGame, forfeit, legalMoves, sparseSnapshot,
} from "../../conformance/referee.js";

const has = (board, side, src, dst) =>
  legalMoves(board, side).some((m) => m.src === src && m.dst === dst);

const CASES = [
  ["lion-short", { 21: "red:lion", 0: "blue:rat" }, [21, 24], true],
  ["lion-long", { 15: "red:lion", 0: "blue:rat" }, [15, 43], true],
  ["tiger-short", { 21: "red:tiger", 0: "blue:rat" }, [21, 24], true],
  ["tiger-long", { 15: "red:tiger", 0: "blue:rat" }, [15, 43], false],
  ["jump-own-rat", { 15: "red:lion", 29: "red:rat", 0: "blue:cat" }, [15, 43], false],
  ["jump-enemy-rat", { 21: "red:tiger", 23: "blue:rat" }, [21, 24], false],
  ["jump-capture", { 21: "red:tiger", 24: "blue:dog" }, [21, 24], true],
  ["jump-stronger", { 21: "red:tiger", 24: "blue:elephant" }, [21, 24], false],
  ["rat-swims", { 21: "red:rat", 0: "blue:cat" }, [21, 22], true],
  ["cat-cannot-swim", { 21: "red:cat", 0: "blue:rat" }, [21, 22], false],
  ["water-to-land", { 22: "red:rat", 21: "blue:elephant" }, [22, 21], false],
  ["land-to-water", { 21: "red:rat", 22: "blue:rat" }, [21, 22], false],
  ["water-capture", { 22: "red:rat", 23: "blue:rat" }, [22, 23], true],
  ["rat-elephant", { 42: "red:rat", 43: "blue:elephant" }, [42, 43], true],
  ["elephant-rat", { 42: "red:elephant", 43: "blue:rat" }, [42, 43], false],
  ["equal-rank", { 42: "red:dog", 43: "blue:dog" }, [42, 43], true],
  ["trapped-elephant", { 51: "red:cat", 52: "blue:elephant" }, [51, 52], true],
  ["trapped-rat", { 51: "red:elephant", 52: "blue:rat" }, [51, 52], true],
  ["trapped-attacker", { 10: "red:tiger", 11: "blue:cat" }, [10, 11], false],
  ["leave-trap-empty", { 10: "red:tiger", 0: "blue:cat" }, [10, 11], true],
  ["own-den", { 58: "red:cat", 0: "blue:rat" }, [58, 59], false],
  ["enemy-den", { 2: "red:cat", 0: "blue:rat" }, [2, 3], true],
  ["friendly-occupied", { 42: "red:cat", 43: "red:elephant", 0: "blue:rat" }, [42, 43], false],
];

test("23 portable conformance cases", () => {
  for (const [name, spec, [src, dst], expected] of CASES) {
    assert.equal(has(boardFromSpec(spec), "red", src, dst), expected, name);
  }
  // Legal lists are (src,dst)-sorted.
  const l = legalMoves(createGame("red").board, "red");
  const sorted = [...l].sort((a, b) => a.src - b.src || a.dst - b.dst);
  assert.deepEqual(l, sorted);
});

test("adjudication table", () => {
  const rows = [
    [{ 2: "red:cat", 0: "blue:rat" }, [2, 3], 99, 100, "won", "red", "den"],
    [{ 42: "red:rat", 43: "blue:elephant" }, [42, 43], 99, 0, "won", "red", "elimination"],
    [{ 2: "red:dog", 7: "red:cat", 0: "blue:rat" }, [2, 1], 99, 100, "won", "red", "immobilization"],
    [{ 42: "red:cat", 6: "blue:dog" }, [42, 43], 98, 99, "playing", null, ""],
    [{ 42: "red:cat", 6: "blue:dog" }, [42, 43], 99, 100, "drawn", null, "no-capture"],
    [{ 42: "red:wolf", 43: "blue:cat", 6: "blue:dog" }, [42, 43], 99, 0, "playing", null, ""],
  ];
  for (const [spec, [src, dst], before, after, status, winner, reason] of rows) {
    const snap = sparseSnapshot(spec, { noCapturePlies: before });
    const next = commit(snap, { src, dst });
    assert.equal(next.noCapturePlies, after);
    assert.equal(next.status, status);
    assert.equal(next.winner, winner);
    assert.equal(next.reason, reason);
    assert.equal(next.toPlay, "blue", "to-play flips even when terminal");
    assert.equal(next.rev, snap.rev + 1);
    assert.equal(next.history.length, 1);
  }
});

test("repetition adjudication rows", () => {
  const seq = [[42, 43], [6, 5], [43, 42], [5, 6], [42, 43], [6, 5], [43, 42], [5, 6]];
  const play = (plies, quietBefore) => {
    let snap = sparseSnapshot({ 42: "red:cat", 6: "blue:dog" }, { noCapturePlies: quietBefore });
    for (const [src, dst] of seq.slice(0, plies)) snap = commit(snap, { src, dst });
    return snap;
  };
  const seven = play(7, 0);
  assert.equal(seven.status, "playing");
  assert.equal(seven.noCapturePlies, 7);
  const eight = play(8, 0);
  assert.equal(eight.status, "drawn");
  assert.equal(eight.winner, null);
  assert.equal(eight.reason, "repetition");
  assert.equal(eight.rev, 8);
  assert.equal(eight.toPlay, "red");
  assert.equal(eight.noCapturePlies, 8);
  const precedence = play(8, 92);
  assert.equal(precedence.reason, "repetition", "repetition precedes no-capture");
  assert.equal(precedence.noCapturePlies, 100);
});

test("opening handshake", () => {
  const g = createGame("red");
  const red = legalMoves(g.board, "red");
  assert.equal(red.length, 24);
  assert.deepEqual(red[0], { src: 42, dst: 35 });
  assert.deepEqual(red[23], { src: 62, dst: 61 });
  const blue = legalMoves(g.board, "blue");
  assert.equal(blue.length, 24);
  assert.deepEqual(blue[0], { src: 0, dst: 1 });
  const s1 = commit(g, red[0]);
  assert.equal(s1.board[42], null);
  assert.deepEqual(s1.board[35], { owner: "red", kind: "elephant" });
  assert.equal(s1.noCapturePlies, 1);
  assert.deepEqual(s1.history, [{ src: 42, dst: 35 }]);
  assert.equal(s1.toPlay, "blue");
});

test("forfeit retains position and bumps rev once", () => {
  const g = commit(createGame("red"), { src: 42, dst: 35 });
  const f = forfeit(g, "blue", "invalid-move");
  assert.equal(f.rev, g.rev + 1);
  assert.equal(f.status, "forfeited");
  assert.equal(f.winner, "red");
  assert.equal(f.reason, "invalid-move");
  assert.deepEqual(f.board, g.board);
  assert.deepEqual(f.history, g.history);
  assert.equal(f.toPlay, g.toPlay);
  assert.equal(f.noCapturePlies, g.noCapturePlies);
});

test("commit rejects illegal moves", () => {
  assert.throws(() => commit(createGame("red"), { src: 42, dst: 44 }), /illegal/);
});
