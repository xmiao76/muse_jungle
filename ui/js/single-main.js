// Single-file (release/index.html) entry setup. The bundler injects
// ENGINE_WASM_B64 / ARENA_WASM_B64 / ARENA_INFO / WORKER_SOURCE globals,
// calls setupSingleFile(), then runs the shared bootstrap. As a module it
// only defines functions; nothing here executes on import.
import { createWorkerTransport } from "./worker-client.js";
import { createWasmTransport } from "./wasm-transport.js";

export function decodeB64(b64, atobFn = globalThis.atob) {
  const bin = atobFn(b64);
  const out = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i++) out[i] = bin.charCodeAt(i);
  return out;
}

function withTimeout(promise, timeoutMs, label) {
  if (!Number.isFinite(timeoutMs) || timeoutMs < 0) return promise;
  let timer = null;
  const timeout = new Promise((_, reject) => {
    timer = setTimeout(() => reject(new Error(label)), timeoutMs);
  });
  return Promise.race([promise, timeout]).finally(() => clearTimeout(timer));
}

/**
 * Choose worker or main-thread engine exactly once, using a dedicated
 * read-only `info` readiness probe. Calls are queued behind that decision.
 * After the worker is chosen, a failing/timing-out stateful call is NOT
 * replayed on a fresh fallback session: it is surfaced to the caller, which
 * can resync from the original session with read-only status/snapshot.
 *
 * `timeoutMs` remains the probe timeout for compatibility; callTimeoutMs is
 * a generous per-call ceiling after the probe.
 */
export function createSingleTransport({
  workerTransport,
  getFallback,
  timeoutMs = 5000,
  probeTimeoutMs = timeoutMs,
  callTimeoutMs = 30_000,
  onFallback,
} = {}) {
  let decision = workerTransport ? "pending" : "fallback";
  let decisionPromise = null;
  let fallbackPromise = null;
  let queue = Promise.resolve();

  const fallback = () => (fallbackPromise ??= getFallback());

  function decide() {
    if (decisionPromise) return decisionPromise;
    decisionPromise = (async () => {
      if (!workerTransport) {
        decision = "fallback";
        return decision;
      }
      try {
        await withTimeout(
          workerTransport.invoke("info", {}),
          probeTimeoutMs,
          "worker startup timeout",
        );
        decision = "worker";
      } catch (err) {
        decision = "fallback";
        if (onFallback) onFallback(err);
      }
      return decision;
    })();
    return decisionPromise;
  }

  async function dispatch(method, params) {
    const chosen = await decide();
    if (chosen === "fallback") {
      return (await fallback()).invoke(method, params);
    }
    return withTimeout(
      workerTransport.invoke(method, params),
      callTimeoutMs,
      `worker call timeout: ${method}`,
    );
  }

  function invoke(method, params = {}) {
    const result = queue.then(
      () => dispatch(method, params),
      () => dispatch(method, params),
    );
    queue = result.catch(() => {});
    return result;
  }

  return {
    invoke,
    ready: decide,
    get usingFallback() {
      return decision === "fallback";
    },
    get decision() {
      return decision;
    },
  };
}

export function setupSingleFile(g = globalThis) {
  const engineBytes = decodeB64(g.ENGINE_WASM_B64);
  g.__jungleArenaInfo = { ...g.ARENA_INFO, bytesB64: g.ARENA_WASM_B64 };
  let workerTransport = null;
  try {
    const url = URL.createObjectURL(
      new Blob([g.WORKER_SOURCE], { type: "text/javascript" }),
    );
    workerTransport = createWorkerTransport(new Worker(url), { engineBytes });
  } catch {
    workerTransport = null;
  }
  g.__jungleTransport = createSingleTransport({
    workerTransport,
    getFallback: () =>
      createWasmTransport({ bytes: engineBytes, clock: () => Date.now() }),
    onFallback: () => {
      g.__jungleBackendNote = "main-thread fallback (worker unavailable)";
    },
  });
}
