// Worker plumbing tests (no engine, no DOM): worker-handler dispatches to
// a stub transport, worker-client routes replies, and the pair works joined
// through a loopback fake worker.
import { test } from "node:test";
import assert from "node:assert/strict";
import { createMessageHandler, createWorkerDispatcher } from "../../ui/js/worker-handler.js";
import { createWorkerTransport } from "../../ui/js/worker-client.js";

function stubTransport() {
  return {
    calls: [],
    async invoke(method, params) {
      this.calls.push([method, params]);
      if (method === "boom") throw new Error("kaboom");
      return { echo: [method, params] };
    },
  };
}

test("handler answers and serializes transport errors", async () => {
  const stub = stubTransport();
  const handle = createMessageHandler(async () => stub);
  assert.deepEqual(await handle({ id: 1, method: "status", params: {} }), {
    id: 1, ok: true, value: { echo: ["status", {}] },
  });
  const err = await handle({ id: 2, method: "boom", params: {} });
  assert.equal(err.id, 2);
  assert.equal(err.ok, false);
  assert.match(err.error, /kaboom/);
  assert.deepEqual(await handle({ id: null, method: "status" }), {
    id: null, ok: false, error: "bad-envelope",
  });
});

test("handler builds the transport lazily and once", async () => {
  let builds = 0;
  const handle = createMessageHandler(async () => {
    builds++;
    return stubTransport();
  });
  await handle({ id: 1, method: "a", params: {} });
  await handle({ id: 2, method: "b", params: {} });
  assert.equal(builds, 1);
});

function loopbackPair(handler) {
  // Fake worker: client's postMessage feeds the handler; the reply is
  // delivered back to the client's message listener on a macrotask.
  const listeners = new Map();
  const worker = {
    addEventListener(type, fn) {
      (listeners.get(type) || listeners.set(type, []).get(type)).push(fn);
    },
    postMessage(msg) {
      handler(msg).then((data) => {
        for (const fn of listeners.get("message") || []) fn({ data });
      });
    },
  };
  return worker;
}

test("client pre-seeds engine bytes before the first RPC", async () => {
  const stub = stubTransport();
  let gotSeed = "unset";
  const worker = loopbackPair(createMessageHandler(async (seedBytes) => {
    gotSeed = seedBytes;
    return stub;
  }));
  const bytes = new Uint8Array([0, 97, 115, 109, 9, 9]);
  const t = createWorkerTransport(worker, { engineBytes: bytes });
  const res = await t.invoke("info", {});
  assert.deepEqual(res, { echo: ["info", {}] });
  assert.deepEqual([...gotSeed], [...bytes]);
  // The caller's buffer was not transferred away (client sends a copy).
  assert.equal(bytes.length, 6);
});

test("client rejects pending calls when the worker errors", async () => {
  const listeners = new Map();
  const worker = {
    addEventListener(type, fn) {
      (listeners.get(type) || listeners.set(type, []).get(type)).push(fn);
    },
    postMessage() {},
  };
  const t = createWorkerTransport(worker);
  const pending = t.invoke("status", {});
  for (const fn of listeners.get("error") || []) fn({ message: "boom" });
  await assert.rejects(pending, /boom/);
  await assert.rejects(() => t.invoke("status", {}), /boom/);
});

test("worker dispatcher converts setup failure to an RPC error and retries", async () => {
  let attempts = 0;
  const dispatch = createWorkerDispatcher(async () => {
    attempts++;
    if (attempts === 1) throw new Error("setup kaboom");
    return createMessageHandler(async () => stubTransport());
  });
  assert.deepEqual(await dispatch({ id: 7, method: "status", params: {} }), {
    id: 7, ok: false, error: "setup kaboom",
  });
  assert.deepEqual(await dispatch({ id: 8, method: "status", params: {} }), {
    id: 8, ok: true, value: { echo: ["status", {}] },
  });
  assert.equal(attempts, 2);
});

test("client + handler round-trip through a loopback worker", async () => {
  const stub = stubTransport();
  const worker = loopbackPair(createMessageHandler(async () => stub));
  const t = createWorkerTransport(worker);
  const res = await t.invoke("newGame", { first: "TOP" });
  assert.deepEqual(res, { echo: ["newGame", { first: "TOP" }] });
  assert.deepEqual(stub.calls, [["newGame", { first: "TOP" }]]);
});
