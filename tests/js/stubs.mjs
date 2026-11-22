// Dependency-free DOM + canvas stubs for UI smoke tests.
// Element stubs fail loudly on unknown members (Proxy) to catch API misuse.
import assert from "node:assert/strict";

export function makeElement(id, kind = "div") {
  const listeners = {};
  const target = {
    id,
    kind,
    hidden: false,
    textContent: "",
    innerHTML: "",
    value: kind === "select" ? "" : undefined,
    checked: false,
    disabled: false,
    scrollTop: 0,
    scrollHeight: 0,
    style: {},
    dataset: {},
    classList: {
      _s: new Set(),
      add(c) { this._s.add(c); },
      remove(c) { this._s.delete(c); },
      toggle(c) { this._s.has(c) ? this._s.delete(c) : this._s.add(c); },
      contains(c) { return this._s.has(c); },
    },
    attrs: {},
    setAttribute(k, v) { this.attrs[k] = String(v); },
    getAttribute(k) { return k in this.attrs ? this.attrs[k] : null; },
    focus() { this.focused = true; },
    focused: false,
    async click() { await this.fire("click", {}); },
    addEventListener(type, fn) {
      (listeners[type] = listeners[type] || []).push(fn);
    },
    async fire(type, evt = {}) {
      for (const fn of listeners[type] || []) await fn({ preventDefault() {}, ...evt });
    },
    getBoundingClientRect() {
      return { left: 0, top: 0, width: this.width || 0, height: this.height || 0 };
    },
  };
  // Mirror the DOM: setting innerHTML updates the text content too.
  let html = target.innerHTML;
  Object.defineProperty(target, "innerHTML", {
    get() {
      return html;
    },
    set(v) {
      html = String(v);
      target.textContent = html.replace(/<[^>]*>/g, "");
    },
  });
  return new Proxy(target, {
    get(t, p) {
      if (p in t) return t[p];
      throw new Error(`stub element #${id} has no member ${String(p)}`);
    },
    set(t, p, v) {
      t[p] = v;
      return true;
    },
  });
}

export function makeDocument(ids) {
  const els = {};
  for (const [id, kind] of Object.entries(ids)) els[id] = makeElement(id, kind);
  return {
    els,
    getElementById(id) {
      if (!els[id]) throw new Error(`no stub element #${id}`);
      return els[id];
    },
  };
}

const CTX_METHODS = new Set([
  "clearRect", "fillRect", "strokeRect", "beginPath", "moveTo", "lineTo",
  "quadraticCurveTo", "arc", "ellipse", "fill", "stroke", "closePath",
  "fillText", "strokeText", "measureText", "setTransform", "save", "restore",
  "translate", "scale", "rotate", "clip",
]);

const CTX_PROPS = new Set([
  "fillStyle", "strokeStyle", "lineWidth", "font", "textAlign",
  "textBaseline", "globalAlpha", "lineCap", "lineJoin",
]);

export function makeCtx2D(log) {
  const state = {};
  return new Proxy(
    {},
    {
      get(_, p) {
        if (CTX_PROPS.has(p)) return state[p];
        if (CTX_METHODS.has(p)) {
          return (...args) => {
            log.push([p, ...args]);
            if (p === "measureText") return { width: 10 };
            return undefined;
          };
        }
        throw new Error(`stub ctx has no member ${String(p)}`);
      },
      set(_, p, v) {
        if (!CTX_PROPS.has(p)) throw new Error(`stub ctx cannot set ${String(p)}`);
        state[p] = v;
        return true;
      },
    },
  );
}

export function makeCanvas(log, w = 800, h = 600) {
  const el = makeElement("board", "canvas");
  el.width = w;
  el.height = h;
  const ctx = makeCtx2D(log);
  el.getContext = (kind) => {
    assert.equal(kind, "2d");
    return ctx;
  };
  return { el, ctx };
}

export const APP_IDS = {
  "screen-menu": "section",
  "screen-game": "section",
  "setup-difficulty": "div",
  "setup-first": "div",
  "opt-diff-easy": "button",
  "opt-diff-medium": "button",
  "opt-diff-hard": "button",
  "opt-first-human": "button",
  "opt-first-ai": "button",
  "loading-status": "p",
  "btn-retry": "button",
  "live-status": "div",
  "selected-detail": "div",
  "setup-aivai": "input",
  "btn-start": "button",
  "btn-help": "button",
  "menu-info": "p",
  "github-link": "a",
  "arena-box": "div",
  "btn-download-arena": "button",
  "arena-info": "p",
  "board": "canvas",
  "turn-label": "div",
  "thinking": "div",
  "status-counts": "div",
  "move-list": "div",
  "captured-tray": "div",
  "btn-undo": "button",
  "btn-flip": "button",
  "btn-mute": "button",
  "btn-menu2": "button",
  "overlay-help": "div",
  "help-body": "div",
  "btn-close-help": "button",
  "overlay-end": "div",
  "end-title": "h2",
  "end-text": "p",
  "help-dialog": "div",
  "btn-rematch": "button",
  "btn-endmenu": "button",
};
