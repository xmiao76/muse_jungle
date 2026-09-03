// Main-thread transport over a Web Worker. `worker` is a Worker-like with
// postMessage/addEventListener("message") — injectable for tests.

export function createWorkerTransport(worker) {
  let nextId = 1;
  const pending = new Map();
  worker.addEventListener("message", (evt) => {
    const { id, ok, value, error } = evt.data || {};
    const entry = pending.get(id);
    if (!entry) return;
    pending.delete(id);
    if (ok) entry.resolve(value);
    else entry.reject(new Error(error || "worker-error"));
  });
  function invoke(method, params = {}) {
    const id = nextId++;
    return new Promise((resolve, reject) => {
      pending.set(id, { resolve, reject });
      worker.postMessage({ id, method, params });
    });
  }
  return { invoke };
}
