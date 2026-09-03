// Web Worker shell: hosts the engine off the main thread. Classic worker
// script (only dynamic import(), so `new Worker("worker.js")` needs no
// extra options). worker-handler.js owns the message protocol and
// wasm-transport.js owns the engine ABI; this file only wires I/O.
let handlePromise = null;
function handler() {
  return (handlePromise ??= (async () => {
    const { createMessageHandler } = await import("./worker-handler.js");
    const { createWasmTransport } = await import("./wasm-transport.js");
    return createMessageHandler(async () => {
      const res = await fetch("jungle_engine.wasm");
      if (!res.ok) throw new Error(`engine download failed: ${res.status}`);
      const bytes = new Uint8Array(await res.arrayBuffer());
      return createWasmTransport({ bytes, clock: () => Date.now() });
    });
  })());
}

self.onmessage = async (evt) => {
  self.postMessage(await (await handler())(evt.data));
};
