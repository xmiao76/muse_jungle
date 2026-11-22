// Jungle UI state machine. No rule logic: all moves come from the bridge.
//
// deps: {
//   doc: { getElementById(id) }, canvas, ctx (2d, DPR transform applied by us),
//   transport: { invoke(method, params) }, sfx: Sfx instance,
//   raf: fn(cb), now: () => ms, timer: (fn, ms) => id,
//   matchMedia: (q) => ({matches}) | null,
// }

import { BridgeClient, encodeMove, parseSnapshot } from "./client.js";
import { computeLayout } from "./layout.js";
import { pointToSquare } from "./coords.js";
import { renderBoard } from "./renderer.js";

export const SIDE_NAME = { TOP: "Blue", BOTTOM: "Red" };
export const ANIM_MS = 180;

const HELP_HTML = `
<h2>How to play Jungle</h2>
<p><b>Goal.</b> Win by moving any piece into the enemy den (the gold square),
or by capturing every enemy piece. If you have no legal move on your turn, you
lose. ${"100"} plies without a capture is a draw.</p>
<p><b>Moving.</b> Click one of your pieces, then click a highlighted square.
Green dots are quiet moves; red rings are captures. Right-click (or click the
piece again) cancels. Red always moves first.</p>
<p><b>Ranks.</b> Elephant 8 &gt; Lion 7 &gt; Tiger 6 &gt; Leopard 5 &gt; Wolf 4
&gt; Dog 3 &gt; Cat 2 &gt; Rat 1. A piece captures equal or weaker enemies —
except an <b>untrapped Rat on land can kill the Elephant</b>, while the
Elephant can never take an untrapped Rat (a trapped Rat is fair game).</p>
<p><b>River.</b> Only the Rat swims. A Rat in water cannot be caught from land —
only by another swimming Rat.</p>
<p><b>Leaps.</b> Lion and Tiger jump across the river (Lion both directions,
Tiger east-west only). Any Rat swimming in the way blocks the leap.</p>
<p><b>Traps.</b> A piece on an enemy trap counts as rank 0: anything can
capture it, and while trapped it cannot capture an untrapped piece (it can
still step to an empty square or take another trapped piece). Leaving the
trap restores its rank. Your own traps are safe.</p>
<p><b>Den.</b> You may never enter your own den — but stepping into the enemy
den wins at once.</p>
<p><b>Controls.</b> Undo takes back moves until it is your turn again. Flip
rotates your view only (the game is unchanged). Mute silences the sounds.</p>`;

