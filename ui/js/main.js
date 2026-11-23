// Jungle UI state machine. No rule logic: all moves come from the bridge.
//
// deps: {
//   doc: { getElementById(id) }, canvas, ctx (2d, DPR transform applied by us),
//   transport: { invoke(method, params) }, sfx: Sfx instance,
//   raf: fn(cb), now: () => ms, epochNow: () => epoch ms (Date.now domain),
//   timer: (fn, ms) => id, matchMedia: (q) => ({matches}) | null,
// }

import { BridgeClient, encodeMove, parseSnapshot } from "./client.js";
import { computeLayout } from "./layout.js";
import { pointToSquare, viewSquare } from "./coords.js";
import { renderBoard } from "./renderer.js";
import { moveLabel, wireToLabel, squareLabel } from "./notation.js";
import { NAMES, RANKS, drawPiece } from "./pieces.js";
import { MOTION } from "./theme.js";

export const SIDE_NAME = { TOP: "Blue", BOTTOM: "Red" };
export const ANIM_MS = MOTION.moveMs;
// Standalone Hard controls its thinking to one second per move, measured
// from this shell's request and including worker messaging.
export const HARD_THINK_MS = 1000;

function easeInOutCubic(t) {
  return t < 0.5 ? 4 * t * t * t : 1 - Math.pow(-2 * t + 2, 3) / 2;
}

const HELP_HTML = `
<h2>How to play Jungle</h2>
<p><b>Goal.</b> Win by moving any piece into the enemy den (the gold square),
or by capturing every enemy piece. If you have no legal move on your turn, you
lose. ${"100"} plies without a capture is a draw, and so is the same
position (all pieces and the side to move) occurring for the third time.</p>
<p><b>Moving.</b> Click one of your pieces, then click a highlighted square.
Pale cream dots are quiet moves; red rings are captures. Right-click (or click the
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
rotates your view only (the game is unchanged). Mute silences the sounds.</p>
<p><b>Rank ladder.</b> 8 Elephant · 7 Lion · 6 Tiger · 5 Leopard · 4 Wolf ·
3 Dog · 2 Cat · 1 Rat — the number on each piece's badge is its rank.</p>
<p><b>Terrain.</b> Blue squares are river (Rat only), sandy squares with a
cross are traps, and the gold ringed square is a den, ringed in its owner's
colour. A piece on an enemy trap shows a small cross; a swimming Rat shows a
wavy line. Board coordinates (files a-g, ranks 1-9) match the move list.</p>
<p><b>Keyboard &amp; touch.</b> Tab to the board, move the white cursor with
the arrow keys, Enter or Space selects and moves, Esc cancels. Shortcuts:
U undo, F flip, M mute, H help. On touch screens, tap a piece then tap its
destination; tap the piece again to cancel.</p>`;

