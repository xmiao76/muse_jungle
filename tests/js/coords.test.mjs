import { test } from "node:test";
import assert from "node:assert/strict";
import { viewSquare, engineSquare, squareToPoint, pointToSquare, allSquares } from "../../ui/js/coords.js";

test("flip is a 180-degree rotation and self-inverse", () => {
  assert.deepEqual(viewSquare(0, 0, true), { r: 8, c: 6 });
  assert.deepEqual(viewSquare(8, 6, true), { r: 0, c: 0 });
  assert.deepEqual(viewSquare(3, 4, false), { r: 3, c: 4 });
  for (const { r, c } of allSquares()) {
    const v = viewSquare(r, c, true);
    assert.deepEqual(engineSquare(v.r, v.c, true), { r, c });
    const v2 = viewSquare(r, c, false);
    assert.deepEqual(engineSquare(v2.r, v2.c, false), { r, c });
  }
});

test("square centers and point picking round-trip", () => {
  const sq = 40;
  for (const { r, c } of allSquares()) {
    for (const flip of [false, true]) {
      const v = viewSquare(r, c, flip);
      const p = squareToPoint(v.r, v.c, sq);
      assert.deepEqual(pointToSquare(p.x, p.y, sq, flip), { r, c });
    }
  }
});

test("point picking rejects outside points", () => {
  const sq = 40;
  assert.equal(pointToSquare(-1, 20, sq, false), null);
  assert.equal(pointToSquare(20, 400, sq, false), null);
  assert.equal(pointToSquare(7 * 40, 0, sq, false), null);
  assert.equal(pointToSquare(0, 9 * 40, sq, true), null);
});

test("allSquares covers 63 distinct engine squares", () => {
  const all = allSquares();
  assert.equal(all.length, 63);
  assert.equal(new Set(all.map(({ r, c }) => `${r},${c}`)).size, 63);
});
