import { test } from "node:test";
import assert from "node:assert/strict";
import { BridgeClient, encodeMove, parseSnapshot } from "../../ui/js/client.js";

test("encodeMove mirrors the engine/corpus format", () => {
  assert.equal(
    encodeMove({ fr: 2, fc: 0, tr: 3, tc: 0, piece: "RAT", side: "TOP", capture: false, jump: false }),
    "2,0-3,0:RAT:0:0",
  );
  assert.equal(
    encodeMove({ fr: 3, fc: 0, tr: 3, tc: 3, piece: "TIGER", side: "BOTTOM", capture: true, jump: true }),
    "3,0-3,3:TIGER:1:1",
  );
});

test("parseSnapshot decodes the corpus alphabet to engine names", () => {
  const s = parseSnapshot("N" + ".".repeat(61) + "e");
  assert.equal(s.length, 63);
  assert.deepEqual(s[0], { side: "TOP", kind: "LION" });
  assert.deepEqual(s[62], { side: "BOTTOM", kind: "ELEPHANT" });
  assert.equal(s[31], null);
});

test("parseSnapshot rejects bad input", () => {
  assert.equal(parseSnapshot("N".repeat(62)), null);
  assert.equal(parseSnapshot("N".repeat(64)), null);
  assert.equal(parseSnapshot("X" + ".".repeat(62)), null);
  assert.equal(parseSnapshot(null), null);
  assert.equal(parseSnapshot(42), null);
});

test("stale AI replies are dropped after a new game", async () => {
  let release;
  const gate = new Promise((res) => {
    release = res;
  });
  const calls = [];
  const transport = {
    async invoke(method, params) {
      calls.push(method);
      if (method === "newGame") return { side: "TOP" };
      if (method === "aiMove") {
        await gate;
        return { move: "late", side: "BOTTOM" };
      }
      return {};
    },
  };
  const client = new BridgeClient(transport);
  const pending = client.aiMove({});
  await client.newGame("TOP"); // bumps generation
  release("go");
  assert.equal(await pending, null);
  assert.deepEqual(calls, ["aiMove", "newGame"]);
});

test("fresh AI replies pass through", async () => {
  const transport = { async invoke() { return { move: "m" }; } };
  const client = new BridgeClient(transport);
  assert.deepEqual(await client.aiMove({}), { move: "m" });
});
