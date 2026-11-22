// Single-file worker shell. NOT imported directly: tools/build_single_html.mjs
// bundles it (after wasm-transport.js and worker-handler.js, whose names it
// references) into the WORKER_SOURCE string for a Blob-URL worker. The
// engine must arrive via the client's pre-seed message — there is nothing
// to fetch under file://.
const __singleHandler = createMessageHandler(async (seedBytes) => {
  if (!seedBytes) throw new Error("single-file worker: engine bytes not seeded");
  return createWasmTransport({ bytes: seedBytes, clock: () => Date.now() });
});
self.onmessage = async (evt) => {
  self.postMessage(await __singleHandler(evt.data));
};
