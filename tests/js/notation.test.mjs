import { test } from "node:test";
import assert from "node:assert/strict";
import { squareLabel, moveLabel, wireToLabel } from "../../ui/js/notation.js";

test("square labels use unflipped files a-g and ranks 9-1", () => {
  assert.equal(squareLabel(0, 0), "a9");
  assert.equal(squareLabel(0, 6), "g9");
  assert.equal(squareLabel(8, 0), "a1");
  assert.equal(squareLabel(8, 6), "g1");
  assert.equal(squareLabel(8, 3), "d1"); // Red den
  assert.equal(squareLabel(0, 3), "d9"); // Blue den
  assert.equal(squareLabel(6, 6), "g3"); // Red rat start (square 48)
  assert.equal(squareLabel(-1, 0), "?");
});

test("quiet step", () => {
  assert.equal(moveLabel({ fr: 6, fc: 6, tr: 5, tc: 6, piece: "RAT", side: "BOTTOM" }), "Rat g3-g4");
});

test("capture names the victim", () => {
  assert.equal(
    moveLabel({ fr: 4, fc: 2, tr: 4, tc: 3, piece: "RAT", side: "TOP", capture: true }, "ELEPHANT"),
    "Rat c5xd5 (Elephant)",
  );
});

test("jump uses the leap marker; jump capture keeps x", () => {
  assert.equal(moveLabel({ fr: 2, fc: 0, tr: 2, tc: 3, piece: "TIGER", side: "BOTTOM", jump: true }), "Tiger a7»d7");
  assert.equal(
    moveLabel({ fr: 2, fc: 0, tr: 2, tc: 3, piece: "TIGER", side: "BOTTOM", jump: true, capture: true }, "DOG"),
    "Tiger a7xd7 (Dog)",
  );
});

test("den entry is called out for both colours", () => {
  assert.equal(moveLabel({ fr: 1, fc: 3, tr: 0, tc: 3, piece: "CAT", side: "BOTTOM" }), "Cat d8-d9 den!");
  assert.equal(moveLabel({ fr: 7, fc: 3, tr: 8, tc: 3, piece: "DOG", side: "TOP" }), "Dog d2-d1 den!");
  // Stepping toward your own den is not a den move.
  assert.equal(moveLabel({ fr: 7, fc: 3, tr: 8, tc: 3, piece: "DOG", side: "BOTTOM" }), "Dog d2-d1");
});

test("wire strings round-trip to labels", () => {
  assert.equal(wireToLabel("6,6-5,6:RAT:0:0"), "Rat g3-g4");
  assert.equal(wireToLabel("4,2-4,3:RAT:1:0"), "Rat c5xd5");
  assert.equal(wireToLabel("2,0-2,3:TIGER:0:1"), "Tiger a7»d7");
  assert.equal(wireToLabel("garbage"), "garbage");
});
