// Sound effects: tiny WebAudio synth (no audio assets needed).
// Silent no-op when WebAudio is unavailable or muted. Mute persists.

function blip(ctx, freq, dur, type, gain, when = 0) {
  const t = ctx.currentTime + when;
  const osc = ctx.createOscillator();
  const g = ctx.createGain();
  osc.type = type;
  osc.frequency.setValueAtTime(freq, t);
  g.gain.setValueAtTime(0.0001, t);
  g.gain.exponentialRampToValueAtTime(gain, t + 0.012);
  g.gain.exponentialRampToValueAtTime(0.0001, t + dur);
  osc.connect(g).connect(ctx.destination);
  osc.start(t);
  osc.stop(t + dur + 0.05);
}

export class Sfx {
  /**
   * @param {object} deps.ctxFactory () => AudioContext|null — called lazily
   *   on the first user-gesture sound so autoplay policies are satisfied.
   * @param {object} deps.storage getItem/setItem store (localStorage-like).
   */
  constructor({ ctxFactory = null, storage = null } = {}) {
    this.ctxFactory = ctxFactory;
    this.storage = storage;
    this.ctx = null;
    try {
      this.muted = storage ? storage.getItem("jungle-muted") === "1" : false;
    } catch {
      this.muted = false;
    }
  }

  ensure() {
    if (this.ctx || !this.ctxFactory) return this.ctx;
    try {
      this.ctx = this.ctxFactory();
    } catch {
      this.ctx = null;
    }
    return this.ctx;
  }

  setMuted(m) {
    this.muted = !!m;
    try {
      if (this.storage) this.storage.setItem("jungle-muted", this.muted ? "1" : "0");
    } catch {
      /* private mode etc. */
    }
  }

  select() {
    if (this.muted) return;
    const ctx = this.ensure();
    if (ctx) blip(ctx, 740, 0.05, "sine", 0.08);
  }

  jump() {
    if (this.muted) return;
    const ctx = this.ensure();
    if (ctx) {
      blip(ctx, 380, 0.1, "sine", 0.12);
      blip(ctx, 640, 0.14, "sine", 0.14, 0.07);
    }
  }

  illegal() {
    if (this.muted) return;
    const ctx = this.ensure();
    if (ctx) blip(ctx, 140, 0.14, "square", 0.08);
  }

  lose() {
    if (this.muted) return;
    const ctx = this.ensure();
    if (ctx) [392, 330, 262].forEach((f, i) => blip(ctx, f, 0.2, "triangle", 0.16, i * 0.13));
  }

  draw() {
    if (this.muted) return;
    const ctx = this.ensure();
    if (ctx) [330, 330].forEach((f, i) => blip(ctx, f, 0.18, "triangle", 0.14, i * 0.16));
  }

  move() {
    if (this.muted) return;
    const ctx = this.ensure();
    if (ctx) blip(ctx, 520, 0.09, "triangle", 0.18);
  }

  capture() {
    if (this.muted) return;
    const ctx = this.ensure();
    if (ctx) {
      blip(ctx, 300, 0.12, "square", 0.12);
      blip(ctx, 190, 0.16, "triangle", 0.2, 0.05);
    }
  }

  win() {
    if (this.muted) return;
    const ctx = this.ensure();
    if (ctx) [392, 494, 587, 784].forEach((f, i) => blip(ctx, f, 0.22, "triangle", 0.18, i * 0.11));
  }
}
