// Main-thread transport over a Web Worker. `worker` is a Worker-like with
// postMessage/addEventListener("message") — injectable for tests.
// `opts.engineBytes` (Uint8Array) pre-seeds the worker's engine before any
// RPC (see worker-handler.js); used by the single-file build.
//
// A worker `error`/`messageerror` is fatal for this transport: every
// pending call rejects instead of hanging forever, and later calls reject
// immediately with the same error.

export function createWorkerTransport(worker, opts = {}) {
  let nextId = 1;
  let fatalError = null;
  const pending = new Map();

  function rejectAll(err) {
    if (!fatalError) fatalError = err;
    for (const entry of pending.values()) entry.reject(fatalError);
    pending.clear();
  }

  worker.addEventListener("message", (evt) => {
    const { id, ok, value, error } = evt.data || {};
    const entry = pending.get(id);
    if (!entry) return;
    pending.delete(id);
    if (ok) entry.resolve(value);
    else entry.reject(new Error(error || "worker-error"));
  });
  if (typeof worker.addEventListener === "function") {
    const onError = (evt) => {
      const detail = (evt && (evt.message || evt.error?.message)) || "worker failed";
      rejectAll(new Error(String(detail)));
    };
    worker.addEventListener("error", onError);
    worker.addEventListener("messageerror", onError);
  }

  if (opts.engineBytes) {
    const copy = opts.engineBytes.slice ? opts.engineBytes.slice() : opts.engineBytes;
    try {
      worker.postMessage({ t: "engine-bytes", bytes: copy }, [copy.buffer]);
    } catch {
      worker.postMessage({ t: "engine-bytes", bytes: opts.engineBytes });
    }
  }
  function invoke(method, params = {}) {
    if (fatalError) return Promise.reject(fatalError);
    const id = nextId++;
    return new Promise((resolve, reject) => {
      pending.set(id, { resolve, reject });
      try {
        worker.postMessage({ id, method, params });
      } catch (err) {
        pending.delete(id);
        reject(err);
      }
    });
  }
  return {
    invoke,
    get fatalError() {
      return fatalError;
    },
  };
}
