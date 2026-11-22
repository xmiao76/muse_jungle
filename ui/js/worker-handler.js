// Worker-side message plumbing (no rules here either: everything is
// delegated to the engine transport). Tested in Node with a stub transport;
// ui/js/worker.js is the thin browser shell around this module.
//
// Pre-seeded engine bytes: a `{ t: "engine-bytes", bytes }` message sent
// before the first RPC is stored and handed to `getTransport(seedBytes)`
// when the transport is first built (null when unseeded). This lets the
// single-file build hand the embedded engine to a Blob-URL worker, which
// cannot fetch() under file://.

/**
 * Lazily load a message handler and convert any setup/dispatch failure into
 * the same RPC error envelope, instead of leaving the caller's pending
 * promise unsettled forever. A failed load is not memoized, so a later
 * message may retry it.
 */
export function createWorkerDispatcher(loadHandler) {
  let handlerPromise = null;
  const getHandler = () => {
    if (!handlerPromise) {
      handlerPromise = Promise.resolve()
        .then(loadHandler)
        .catch((err) => {
          handlerPromise = null;
          throw err;
        });
    }
    return handlerPromise;
  };
  return async function dispatch(msg) {
    try {
      return await (await getHandler())(msg);
    } catch (err) {
      return {
        id: msg && Number.isInteger(msg.id) ? msg.id : null,
        ok: false,
        error: String((err && err.message) || err),
      };
    }
  };
}

export function createMessageHandler(getTransport) {
  let transportPromise = null;
  let seedBytes = null;
  const transport = () => (transportPromise ??= getTransport(seedBytes));
  return async function onMessage(msg) {
    if (msg && msg.t === "engine-bytes") {
      const accepted = transportPromise === null;
      if (accepted) seedBytes = msg.bytes;
      return { id: null, ok: true, seeded: accepted };
    }
    const { id, method, params } = msg || {};
    if (!Number.isInteger(id) || typeof method !== "string") {
      return { id: id ?? null, ok: false, error: "bad-envelope" };
    }
    try {
      const value = await (await transport()).invoke(method, params || {});
      return { id, ok: true, value };
    } catch (err) {
      return { id, ok: false, error: String((err && err.message) || err) };
    }
  };
}
