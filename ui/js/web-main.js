// Browser entry: engine lives in a Web Worker, UI is the shared app.
// (Desktop uses ui/js/bootstrap.js directly with a native transport.)
import { createWorkerTransport } from "./worker-client.js";

window.__jungleTransport = createWorkerTransport(new Worker("js/worker.js"));
await import("./bootstrap.js");
