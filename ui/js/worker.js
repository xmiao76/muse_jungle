// Web Worker shell: hosts the engine off the main thread. Classic worker
// script (only dynamic import(), so `new Worker("worker.js")` needs no
// extra options). worker-handler.js owns the message protocol and
// wasm-transport.js owns the engine ABI; this file only wires I/O.
// Engine bytes come from the client's pre-seed message when present
// (single-file build), else from fetching the sibling artifact.
let dispatchPromise = null;
function dispatcher() {
  if (!dispatchPromise) {
    dispatchPromise = (async () => {
      const { createMessageHandler, createWorkerDispatcher } = await import("./worker-handler.js");
      const { createWasmTransport } = await import("./wasm-transport.js");
      return createWorkerDispatcher(async () =>
        createMessageHandler(async (seedBytes) => {
          let bytes = seedBytes;
          if (!bytes) {
            const res = await fetch("jungle_engine.wasm");
            if (!res.ok) throw new Error(`engine download failed: ${res.status}`);
            bytes = new Uint8Array(await res.arrayBuffer());
          }
          return createWasmTransport({ bytes, clock: () => Date.now() });
        }),
      );
    })().catch((err) => {
      dispatchPromise = null;
      throw err;
    });
  }
  return dispatchPromise;
}

self.onmessage = async (evt) => {
  const msg = evt.data || {};
  try {
    self.postMessage(await (await dispatcher())(msg));
  } catch (err) {
    self.postMessage({
      id: Number.isInteger(msg.id) ? msg.id : null,
      ok: false,
      error: String((err && err.message) || err),
    });
  }
};