export function createApp(deps) {
  const { doc, canvas, transport } = deps;
  const raf = deps.raf || ((cb) => setTimeout(() => cb(Date.now()), 16));
  const now = deps.now || (() => Date.now());
  const timer = deps.timer || ((fn, ms) => setTimeout(fn, ms));
  const reducedMotion = (() => {
    try {
      return deps.matchMedia
        ? !!deps.matchMedia("(prefers-reduced-motion: reduce)").matches
        : false;
    } catch {
      return false;
    }
  })();

  const el = (id) => doc.getElementById(id);
  const client = new BridgeClient(transport);
  const sfx = deps.sfx;

  const S = {
    screen: "menu",
    humanSide: "BOTTOM",
    difficulty: "medium",
    aiVsAi: false,
    flip: false, // view-only; engine squares never change
    selected: null,
    hints: [],
    hover: null,
    lastMove: null,
    board: null,
    sideToMove: "BOTTOM",
    terminal: false,
    winner: null,
    draw: false,
    history: [],
    captured: [],
    thinking: false,
    error: null,
    layout: computeLayout(800, 600),
    dpr: 1,
    anim: null,
    aiToken: 0,
  };

  function show(id, on) {
    el(id).hidden = !on;
  }

  function showScreen(name) {
    S.screen = name;
    show("screen-menu", name === "menu");
    show("screen-game", name === "game");
  }

  function sideLabel(side) {
    const you = side === S.humanSide && !S.aiVsAi ? " (you)" : "";
    return `${SIDE_NAME[side]}${you}`;
  }

  function refreshPanels() {
    // Side chip keeps the same text (tests match textContent) with a color
    // dot so the side to move is readable at a glance.
    const chip = `<span class="side-chip ${S.sideToMove}" aria-hidden="true"></span>`;
    el("turn-label").innerHTML = S.terminal
      ? "Game over"
      : S.thinking
        ? `${chip}${sideLabel(S.sideToMove)} is thinking…`
        : `${chip}${sideLabel(S.sideToMove)} to move`;
    el("thinking").hidden = !(S.thinking || S.error);
    el("thinking").textContent = S.error
      ? `Engine error: ${S.error}`
      : "AI is thinking…";
    let blue = 0;
    let red = 0;
    if (S.board) {
      for (const p of S.board) {
        if (p) (p.side === "TOP" ? blue++ : red++);
      }
    }
    el("status-counts").textContent = `Blue ${blue} · Red ${red} · Move ${Math.floor(S.history.length / 2) + 1}`;
    el("move-list").innerHTML = S.history
      .map((m, i) => (i % 2 === 0 ? `<div>${i / 2 + 1}. ${m} ` : `${m}</div>`))
      .join("");
    const hist = el("move-list");
    hist.scrollTop = hist.scrollHeight;
    el("captured-tray").innerHTML = S.captured
      .map(([side, kind]) => `<span class="cap ${side}">${kind}</span>`)
      .join("");
    el("btn-undo").disabled = S.thinking || S.history.length === 0;
  }

  function endText() {
    if (S.draw) return "Draw — 100 plies without a capture.";
    const w = SIDE_NAME[S.winner];
    if (S.aiVsAi) return `${w} wins the watch game.`;
    return S.winner === S.humanSide ? `You win! ${w} takes the game.` : `AI wins. ${w} takes the game.`;
  }

  function showError(err) {
    S.error = transportError(err);
    refreshPanels();
  }

  function applyView(res) {
    // res: {move, side, terminal, winner, draw, board, captured}
    S.error = null;
    S.sideToMove = res.side;
    S.terminal = !!res.terminal;
    S.winner = res.winner || null;
    S.draw = !!res.draw;
    S.board = parseSnapshot(res.board) || S.board;
    S.captured = res.captured || S.captured;
    if (res.move) {
      S.history.push(encodeMove(res.move));
      S.lastMove = { fr: res.move.fr, fc: res.move.fc, tr: res.move.tr, tc: res.move.tc };
      if (!reducedMotion) S.anim = { ...S.lastMove, start: now() };
      if (res.move.capture) sfx.capture();
      else sfx.move();
    }
    S.selected = null;
    S.hints = [];
    refreshPanels();
    if (S.terminal) onTerminal();
  }

  function onTerminal() {
    S.thinking = false;
    refreshPanels();
    sfx.win();
    el("end-text").textContent = endText();
    show("overlay-end", true);
  }

  function inferLastMove(before, after) {
    if (!before || !after) return null;
    const changed = [];
    for (let i = 0; i < 63; i++) {
      const a = before[i];
      const b = after[i];
      if ((a?.side || null) !== (b?.side || null) || (a?.kind || null) !== (b?.kind || null)) {
        changed.push(i);
      }
    }
    const sources = changed.filter((i) => before[i] && !after[i]);
    const destinations = changed.filter((i) => after[i] && before[i] !== after[i]);
    if (sources.length !== 1 || destinations.length !== 1) return null;
    const [src] = sources;
    const [dst] = destinations;
    const moved = after[dst];
    if (!moved || before[src].kind !== moved.kind || before[src].side !== moved.side) return null;
    const fr = Math.floor(src / 7);
    const fc = src % 7;
    const tr = Math.floor(dst / 7);
    const tc = dst % 7;
    return {
      fr,
      fc,
      tr,
      tc,
      piece: moved.kind,
      side: moved.side,
      capture: !!before[dst],
      jump: Math.abs(tr - fr) + Math.abs(tc - fc) > 1,
    };
  }

  async function refreshAll({ preserveHistory = false } = {}) {
    const previousBoard = S.board;
    const previousHistory = S.history;
    const [st, snap] = await Promise.all([client.status(), client.snapshot()]);
    const nextBoard = parseSnapshot(snap.board) || S.board;
    S.sideToMove = st.side;
    S.terminal = !!st.terminal;
    S.winner = st.winner || null;
    S.draw = !!st.draw;
    S.captured = st.captured || [];
    S.board = nextBoard;
    S.history = [];
    if (preserveHistory && Number.isInteger(st.plies)) {
      if (st.plies === previousHistory.length) {
        S.history = previousHistory;
      } else if (st.plies === previousHistory.length + 1) {
        const inferred = inferLastMove(previousBoard, nextBoard);
        if (inferred) S.history = [...previousHistory, encodeMove(inferred)];
      }
    }
    S.lastMove = null;
    S.selected = null;
    S.hints = [];
    refreshPanels();
  }

  async function maybeAiTurn() {
    if (S.terminal) return;
    const aiSide = S.aiVsAi ? S.sideToMove : S.sideToMove !== S.humanSide ? S.sideToMove : null;
    if (!aiSide) return;
    S.thinking = true;
    S.error = null;
    refreshPanels();
    const tok = ++S.aiToken;
    let res;
    try {
      res = await client.aiMove({});
    } catch (err) {
      if (tok !== S.aiToken) return; // superseded by new game
      S.thinking = false;
      showError(err);
      // The stateful call is never replayed. Best-effort resync from the
      // original engine session so the visible board remains authoritative.
      try {
        await refreshAll({ preserveHistory: true });
        showError(err);
        if (S.terminal) onTerminal();
      } catch {
        showError(err);
      }
      return;
    }
    if (tok !== S.aiToken || res === null) return; // superseded by new game
    S.thinking = false;
    if (!res.move) {
      try {
        await refreshAll({ preserveHistory: true });
      } catch (err) {
        showError(err);
        return;
      }
      if (S.terminal) onTerminal();
      return;
    }
    applyView(res);
    if (S.aiVsAi && !S.terminal) timer(() => maybeAiTurn(), 350);
  }

  function transportError(err) {
    return (err && err.message) || String(err);
  }

  async function startGame({ difficulty, humanFirst, aiVsAi }) {
    try {
      await startGameInner({ difficulty, humanFirst, aiVsAi });
    } catch (err) {
      // Engine/worker failure must be visible, never a dead screen.
      showScreen("menu");
      el("menu-info").textContent = `Start failed: ${transportError(err)}`;
    }
  }

  async function startGameInner({ difficulty, humanFirst, aiVsAi }) {
    S.difficulty = difficulty;
    S.aiVsAi = aiVsAi;
    // Red (BOTTOM) always opens (canonical default). "Human first" means
    // the human plays Red; "AI first" gives Red to the AI.
    S.humanSide = humanFirst ? "BOTTOM" : "TOP";
    // Your own pieces sit at the bottom: Blue (TOP) needs a 180° view,
    // Red (BOTTOM) is already there. Red is the default human side.
    S.flip = S.humanSide === "TOP";
    S.aiToken += 1; // cancel any in-flight AI reply
    S.thinking = false;
    show("overlay-end", false);
    await client.setDifficulty(difficulty);
    const st = await client.newGame("BOTTOM"); // Red always opens
    S.sideToMove = st.side || "BOTTOM";
    S.terminal = false;
    S.winner = null;
    S.draw = false;
    S.history = [];
    S.captured = [];
    S.lastMove = null;
    S.selected = null;
    S.hints = [];
    S.anim = null;
    const snap = await client.snapshot();
    S.board = parseSnapshot(snap.board);
    showScreen("game");
    refreshPanels();
    maybeAiTurn();
  }

  async function onSquare(r, c) {
    if (S.screen !== "game" || S.thinking || S.terminal) return;
    const ownTurn = S.aiVsAi ? false : S.sideToMove === S.humanSide;
    if (!ownTurn) return;
    if (S.selected && S.hints.some((h) => h.tr === r && h.tc === c)) {
      const from = S.selected;
      S.selected = null;
      S.hints = [];
      let res;
      try {
        res = await client.humanMove(from.r, from.c, r, c);
      } catch (err) {
        showError(err);
        try {
          await refreshAll({ preserveHistory: true });
          showError(err);
        } catch {
          showError(err);
        }
        return;
      }
      if (res && res.ok) applyView(res);
      else refreshPanels(); // rejected: local state is unchanged
      maybeAiTurn();
      return;
    }
    const piece = S.board ? S.board[r * 7 + c] : null;
    if (piece && piece.side === S.sideToMove && (!S.aiVsAi ? piece.side === S.humanSide : true)) {
      if (S.selected && S.selected.r === r && S.selected.c === c) {
        S.selected = null;
        S.hints = [];
      } else {
        S.selected = { r, c };
        let res;
        try {
          res = await client.movesFor(r, c);
        } catch (err) {
          S.selected = null; // transport failed: don't leave a stuck selection
          showError(err);
          return;
        }
        S.hints = (res.moves || []).map((m) => ({ tr: m.tr, tc: m.tc, capture: m.capture }));
      }
      refreshPanels();
      return;
    }
    S.selected = null;
    S.hints = [];
    refreshPanels();
  }

  function canvasPos(evt) {
    const rect = canvas.getBoundingClientRect();
    // The backing store is vw×vh device px, but CSS (flex column +
    // max-width) usually displays it smaller. Map display px back to
    // board px or every click lands on the wrong square.
    const k = rect.width > 0 ? canvas.width / rect.width / S.dpr : 1;
    return { x: (evt.clientX - rect.left) * k, y: (evt.clientY - rect.top) * k };
  }

  function renderFrame(t) {
    if (S.screen !== "game") return;
    let anim = null;
    if (S.anim) {
      const p = (t - S.anim.start) / ANIM_MS;
      if (p >= 1) S.anim = null;
      else anim = { ...S.anim, t: p };
    }
    renderBoard(deps.ctx, {
      board: S.board || [],
      flipped: S.flip,
      layout: S.layout,
      selected: S.selected,
      hints: S.hints,
      lastMove: S.lastMove,
      hover: S.hover,
      anim,
    });
  }

  function loop(t) {
    renderFrame(t === undefined ? now() : t);
    raf(loop);
  }

  function resize(vw, vh, dpr) {
    S.dpr = dpr || 1;
    S.layout = computeLayout(vw, vh);
    canvas.width = Math.floor(vw * S.dpr);
    canvas.height = Math.floor(vh * S.dpr);
    // Pin the display size to the backing size: the column never shrinks
    // the canvas after this, so clicks map 1:1 and the board stays crisp.
    canvas.style.width = `${Math.floor(vw)}px`;
    canvas.style.height = `${Math.floor(vh)}px`;
    deps.ctx.setTransform(S.dpr, 0, 0, S.dpr, 0, 0);
  }

  function decodeB64(b64) {
    const bin = atob(b64);
    const out = new Uint8Array(bin.length);
    for (let i = 0; i < bin.length; i++) out[i] = bin.charCodeAt(i);
    return out;
  }

  // Arena metadata/download: injected by the web/single-file entry points
  // as globalThis.__jungleArenaInfo = { filename, sha256, info, url? |
  // bytesB64? }. Absent on desktop, where the box stays hidden.
  function arenaInfo() {
    return globalThis.__jungleArenaInfo || null;
  }

  function paintArena() {
    const ai = arenaInfo();
    if (!ai || !ai.info) return;
    el("arena-info").textContent = `${ai.filename}\nSHA-256 ${ai.sha256}`;
    el("arena-box").hidden = false;
  }

  function downloadArena() {
    const ai = arenaInfo();
    if (!ai) return;
    const docObj = doc && doc.createElement ? doc : globalThis.document;
    if (!docObj || !docObj.createElement) return;
    const a = docObj.createElement("a");
    a.download = ai.filename;
    if (ai.bytesB64) {
      const blob = new Blob([decodeB64(ai.bytesB64)], { type: "application/wasm" });
      const url = URL.createObjectURL(blob);
      a.href = url;
      a.click();
      setTimeout(() => URL.revokeObjectURL(url), 5000);
    } else if (ai.url) {
      a.href = ai.url;
      a.click();
    }
  }

  async function boot() {
    el("help-body").innerHTML = HELP_HTML;
    el("btn-help").addEventListener("click", () => show("overlay-help", true));
    el("btn-close-help").addEventListener("click", () => show("overlay-help", false));
    el("btn-start").addEventListener("click", () =>
      startGame({
        difficulty: el("setup-difficulty").value,
        humanFirst: el("setup-first").value === "human",
        aiVsAi: el("setup-aivai").checked,
      }),
    );
    el("btn-menu2").addEventListener("click", () => {
      S.aiToken += 1;
      S.thinking = false;
      showScreen("menu");
    });
    el("btn-undo").addEventListener("click", async () => {
      if (S.thinking || S.aiVsAi || S.history.length === 0) return;
      S.aiToken += 1;
      // Undo back to a human turn.
      for (let i = 0; i < 2; i++) {
        await client.undo();
        const st = await client.status();
        S.history.pop();
        if (st.side === S.humanSide || i === 1) {
          const snap = await client.snapshot();
          S.sideToMove = st.side;
          S.terminal = !!st.terminal;
          S.winner = st.winner || null;
          S.draw = !!st.draw;
          S.captured = st.captured || [];
          S.board = parseSnapshot(snap.board) || S.board;
          S.lastMove = null;
          S.selected = null;
          S.hints = [];
          break;
        }
      }
      refreshPanels();
    });
    el("btn-flip").addEventListener("click", () => {
      S.flip = !S.flip;
    });
    const muteBtn = el("btn-mute");
    const paintMute = () => {
      muteBtn.textContent = sfx.muted ? "Unmute" : "Mute";
    };
    muteBtn.addEventListener("click", () => {
      sfx.setMuted(!sfx.muted);
      paintMute();
    });
    paintMute();
    el("btn-rematch").addEventListener("click", () =>
      startGame({ difficulty: S.difficulty, humanFirst: S.humanSide === "BOTTOM", aiVsAi: S.aiVsAi }),
    );
    el("btn-endmenu").addEventListener("click", () => {
      show("overlay-end", false);
      showScreen("menu");
    });
    canvas.addEventListener("click", (evt) => {
      const p = canvasPos(evt);
      const hit = pointToSquare(p.x - S.layout.x, p.y - S.layout.y, S.layout.sq, S.flip);
      if (hit) onSquare(hit.r, hit.c);
    });
    canvas.addEventListener("mousemove", (evt) => {
      const p = canvasPos(evt);
      S.hover = pointToSquare(p.x - S.layout.x, p.y - S.layout.y, S.layout.sq, S.flip);
    });
    canvas.addEventListener("mouseleave", () => {
      S.hover = null;
    });
    canvas.addEventListener("contextmenu", (evt) => {
      evt.preventDefault();
      S.selected = null;
      S.hints = [];
      refreshPanels();
    });
    el("btn-download-arena").addEventListener("click", downloadArena);
    paintArena();
    try {
      const info = await client.info();
      const ai = arenaInfo();
      if (ai && ai.info) {
        const m = ai.info;
        el("menu-info").textContent =
          `${m.title} ${m.gameVersion}\n` +
          `Model ${m.model} · Code agent ${m.codeAgent}\n` +
          `Engine ${m.engineVersion} · Runtime ${m.runtime}\n` +
          `Rules ${m.rulesId} · digest ${String(m.rulesDigest).slice(0, 16)}…`;
        paintArena();
      } else {
        el("menu-info").textContent = `Engine ${info.engineVersion} · ${info.backend}`;
      }
    } catch (err) {
      el("menu-info").textContent = `Engine failed to load: ${transportError(err)}`;
    }
    resize(800, 600, 1);
    showScreen("menu");
    raf(loop);
  }

  const api = {
    S,
    client,
    showScreen,
    boot,
    startGame,
    onSquare,
    maybeAiTurn,
    renderFrame,
    resize,
    refreshPanels,
  };
  return api;
}
