// Browser entry: engine lives in a Web Worker, UI is the shared app.
// (Desktop uses ui/js/bootstrap.js directly with a native transport.)
import { createWorkerTransport } from "./worker-client.js";

window.__jungleTransport = createWorkerTransport(new Worker("js/worker.js"));
try {
  // Arena download metadata is emitted next to the site by build_web.sh.
  const res = await fetch("arena-info.json");
  if (res.ok) {
    const j = await res.json();
    window.__jungleArenaInfo = { ...j, url: j.filename };
  }
} catch {
  /* no arena-info.json: the Download box stays hidden */
}
await import("./bootstrap.js");
