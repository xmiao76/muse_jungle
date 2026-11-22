import { test } from "node:test";
import assert from "node:assert/strict";
import { computeLayout, FRAME_RATIO, MIN_W, MIN_H, PAD } from "../../ui/js/layout.js";

test("7x9 board fits and centers", () => {
  const l = computeLayout(800, 600);
  assert.equal(l.w, l.sq * 7);
  assert.equal(l.h, l.sq * 9);
  assert.ok(l.sq >= 8);
  assert.equal(l.x, Math.floor((800 - l.w) / 2));
  assert.equal(l.y, Math.floor((600 - l.h) / 2));
  assert.ok(l.x + l.w <= 800 && l.y + l.h <= 600);
});

test("narrow portrait constrains by width", () => {
  const l = computeLayout(300, 900);
  assert.equal(l.sq, Math.floor((300 - PAD * 2) / (7 + 2 * FRAME_RATIO)));
});

test("short landscape constrains by height", () => {
  const l = computeLayout(1200, 300);
  assert.equal(l.sq, Math.floor((300 - PAD * 2) / (9 + 2 * FRAME_RATIO)));
});

test("minimum window constants are sane", () => {
  assert.ok(MIN_W > 100 && MIN_H > 200);
  const l = computeLayout(MIN_W, MIN_H);
  assert.ok(l.sq >= 8);
});

test("frame band and coordinate labels fit inside the canvas", () => {
  for (const [vw, vh] of [[800, 600], [360, 640], [768, 1024], [1280, 720], [320, 320]]) {
    const l = computeLayout(vw, vh);
    const band = Math.max(6, l.sq * 0.22);
    assert.ok(l.x - band >= 0 && l.y - band >= 0, `${vw}x${vh}: frame starts inside`);
    assert.ok(l.x + l.w + band <= vw && l.y + l.h + band <= vh, `${vw}x${vh}: frame ends inside`);
  }
});
