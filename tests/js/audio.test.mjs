import { test } from "node:test";
import assert from "node:assert/strict";
import { Sfx } from "../../ui/js/audio.js";

function memStorage() {
  const m = new Map();
  return {
    getItem: (k) => (m.has(k) ? m.get(k) : null),
    setItem: (k, v) => m.set(k, v),
  };
}

function stubCtxFactory(log) {
  return () => {
    log.push("created");
    const param = () => ({ setValueAtTime() {}, exponentialRampToValueAtTime() {} });
    return {
      currentTime: 0,
      destination: {},
      createOscillator: () => {
        log.push("osc");
        return {
          type: "",
          frequency: param(),
          connect: () => ({ connect() {} }),
          start() {},
          stop() {},
        };
      },
      createGain: () => ({ gain: param(), connect: () => ({}) }),
    };
  };
}

test("sounds are silent until unmuted-and-available, then play", () => {
  const log = [];
  const sfx = new Sfx({ ctxFactory: stubCtxFactory(log), storage: memStorage() });
  sfx.move();
  assert.deepEqual(log, ["created", "osc"]);
  sfx.setMuted(true);
  const n = log.length;
  sfx.move();
  sfx.capture();
  sfx.win();
  assert.equal(log.length, n); // muted: factory untouched, nothing scheduled
  sfx.setMuted(false);
  sfx.capture();
  assert.ok(log.length >= n + 2); // capture schedules two blips
});

test("extended palette: select, jump, illegal, lose, draw all schedule", () => {
  const log = [];
  const sfx = new Sfx({ ctxFactory: stubCtxFactory(log), storage: memStorage() });
  for (const fn of ["select", "jump", "illegal", "lose", "draw"]) {
    const n = log.length;
    sfx[fn]();
    assert.ok(log.length > n, `${fn} schedules a blip`);
  }
  sfx.setMuted(true);
  const n = log.length;
  for (const fn of ["select", "jump", "illegal", "lose", "draw"]) sfx[fn]();
  assert.equal(log.length, n); // all silent while muted
});

test("mute persists across instances", () => {
  const storage = memStorage();
  const a = new Sfx({ storage });
  a.setMuted(true);
  const b = new Sfx({ storage });
  assert.equal(b.muted, true);
});

test("no factory means permanent silent mode, never throws", () => {
  const sfx = new Sfx({});
  sfx.move();
  sfx.capture();
  sfx.win();
  sfx.setMuted(true);
  sfx.move();
});
