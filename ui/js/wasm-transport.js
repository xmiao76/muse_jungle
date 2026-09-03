// WebAssembly bridge transport: drives the compiled engine (jungle_rpc ABI)
// with no game rules in JS. JSON in, JSON out; the engine owns sessions.
//
//   const t = await createWasmTransport({ bytes, clock });
//   await t.invoke("newGame", { first: "TOP" });
//
// `bytes` is the .wasm file contents, `clock` returns ms (Date.now in
// browsers; injectable for tests). `ns` defaults to globalThis.WebAssembly.

const enc = new TextEncoder();
const dec = new TextDecoder();

export async function createWasmTransport({ bytes, clock, ns }) {
  const W = ns || globalThis.WebAssembly;
  if (!W) throw new Error("wasm-transport: WebAssembly unavailable");
  const nowMs = clock || (() => Date.now());
  const mod = await W.compile(bytes);
  const instance = await W.instantiate(mod, {
    env: { jungle_now_ms: () => BigInt(Math.floor(nowMs())) },
  });
  const ex = instance.exports;
  for (const name of ["memory", "jungle_alloc", "jungle_rpc", "jungle_free"]) {
    if (!ex[name]) throw new Error(`wasm-transport: missing export ${name}`);
  }
  const mem = () => new Uint8Array(ex.memory.buffer);

  function callRpc(handle, method, params) {
    const req = enc.encode(JSON.stringify({ h: handle, m: method, p: params }));
    const ptr = ex.jungle_alloc(req.length);
    if (!ptr) throw new Error("wasm-transport: request alloc failed");
    try {
      mem().set(req, ptr);
      const packed = ex.jungle_rpc(ptr, req.length);
      const rptr = Number(packed >> 32n);
      const rlen = Number(packed & 0xffffffffn);
      try {
        return JSON.parse(dec.decode(mem().slice(rptr, rptr + rlen)));
      } finally {
        ex.jungle_free(rptr, rlen);
      }
    } finally {
      ex.jungle_free(ptr, req.length);
    }
  }

  // One engine session per transport (matches one game view). The handle the
  // engine assigns at create is the only handle ever used here.
  const created = callRpc(0, "create", {});
  const handle = created.h;
  if (!Number.isInteger(handle)) throw new Error("wasm-transport: no session handle");

  // The wasm call is synchronous; keep the async transport shape and
  // serialize calls so a slow AI search never interleaves with a new game.
  let tail = Promise.resolve();
  function invoke(method, params = {}) {
    const run = () => callRpc(handle, method, params);
    const next = tail.then(run, run);
    tail = next.catch(() => {});
    return next;
  }

  return { invoke, handle };
}
