// Worker-side message plumbing (no rules here either: everything is
// delegated to the engine transport). Tested in Node with a stub transport;
// ui/js/worker.js is the thin browser shell around this module.

export function createMessageHandler(getTransport) {
  let transportPromise = null;
  const transport = () => (transportPromise ??= getTransport());
  return async function onMessage(msg) {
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