export function createApp(deps) {
  const { doc, canvas, transport } = deps;
  const raf = deps.raf || ((cb) => setTimeout(() => cb(Date.now()), 16));
  const now = deps.now || (() => Date.now());
  const epochNow = deps.epochNow || (() => Date.now());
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
    focusSq: { r: 4, c: 3 },
    lastMove: null,
    board: null,
    sideToMove: "BOTTOM",
    terminal: false,
    winner: null,
    draw: false,
    resultReason: "",
    history: [], // wire strings (stable, testable)
    historyLabels: [], // human-readable, parallel to history
    captured: [],
    thinking: false,
    error: null,
    ready: false,
    dirty: true, // board needs a repaint; idle frames are skipped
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
    S.dirty = true;
  }

  function sideLabel(side) {
    const you = side === S.humanSide && !S.aiVsAi ? " (you)" : "";
    return `${SIDE_NAME[side]}${you}`;
  }

  // Segmented setup controls keep their value in dataset (real DOM) while
  // tests may set .value directly on the container: accept either.
  function setupValue(id, fallback) {
    const node = el(id);
    return (node.dataset && node.dataset.value) || node.value || fallback;
  }

  function paintSetup() {
    const paint = (prefix, value) => {
      for (const opt of ["easy", "medium", "hard", "human", "ai"]) {
        const btn = (() => {
          try { return el(`${prefix}-${opt}`); } catch { return null; }
        })();
        if (!btn) continue;
        const on = opt === value;
        btn.setAttribute("aria-checked", on ? "true" : "false");
        if (on) btn.classList.add("on"); else btn.classList.remove("on");
      }
    };
    paint("opt-diff", setupValue("setup-difficulty", "medium"));
    paint("opt-first", setupValue("setup-first", "human"));
  }

  function materialSwing() {
    if (!S.board) return 0;
    let sum = 0; // from the human side's perspective (TOP-Blue positive base)
    let top = 0;
    let bottom = 0;
    for (const p of S.board) {
      if (!p) continue;
      if (p.side === "TOP") top += RANKS[p.kind] || 0;
      else bottom += RANKS[p.kind] || 0;
    }
    sum = bottom - top;
    return S.humanSide === "BOTTOM" || S.aiVsAi ? sum : -sum;
  }

  function refreshPanels() {
    S.dirty = true;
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
    el("live-status").textContent = S.error
      ? `Engine error: ${S.error}`
      : S.terminal
        ? endText()
        : S.thinking
          ? `${sideLabel(S.sideToMove)} is thinking`
          : `${sideLabel(S.sideToMove)} to move`;
    let blue = 0;
    let red = 0;
    if (S.board) {
      for (const p of S.board) {
        if (p) (p.side === "TOP" ? blue++ : red++);
      }
    }
    const swing = materialSwing();
    // Rank-sum balance of the pieces still on the board.
    const swingText = S.aiVsAi
      ? swing === 0 ? " · even" : swing > 0 ? ` · Red +${swing}` : ` · Blue +${-swing}`
      : swing === 0 ? " · even" : swing > 0 ? ` · you +${swing}` : ` · AI +${-swing}`;
    el("status-counts").textContent = `Blue ${blue} · Red ${red} · Move ${Math.floor(S.history.length / 2) + 1}${swingText}`;
    el("move-list").innerHTML = S.history
      .map((wire, i) => {
        const label = S.historyLabels[i] || wireToLabel(wire);
        const cell = `<span class="mv" title="${wire}">${label}</span>`;
        return i % 2 === 0 ? `<div>${i / 2 + 1}. ${cell} ` : `${cell}</div>`;
      })
      .join("");
    const hist = el("move-list");
    hist.scrollTop = hist.scrollHeight;
    const tray = (side) =>
      S.captured
        .filter(([s]) => s === side)
        .map(([, kind]) => `<span class="cap ${side}">${kind}</span>`)
        .join("");
    el("captured-tray").innerHTML =
      `<div class="cap-row"><span class="cap-side">Blue lost</span>${tray("TOP")}</div>` +
      `<div class="cap-row"><span class="cap-side">Red lost</span>${tray("BOTTOM")}</div>`;
    el("selected-detail").textContent = selectedText();
    el("btn-undo").disabled = S.thinking || S.history.length === 0;
  }

  function selectedText() {
    if (S.selected && S.board) {
      const p = S.board[S.selected.r * 7 + S.selected.c];
      if (p) {
        const sq = squareLabel(S.selected.r, S.selected.c);
        const caps = S.hints.filter((h) => h.capture).length;
        return `${SIDE_NAME[p.side]} ${NAMES[p.kind] || p.kind} (rank ${RANKS[p.kind] || "?"}) on ${sq} — ${S.hints.length} move${S.hints.length === 1 ? "" : "s"}${caps ? `, ${caps} capture${caps === 1 ? "" : "s"}` : ""}.`;
      }
    }
    if (S.focusSq && S.board && S.screen === "game") {
      const p = S.board[S.focusSq.r * 7 + S.focusSq.c];
      const sq = squareLabel(S.focusSq.r, S.focusSq.c);
      return p
        ? `Cursor ${sq}: ${SIDE_NAME[p.side]} ${NAMES[p.kind] || p.kind} (rank ${RANKS[p.kind] || "?"}).`
        : `Cursor ${sq}: empty.`;
    }
    return "";
  }

  /** Canonical result reason, inferred from the final board (den first). */
  function endReason() {
    if (S.draw) {
      return S.resultReason === "repetition"
        ? "The same position occurred for the third time."
        : "100 plies passed without a capture.";
    }
    const winner = S.winner;
    const loser = winner === "TOP" ? "BOTTOM" : "TOP";
    const board = S.board || [];
    const denIndex = loser === "TOP" ? 3 : 59; // the loser's den
    const inDen = board[denIndex];
    if (inDen && inDen.side === winner) {
      return `${SIDE_NAME[winner]} walked into the ${SIDE_NAME[loser]} den.`;
    }
    if (!board.some((p) => p && p.side === loser)) {
      return `${SIDE_NAME[loser]} has no animals left.`;
    }
    return `${SIDE_NAME[loser]} has no legal move.`;
  }

  function endTitle() {
    if (S.draw) return "Draw";
    if (S.aiVsAi) return `${SIDE_NAME[S.winner]} wins`;
    return S.winner === S.humanSide ? "You win!" : "The AI wins";
  }

  function endText() {
    const reason = endReason();
    if (S.draw) return `Draw — ${reason}`;
    const w = SIDE_NAME[S.winner];
    if (S.aiVsAi) return `${w} wins the watch game. ${reason}`;
    return S.winner === S.humanSide
      ? `You win! ${w} takes the game. ${reason}`
      : `AI wins. ${w} takes the game. ${reason}`;
  }

  function showError(err) {
    S.error = transportError(err);
    refreshPanels();
  }

  function applyView(res) {
    // res: {move, side, terminal, winner, draw, board, captured}
    S.error = null;
    const boardBefore = S.board;
    S.sideToMove = res.side;
    S.terminal = !!res.terminal;
    S.winner = res.winner || null;
    S.draw = !!res.draw;
    S.resultReason = res.resultReason || "";
    S.board = parseSnapshot(res.board) || S.board;
    S.captured = res.captured || S.captured;
    if (res.move) {
      const mv = res.move;
      const victim = boardBefore ? boardBefore[mv.tr * 7 + mv.tc] : null;
      S.history.push(encodeMove(mv));
      S.historyLabels.push(moveLabel(mv, victim ? victim.kind : null));
      S.lastMove = { fr: mv.fr, fc: mv.fc, tr: mv.tr, tc: mv.tc };
      if (!reducedMotion) {
        S.anim = {
          ...S.lastMove,
          start: now(),
          dur: mv.jump ? MOTION.jumpMs : MOTION.moveMs,
          jump: !!mv.jump,
          victim: mv.capture && victim ? { kind: victim.kind, side: victim.side } : null,
        };
      }
      if (mv.capture) sfx.capture();
      else if (mv.jump) sfx.jump();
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
    if (S.draw) sfx.draw();
    else if (S.aiVsAi || S.winner === S.humanSide) sfx.win();
    else sfx.lose();
    el("end-title").textContent = endTitle();
    el("end-text").textContent = endText();
    el("overlay-end").dataset.result = S.draw
      ? "draw"
      : S.aiVsAi || S.winner === S.humanSide ? "win" : "loss";
    show("overlay-end", true);
    focusEl("btn-rematch");
  }

  function focusEl(id) {
    try {
      const node = el(id);
      if (node && typeof node.focus === "function") node.focus();
    } catch {
      /* focus is progressive enhancement */
    }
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
    const previousLabels = S.historyLabels;
    const [st, snap] = await Promise.all([client.status(), client.snapshot()]);
    const nextBoard = parseSnapshot(snap.board) || S.board;
    S.sideToMove = st.side;
    S.terminal = !!st.terminal;
    S.winner = st.winner || null;
    S.draw = !!st.draw;
    S.resultReason = st.resultReason || "";
    S.captured = st.captured || [];
    S.board = nextBoard;
    S.history = [];
    S.historyLabels = [];
    if (preserveHistory && Number.isInteger(st.plies)) {
      if (st.plies === previousHistory.length) {
        S.history = previousHistory;
        S.historyLabels = previousLabels;
      } else if (st.plies === previousHistory.length + 1) {
        const inferred = inferLastMove(previousBoard, nextBoard);
        if (inferred) {
          const victim = previousBoard ? previousBoard[inferred.tr * 7 + inferred.tc] : null;
          S.history = [...previousHistory, encodeMove(inferred)];
          S.historyLabels = [...previousLabels, moveLabel(inferred, victim ? victim.kind : null)];
        }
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
      const opts = S.difficulty === "hard"
        ? { deadlineEpochMs: epochNow() + HARD_THINK_MS }
        : {};
      res = await client.aiMove(opts);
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
      el("loading-status").textContent = `Start failed: ${transportError(err)}`;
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
    S.resultReason = "";
    S.history = [];
    S.historyLabels = [];
    S.captured = [];
    S.lastMove = null;
    S.selected = null;
    S.hints = [];
    S.anim = null;
    S.focusSq = { r: 4, c: 3 };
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
    S.focusSq = { r, c };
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
      else {
        sfx.illegal();
        refreshPanels(); // rejected: local state is unchanged
      }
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
        sfx.select();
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
    if (S.selected) sfx.illegal();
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
      const dur = S.anim.dur || ANIM_MS;
      const p = (t - S.anim.start) / dur;
      if (p >= 1) {
        S.anim = null;
        S.dirty = true;
      } else {
        anim = { ...S.anim, t: easeInOutCubic(Math.max(0, p)) };
      }
    }
    if (!anim && !S.dirty) return; // idle: never repaint continuously
    S.dirty = false;
    renderBoard(deps.ctx, {
      board: S.board || [],
      flipped: S.flip,
      layout: S.layout,
      selected: S.selected,
      hints: S.hints,
      lastMove: S.lastMove,
      hover: S.hover,
      focusSq: S.focusSq,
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
    S.dirty = true;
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
    const link = el("github-link");
    link.hidden = true;
    const ai = arenaInfo();
    if (!ai || !ai.info) return;
    const githubUrl = ai.info.githubUrl;
    const githubOk = typeof githubUrl === "string" &&
      /^https:\/\/github\.com\/[A-Za-z0-9](?:[A-Za-z0-9-]*[A-Za-z0-9])?\/[A-Za-z0-9._-]+\/?$/.test(githubUrl);
    if (githubOk) {
      link.href = githubUrl;
      link.textContent = `GitHub repository — ${githubUrl}`;
      link.hidden = false;
    }
    el("arena-info").textContent =
      `${ai.filename}\nSHA-256 ${ai.sha256}` +
      (githubOk ? `\nGitHub ${githubUrl}` : "");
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

  async function doUndo() {
    if (S.thinking || S.aiVsAi || S.history.length === 0) return;
    S.aiToken += 1;
    // Undo back to a human turn.
    for (let i = 0; i < 2; i++) {
      await client.undo();
      const st = await client.status();
      S.history.pop();
      S.historyLabels.pop();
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
  }

  function openHelp() {
    show("overlay-help", true);
    // Open at the top of the rules; focusing the Back button first would
    // scroll the dialog to its end.
    focusEl("help-dialog");
    try {
      el("help-dialog").scrollTop = 0;
    } catch {
      /* stub/host without a scroll container */
    }
  }

  function closeHelp() {
    show("overlay-help", false);
  }

  function onBoardKey(evt) {
    const key = evt.key || "";
    if (key === "Escape") {
      if (!el("overlay-help").hidden) { closeHelp(); return; }
      S.selected = null;
      S.hints = [];
      refreshPanels();
      return;
    }
    if (S.screen !== "game") return;
    const arrows = { ArrowUp: [-1, 0], ArrowDown: [1, 0], ArrowLeft: [0, -1], ArrowRight: [0, 1] };
    if (arrows[key]) {
      evt.preventDefault();
      const [dr, dc] = arrows[key];
      const v = viewSquare(S.focusSq.r, S.focusSq.c, S.flip);
      const nr = Math.min(8, Math.max(0, v.r + dr));
      const nc = Math.min(6, Math.max(0, v.c + dc));
      S.focusSq = viewSquare(nr, nc, S.flip);
      refreshPanels();
      return;
    }
    if (key === "Enter" || key === " ") {
      evt.preventDefault();
      onSquare(S.focusSq.r, S.focusSq.c);
      return;
    }
    const k = key.toLowerCase();
    if (k === "u") doUndo();
    else if (k === "f") { S.flip = !S.flip; S.dirty = true; }
    else if (k === "m") toggleMute();
    else if (k === "h" || key === "?") openHelp();
  }

  let toggleMute = () => {};

  function bindSetup() {
    const bindGroup = (containerId, prefix, options) => {
      for (const opt of options) {
        let btn = null;
        try { btn = el(`${prefix}-${opt}`); } catch { btn = null; }
        if (!btn) continue;
        btn.addEventListener("click", () => {
          el(containerId).dataset.value = opt;
          // Clear any test-style direct value so the click wins.
          el(containerId).value = "";
          paintSetup();
        });
      }
    };
    bindGroup("setup-difficulty", "opt-diff", ["easy", "medium", "hard"]);
    bindGroup("setup-first", "opt-first", ["human", "ai"]);
    paintSetup();
  }

  async function paintInfo() {
    el("loading-status").textContent = "Loading engine…";
    el("btn-start").disabled = true;
    show("btn-retry", false);
    paintArena();
    try {
      const info = await client.info();
      const ai = arenaInfo();
      if (ai && ai.info) {
        const m = ai.info;
        el("menu-info").textContent =
          `${m.title} ${m.gameVersion}\n` +
          `Model ${m.model} · Code agent ${m.codeAgent}` +
          (m.modelPlatform ? ` · Platform ${m.modelPlatform}` : "") +
          `\nEngine ${m.engineVersion} · Runtime ${m.runtime}\n` +
          `Rules ${m.rulesId} · digest ${String(m.rulesDigest).slice(0, 16)}…`;
        paintArena();
      } else {
        el("menu-info").textContent = `Engine ${info.engineVersion} · ${info.backend}`;
      }
      S.ready = true;
      el("btn-start").disabled = false;
      el("loading-status").textContent = "Ready — pick your game and start.";
    } catch (err) {
      S.ready = false;
      el("menu-info").textContent = `Engine failed to load: ${transportError(err)}`;
      el("loading-status").textContent = `Engine failed to load: ${transportError(err)}`;
      show("btn-retry", true);
    }
  }

  /** Menu masthead: the eight animals, rank order, alternating colours. */
  function paintParade() {
    let parade = null;
    try {
      parade = el("menu-parade");
    } catch {
      return; // host page without the decorative parade
    }
    if (!parade || typeof parade.getContext !== "function") return;
    const ctx = parade.getContext("2d");
    if (!ctx) return;
    const kinds = ["RAT", "CAT", "DOG", "WOLF", "LEOPARD", "TIGER", "LION", "ELEPHANT"];
    const w = parade.width;
    const h = parade.height;
    const step = w / kinds.length;
    const r = Math.min(step * 0.44, h * 0.42);
    ctx.clearRect(0, 0, w, h);
    kinds.forEach((kind, i) => {
      drawPiece(ctx, kind, i % 2 === 0 ? "BOTTOM" : "TOP", step * (i + 0.5), h / 2, r);
    });
  }

  async function boot() {
    // Start from a known overlay state regardless of host markup, so
    // Escape/keyboard handling never sees a stale "open" dialog.
    show("overlay-help", false);
    show("overlay-end", false);
    el("help-body").innerHTML = HELP_HTML;
    paintParade();
    bindSetup();
    el("btn-help").addEventListener("click", openHelp);
    el("btn-close-help").addEventListener("click", closeHelp);
    el("overlay-help").addEventListener("keydown", onBoardKey);
    el("btn-retry").addEventListener("click", () => paintInfo());
    el("btn-start").addEventListener("click", () =>
      startGame({
        difficulty: setupValue("setup-difficulty", "medium"),
        humanFirst: setupValue("setup-first", "human") === "human",
        aiVsAi: el("setup-aivai").checked,
      }),
    );
    el("btn-menu2").addEventListener("click", () => {
      S.aiToken += 1;
      S.thinking = false;
      showScreen("menu");
    });
    el("btn-undo").addEventListener("click", doUndo);
    el("btn-flip").addEventListener("click", () => {
      S.flip = !S.flip;
      S.dirty = true;
    });
    const muteBtn = el("btn-mute");
    const paintMute = () => {
      muteBtn.textContent = sfx.muted ? "Unmute" : "Mute";
      muteBtn.setAttribute("aria-pressed", sfx.muted ? "true" : "false");
    };
    toggleMute = () => {
      sfx.setMuted(!sfx.muted);
      paintMute();
    };
    muteBtn.addEventListener("click", toggleMute);
    paintMute();
    el("btn-rematch").addEventListener("click", () =>
      startGame({ difficulty: S.difficulty, humanFirst: S.humanSide === "BOTTOM", aiVsAi: S.aiVsAi }),
    );
    el("btn-endmenu").addEventListener("click", () => {
      show("overlay-end", false);
      showScreen("menu");
    });
    const boardSquare = (evt) => {
      const p = canvasPos(evt);
      return pointToSquare(p.x - S.layout.x, p.y - S.layout.y, S.layout.sq, S.flip);
    };
    canvas.addEventListener("pointerdown", (evt) => {
      if (evt.button !== undefined && evt.button !== 0) return;
      const hit = boardSquare(evt);
      if (hit) onSquare(hit.r, hit.c);
    });
    canvas.addEventListener("pointermove", (evt) => {
      // Hover is a fine-pointer affordance only; touch uses tap state.
      if (evt.pointerType === "touch") return;
      const hit = boardSquare(evt);
      const changed = JSON.stringify(hit) !== JSON.stringify(S.hover);
      S.hover = hit;
      if (changed) S.dirty = true;
    });
    canvas.addEventListener("pointerleave", () => {
      S.hover = null;
      S.dirty = true;
    });
    canvas.addEventListener("contextmenu", (evt) => {
      evt.preventDefault();
      S.selected = null;
      S.hints = [];
      refreshPanels();
    });
    canvas.addEventListener("keydown", onBoardKey);
    el("btn-download-arena").addEventListener("click", downloadArena);
    await paintInfo();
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

