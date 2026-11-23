//! Bounded iterative-deepening negamax: TT, killers, history, quiescence.
//!
//! Faithful port of the Python oracle's search with two deliberate fixes,
//! both noted inline: correct aspiration re-search triggering (the oracle
//! re-searches every depth ≥ 4 due to a tautological condition), and a
//! platform-safe clock (`crate::clock_ms`, never `Instant`, which panics on
//! the browser target). Strength impact is measured via the Elo gate.

use crate::eval::evaluate_with_self_mobility;
use crate::movegen::{apply, gen_moves, gen_moves_into, undo, Move, MoveList, Side, State};
use crate::order::MovePicker;
use crate::tables::{HistoryTable, KillerTable, TranspositionTable};
#[cfg(not(target_arch = "wasm32"))]
use std::time::Duration;

pub const INF: i32 = 1_000_000_000;
pub const WIN: i32 = 100_000;

/// Outer standalone Hard budget: from the shell requesting a move until the
/// chosen move reaches the UI (jungle_prompt.md "AI thinking time").
pub const HARD_REQUEST_BUDGET_MS: u64 = 1_000;
/// Portion of that budget reserved for returning the result (worker/IPC
/// messaging and UI handling) after the search aborts.
pub const HARD_RETURN_RESERVE_MS: u64 = 50;

// Host-provided millisecond clock for the browser target, where the
// standard clock traps. The JS host passes `Date.now()` at instantiate.
// Gated on `host-clock`: the Arena component build has no clock at all.
#[cfg(all(target_arch = "wasm32", feature = "host-clock"))]
unsafe extern "C" {
    fn jungle_now_ms() -> u64;
}

const HAS_CLOCK: bool = cfg!(any(
    not(target_arch = "wasm32"),
    all(target_arch = "wasm32", feature = "host-clock")
));
const MAX_QDEPTH: u32 = 16;

/// Milliseconds since the Unix epoch. Native uses the system clock; wasm
/// with `host-clock` uses the host-provided `jungle_now_ms` import; wasm
/// without it (Arena component) has no clock and returns 0 — node-budget
/// searches never consult it.
pub fn clock_ms() -> u64 {
    #[cfg(all(target_arch = "wasm32", feature = "host-clock"))]
    return unsafe { jungle_now_ms() };
    #[cfg(all(target_arch = "wasm32", not(feature = "host-clock")))]
    return 0;
    #[cfg(not(target_arch = "wasm32"))]
    {
        use std::time::{SystemTime, UNIX_EPOCH};
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or(Duration::ZERO)
            .as_millis() as u64
    }
}

fn is_tactical(_state: &State, m: Move) -> bool {
    if m.cap || m.jump {
        return true;
    }
    let opp_den = match m.side {
        Side::Top => (8, 3),
        Side::Bottom => (0, 3),
    };
    (m.tr - opp_den.0).abs() + (m.tc - opp_den.1).abs() <= 1
}

/// True when `side` has a piece one step from the enemy den. Every den
/// neighbour is land and the den is never occupied by its owner, so that
/// piece wins by entering on `side`'s move; nothing can block it, the only
/// defence is to capture the intruder first.
fn can_enter_enemy_den(board: &crate::movegen::Board, side: Side) -> bool {
    let (dr, dc, inner) = match side {
        Side::Top => (8, 3, 7),
        Side::Bottom => (0, 3, 1),
    };
    [(dr, dc - 1), (dr, dc + 1), (inner, dc)]
        .iter()
        .any(|&(r, c)| matches!(board.get(r, c), Some((s, _)) if s == side))
}

/// Game-history context that cannot be derived from a bare board:
/// plies since the last capture and hashes of positions already reached
/// (including the search root as the last entry when supplied by Game or a
/// validated Arena replay). Under desktop-jungle-v2 a position occurring
/// for the third time is a rules terminal; search counts actual
/// occurrences separately from repeats inside its own search line.
#[derive(Clone, Copy, Debug, Default)]
pub struct SearchContext<'a> {
    pub since_capture: u32,
    pub prior_hashes: &'a [u64],
}

impl<'a> SearchContext<'a> {
    pub const EMPTY: SearchContext<'static> = SearchContext {
        since_capture: 0,
        prior_hashes: &[],
    };

    pub fn new(since_capture: u32, prior_hashes: &'a [u64]) -> Self {
        Self {
            since_capture,
            prior_hashes,
        }
    }
}

/// Repetition class of the node being entered, based on occurrences
/// strictly before it (actual game history + hypothetical search line).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Occurrence {
    /// Not seen before.
    First,
    /// Seen once in the actual game only: this node is the second
    /// occurrence, so play continues but one more repeat draws.
    SecondActual,
    /// Seen in the hypothetical search line: a cycle cutoff (drawish),
    /// as before v2, distinct from an exact third occurrence.
    Cycle,
    /// Seen at least twice before: this node is the third occurrence and
    /// the game is drawn by repetition.
    Third,
}

pub struct Ctx {
    pub deadline_ms: Option<u64>,
    pub nodes: u64,
    prior_counts: crate::hash::FxHashMap<u64, u8>,
    path_hashes: Vec<u64>,
    /// Side to move at the search root: draws are scored with contempt
    /// relative to it (see `draw_score`).
    root_side: Side,
    /// Hard ceiling on visited positions (root, leaves and repeats all
    /// count). Admission is checked *before* a node increments the counter,
    /// so the recorded count can never exceed this value.
    pub node_limit: Option<u64>,
}

impl Ctx {
    pub fn check(&self) -> Result<(), ()> {
        if let Some(limit) = self.node_limit {
            if self.nodes >= limit {
                return Err(());
            }
        }
        if let Some(dl) = self.deadline_ms {
            if clock_ms() > dl {
                return Err(());
            }
        }
        Ok(())
    }

    /// Score of a drawn/drawish node for `side_to_move`. The root side
    /// treats a draw as slightly worse than an even position (contempt), so
    /// it keeps playing for progress when the position is balanced or
    /// better, and still prefers a draw to a clearly losing line.
    fn draw_score(&self, side_to_move: Side) -> i32 {
        if side_to_move == self.root_side {
            -DRAW_CONTEMPT
        } else {
            DRAW_CONTEMPT
        }
    }

    fn occurrence(&self, hash: u64) -> Occurrence {
        let actual = self.prior_counts.get(&hash).copied().unwrap_or(0) as usize;
        let in_line = self.path_hashes.iter().filter(|&&h| h == hash).count();
        if actual + in_line >= 2 {
            Occurrence::Third
        } else if in_line > 0 {
            Occurrence::Cycle
        } else if actual == 1 {
            Occurrence::SecondActual
        } else {
            Occurrence::First
        }
    }

    #[inline]
    fn enter_node(&mut self) -> Result<(), ()> {
        if let Some(limit) = self.node_limit {
            if self.nodes >= limit {
                return Err(());
            }
        }
        self.nodes += 1;
        Ok(())
    }
}

/// Observable result from a search: used by tests, benchmarks and UI
/// diagnostics without changing the plain best-move entry points.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SearchInfo {
    pub best_move: Option<Move>,
    pub nodes: u64,
    pub depth_completed: u32,
    pub score: i32,
}

const MATE_THRESHOLD: i32 = WIN - 10_000;
/// Draw contempt in eval units. Candidate E5a (contempt 30) was measured
/// at -9.6 Elo [-25.3, +6.1] over 200 paired games at 20k nodes and
/// rejected (STRENGTH.md), so draws score as even again.
pub const DRAW_CONTEMPT: i32 = 0;
// Measured and rejected (STRENGTH.md, v1.1 programme), code removed:
// E5b late-move reductions, E5c reverse futility pruning, E6 +1 ply
// den-threat extension. Kept: E4b den-threat quiescence, E7b partial-
// iteration root move.

fn to_tt_value(value: i32, ply: u32) -> i32 {
    if value > MATE_THRESHOLD {
        value + ply as i32
    } else if value < -MATE_THRESHOLD {
        value - ply as i32
    } else {
        value
    }
}

fn from_tt_value(value: i32, ply: u32) -> i32 {
    if value > MATE_THRESHOLD {
        value - ply as i32
    } else if value < -MATE_THRESHOLD {
        value + ply as i32
    } else {
        value
    }
}

#[allow(clippy::too_many_arguments)]
fn quiescence_child(
    state: &mut State,
    alpha: i32,
    beta: i32,
    history: &mut HistoryTable,
    ctx: &mut Ctx,
    depth: u32,
    quiet: u32,
    ply: u32,
) -> Result<i32, ()> {
    let occurrence = ctx.occurrence(state.hash);
    ctx.path_hashes.push(state.hash);
    let result = quiescence_inner(state, alpha, beta, history, ctx, depth, quiet, ply, occurrence);
    ctx.path_hashes.pop();
    result
}

#[allow(clippy::too_many_arguments)]
fn quiescence_inner(
    state: &mut State,
    mut alpha: i32,
    beta: i32,
    history: &mut HistoryTable,
    ctx: &mut Ctx,
    depth: u32,
    quiet: u32,
    ply: u32,
    occurrence: Occurrence,
) -> Result<i32, ()> {
    ctx.enter_node()?;
    if ctx.nodes % 3072 == 0 {
        ctx.check()?;
    }
    // Terminal scores are ply-adjusted exactly like negamax, so a win found
    // at the quiescence horizon never outranks a faster win found earlier.
    if let Some(w) = crate::movegen::winner(&state.board) {
        return Ok(if w == state.side {
            WIN - ply as i32
        } else {
            -WIN + ply as i32
        });
    }
    let mut moves = MoveList::new();
    gen_moves_into(state, &mut moves);
    if moves.is_empty() {
        // No legal move (immobilization, incl. elimination) loses, as in
        // negamax and the canonical adjudication order.
        return Ok(-WIN + ply as i32);
    }
    // An exact third occurrence drew the game before this side could move;
    // it outranks the quiet-ply draw and any den entry from here.
    if occurrence == Occurrence::Third {
        return Ok(ctx.draw_score(state.side));
    }
    if quiet >= crate::game::DRAW_PLIES {
        return Ok(ctx.draw_score(state.side));
    }
    if can_enter_enemy_den(&state.board, state.side) {
        return Ok(WIN - (ply as i32 + 1));
    }
    if occurrence == Occurrence::Cycle {
        return Ok(ctx.draw_score(state.side));
    }
    let stand_pat = evaluate_with_self_mobility(&state.board, state.side, moves.len());
    // Standing pat assumes a quiet move exists that keeps the evaluation;
    // with an enemy piece one step from our den only a capture (or our own
    // den entry) avoids losing next ply, so the tactical moves must decide.
    let threatened = depth < MAX_QDEPTH && can_enter_enemy_den(&state.board, state.side.opposite());
    if !threatened {
        if stand_pat >= beta {
            return Ok(beta);
        }
        if alpha < stand_pat {
            alpha = stand_pat;
        }
        if depth >= MAX_QDEPTH {
            return Ok(alpha);
        }
    }
    let mut tacticals = MoveList::new();
    for mv in moves.as_slice() {
        if is_tactical(state, *mv) {
            tacticals.push(*mv);
        }
    }
    if tacticals.is_empty() {
        return Ok(if threatened {
            -WIN + (ply as i32 + 2)
        } else {
            stand_pat
        });
    }
    let mut picker = MovePicker::new(state, tacticals, None, None, history);
    let mut searched = 0;
    while let Some(mv) = picker.next_move() {
        if searched >= 12 && !threatened {
            break;
        }
        searched += 1;
        ctx.check()?;
        let cap = apply(state, mv);
        let next_quiet = if cap.is_some() { 0 } else { quiet + 1 };
        let score = match quiescence_child(state, -beta, -alpha, history, ctx, depth + 1, next_quiet, ply + 1) {
            Ok(v) => -v,
            Err(e) => {
                undo(state, mv, cap);
                return Err(e);
            }
        };
        undo(state, mv, cap);
        if score >= beta {
            return Ok(beta);
        }
        if score > alpha {
            alpha = score;
        }
        if depth > 4 && !threatened {
            break;
        }
    }
    Ok(alpha)
}

#[allow(clippy::too_many_arguments)]
fn negamax(
    state: &mut State,
    depth: u32,
    alpha: i32,
    beta: i32,
    tt: &mut TranspositionTable,
    killers: &mut KillerTable,
    history: &mut HistoryTable,
    ctx: &mut Ctx,
    ply: u32,
    quiet: u32,
) -> Result<i32, ()> {
    let occurrence = ctx.occurrence(state.hash);
    ctx.path_hashes.push(state.hash);
    let result = negamax_inner(
        state,
        depth,
        alpha,
        beta,
        tt,
        killers,
        history,
        ctx,
        ply,
        quiet,
        occurrence,
    );
    ctx.path_hashes.pop();
    result
}

#[allow(clippy::too_many_arguments)]
fn negamax_inner(
    state: &mut State,
    depth: u32,
    mut alpha: i32,
    beta: i32,
    tt: &mut TranspositionTable,
    killers: &mut KillerTable,
    history: &mut HistoryTable,
    ctx: &mut Ctx,
    ply: u32,
    quiet: u32,
    occurrence: Occurrence,
) -> Result<i32, ()> {
    ctx.enter_node()?;
    if ctx.nodes % 2048 == 0 {
        ctx.check()?;
    }
    if let Some(w) = crate::movegen::winner(&state.board) {
        return Ok(if w == state.side {
            WIN - ply as i32
        } else {
            -WIN + ply as i32
        });
    }
    // Canonical v2 order after a den already reached: elimination and
    // immobilization (both surface as no legal move here) outrank draws.
    // A *second* actual occurrence is also scored drawish here — the
    // pre-v2 anti-loop heuristic, kept deliberately: it steers a side
    // that is ahead away from allowing a third occurrence and a side
    // that is behind toward a shuffle that can become one. The referee
    // terminal itself remains exact-third only (measured: restoring
    // this heuristic was +13.5 Elo at 20k and +34.9 at 500k over
    // searching second occurrences normally; STRENGTH.md).
    if occurrence == Occurrence::Third
        || occurrence == Occurrence::Cycle
        || occurrence == Occurrence::SecondActual
        || quiet >= crate::game::DRAW_PLIES
    {
        if gen_moves(state).is_empty() {
            return Ok(-WIN + ply as i32);
        }
        if occurrence == Occurrence::Third || quiet >= crate::game::DRAW_PLIES {
            return Ok(ctx.draw_score(state.side));
        }
        // A cycle/second occurrence cutoff: keep the exact den-entry win
        // ahead of the drawish repetition score below.
        if can_enter_enemy_den(&state.board, state.side) {
            return Ok(WIN - (ply as i32 + 1));
        }
        return Ok(ctx.draw_score(state.side));
    }
    if quiet < crate::game::DRAW_PLIES && can_enter_enemy_den(&state.board, state.side) {
        // Exact: the den entry wins next ply.
        return Ok(WIN - (ply as i32 + 1));
    }
    if depth == 0 {
        return quiescence_inner(state, alpha, beta, history, ctx, 0, quiet, ply, occurrence);
    }
    // A second actual occurrence is one repeat from a draw, so its value
    // depends on game history the TT key does not encode: bypass the TT.
    let use_tt = occurrence != Occurrence::SecondActual;
    let h = state.hash;
    let mut beta = beta;
    let tt_entry = if use_tt { tt.probe(h) } else { None };
    if let Some(e) = tt_entry {
        if e.depth >= depth {
            let value = from_tt_value(e.value, ply);
            match e.flag {
                0 => return Ok(value),
                1 => alpha = alpha.max(value),
                _ => beta = beta.min(value),
            }
            if alpha >= beta {
                return Ok(value);
            }
        }
    }
    let entry_best = tt_entry.and_then(|e| e.best);
    let mut moves = MoveList::new();
    gen_moves_into(state, &mut moves);
    if moves.is_empty() {
        return Ok(-WIN + ply as i32);
    }
    let killer = killers.get(ply);
    let mut picker = MovePicker::new(state, moves, entry_best, killer, history);
    let mut best_val = -INF;
    let mut best_move = None;
    let orig_alpha = alpha;
    let mut first_move = true;
    while let Some(mv) = picker.next_move() {
        let cap = apply(state, mv);
        let next_quiet = if cap.is_some() { 0 } else { quiet + 1 };
        let searched = if first_move {
            negamax(
                state,
                depth - 1,
                -beta,
                -alpha,
                tt,
                killers,
                history,
                ctx,
                ply + 1,
                next_quiet,
            )
        } else {
            // Principal-variation search: prove later moves fail low with a
            // null window first, and only pay for a full-window re-search
            // when one actually raises alpha.
            match negamax(
                state,
                depth - 1,
                -alpha - 1,
                -alpha,
                tt,
                killers,
                history,
                ctx,
                ply + 1,
                next_quiet,
            ) {
                Ok(v) if -v > alpha && -v < beta => negamax(
                    state,
                    depth - 1,
                    -beta,
                    -alpha,
                    tt,
                    killers,
                    history,
                    ctx,
                    ply + 1,
                    next_quiet,
                ),
                other => other,
            }
        };
        first_move = false;
        let val = match searched {
            Ok(v) => -v,
            Err(e) => {
                undo(state, mv, cap);
                return Err(e);
            }
        };
        undo(state, mv, cap);
        if val > best_val {
            best_val = val;
            best_move = Some(mv);
        }
        if val > alpha {
            alpha = val;
            if !mv.cap && !mv.jump {
                history.add(mv, depth.saturating_mul(depth) as i32);
            }
        }
        if alpha >= beta {
            if !mv.cap {
                killers.insert(ply, mv);
                history.add(mv, depth.saturating_mul(depth) as i32);
            }
            break;
        }
    }
    let flag = if best_val <= orig_alpha {
        2
    } else if best_val >= beta {
        1
    } else {
        0
    };
    if use_tt {
        tt.store(h, depth, to_tt_value(best_val, ply), flag, best_move);
    }
    Ok(best_val)
}

/// Fixed-depth-or-time search. `time_ms <= 0` means no clock: fully
/// deterministic, used by pins and parity matches.
pub fn find_best_move(state: &State, max_depth: u32, time_ms: i64) -> Option<Move> {
    find_best_move_with_context(state, max_depth, time_ms, SearchContext::EMPTY)
}

pub fn find_best_move_with_context(
    state: &State,
    max_depth: u32,
    time_ms: i64,
    context: SearchContext<'_>,
) -> Option<Move> {
    find_best_move_impl(
        state,
        max_depth,
        ClockLimit::DurationMs(time_ms),
        None,
        None,
        context,
    )
    .best_move
}

/// Search against an absolute wall-clock request deadline (epoch ms, the
/// `clock_ms()` / `Date.now()` domain). This is the standalone Hard path:
/// the deadline is anchored when the shell requests the move, and the
/// search aborts `HARD_RETURN_RESERVE_MS` early so the reply can still
/// reach the UI inside the caller's budget. An already-expired deadline
/// returns a legal fallback move promptly.
pub fn find_best_move_before_deadline(
    state: &State,
    max_depth: u32,
    deadline_epoch_ms: u64,
) -> Option<Move> {
    find_best_move_before_deadline_with_context(
        state,
        max_depth,
        deadline_epoch_ms,
        SearchContext::EMPTY,
    )
}

pub fn find_best_move_before_deadline_with_context(
    state: &State,
    max_depth: u32,
    deadline_epoch_ms: u64,
    context: SearchContext<'_>,
) -> Option<Move> {
    find_best_move_impl(
        state,
        max_depth,
        ClockLimit::RequestDeadlineMs(deadline_epoch_ms),
        None,
        None,
        context,
    )
    .best_move
}

/// How a search is clock-bounded. `DurationMs` is the legacy search-relative
/// budget (non-positive disables the clock); `RequestDeadlineMs` is an
/// absolute shell-request deadline. Bounded Arena search uses `None`.
#[derive(Clone, Copy)]
enum ClockLimit {
    None,
    DurationMs(i64),
    RequestDeadlineMs(u64),
}

fn find_best_move_impl(
    state: &State,
    max_depth: u32,
    clock: ClockLimit,
    node_limit: Option<u64>,
    seed: Option<u64>,
    context: SearchContext<'_>,
) -> SearchInfo {
    let mut moves = MoveList::new();
    gen_moves_into(state, &mut moves);
    if let Some(seed) = seed {
        // Seeded root order: the picker is stable for equal scores, so ties
        // resolve in this reproducible shuffled order.
        crate::rng::SplitMix64::new(seed).shuffle(moves.as_mut_slice());
    }
    let early_nodes = match node_limit {
        Some(0) => 0,
        Some(_) => 1,
        None => 0,
    };
    let early = |best_move, score| SearchInfo {
        best_move,
        nodes: early_nodes,
        depth_completed: 0,
        score,
    };
    if moves.is_empty() {
        return early(None, 0);
    }
    if moves.len() == 1 {
        return early(Some(moves.as_slice()[0]), 0);
    }
    let opp_den = match state.side {
        Side::Top => (8, 3),
        Side::Bottom => (0, 3),
    };
    for mv in moves.as_slice() {
        if (mv.tr, mv.tc) == opp_den {
            return early(Some(*mv), WIN);
        }
    }
    if node_limit == Some(0) {
        // Direct-policy fallback permitted by the Arena contract: no search
        // positions are visited, so the zero budget is honoured exactly.
        return early(Some(moves.as_slice()[0]), 0);
    }
    // Resolve the clock limit to an internal abort point plus the search
    // start. A request deadline is pulled in by the return reserve so the
    // reply can still cross worker/IPC messaging inside the caller's
    // outer budget; an expired request deadline aborts through the normal
    // root guard below and returns the initial legal fallback.
    let (deadline_ms, start_ms, request_deadline) = match clock {
        ClockLimit::DurationMs(time_ms) if time_ms > 0 && HAS_CLOCK => {
            let now = clock_ms();
            (Some(now.saturating_add(time_ms as u64)), Some(now), false)
        }
        ClockLimit::RequestDeadlineMs(epoch_ms) if HAS_CLOCK => {
            let now = clock_ms();
            (
                Some(epoch_ms.saturating_sub(HARD_RETURN_RESERVE_MS)),
                Some(now),
                true,
            )
        }
        ClockLimit::RequestDeadlineMs(_) => (None, None, true),
        _ => (None, None, false),
    };
    let mut tt = TranspositionTable::new_for_budget(node_limit);
    let mut killers = KillerTable::new();
    let mut history = HistoryTable::new();
    let mut ctx = Ctx {
        deadline_ms,
        // The root position itself is a visited node under a budget.
        nodes: if node_limit.is_some() { 1 } else { 0 },
        prior_counts: {
            // Positions before the last capture hold more pieces than any
            // position the search can reach before its next capture, so
            // only the quiet tail (at most 101 entries) can ever repeat.
            // Count actual occurrences in that tail; the root itself is an
            // actual occurrence even when the caller supplied no context.
            let keep = (context.since_capture as usize).saturating_add(1);
            let all = context.prior_hashes;
            let tail = &all[all.len().saturating_sub(keep)..];
            let mut counts = crate::hash::FxHashMap::default();
            for &h in tail {
                let entry = counts.entry(h).or_insert(0u8);
                *entry = entry.saturating_add(1);
            }
            if all.last() != Some(&state.hash) {
                let entry = counts.entry(state.hash).or_insert(0u8);
                *entry = entry.saturating_add(1);
            }
            counts
        },
        // Hypothetical positions after the root only; the root itself is
        // already counted in prior_counts and must not count twice.
        path_hashes: Vec::new(),
        root_side: state.side,
        node_limit,
    };
    let mut work = state.clone();
    let mut best_move = moves.as_slice()[0];
    let mut best_score = -INF;
    let mut depth_completed = 0;
    for depth in 1..=max_depth {
        if let (Some(dl), Some(start)) = (deadline_ms, start_ms) {
            let elapsed = clock_ms().saturating_sub(start);
            // Soft deadline at two thirds of the internal search interval:
            // start another iteration only while there is a realistic
            // chance to finish it.
            if depth > 1 && elapsed.saturating_mul(3) > dl.saturating_sub(start).saturating_mul(2) {
                break;
            }
        }
        let mut alpha = -INF;
        let mut beta = INF;
        let windowed = depth >= 4 && best_score != -INF;
        if windowed {
            alpha = best_score - 50;
            beta = best_score + 50;
        }
        let mut picker = MovePicker::new(&work, moves.clone(), Some(best_move), None, &history);
        let mut new_best = best_move;
        let mut new_best_score = -INF;
        let mut failed = false;
        let mut res = Ok(());
        // Last root move whose score beat the running lower bound: within
        // this iteration it is proven better than every move before it.
        let mut proven: Option<Move> = None;
        let mut i = 0;
        while let Some(mv) = picker.next_move() {
            let is_first = i == 0;
            i += 1;
            if let Some(dl) = deadline_ms {
                if clock_ms() + 20 > dl {
                    res = Err(());
                    break;
                }
            }
            let cap = apply(&mut work, mv);
            let next_quiet = if cap.is_some() {
                0
            } else {
                context.since_capture.saturating_add(1)
            };
            // negamax returns opponent-relative values (side already flipped);
            // the single negation below converts to our perspective.
            let val = if is_first {
                negamax(&mut work, depth - 1, -beta, -alpha, &mut tt, &mut killers, &mut history, &mut ctx, 1, next_quiet)
            } else {
                match negamax(&mut work, depth - 1, -alpha - 1, -alpha, &mut tt, &mut killers, &mut history, &mut ctx, 1, next_quiet) {
                    Ok(v) => {
                        if -v > alpha && -v < beta {
                            negamax(&mut work, depth - 1, -beta, -alpha, &mut tt, &mut killers, &mut history, &mut ctx, 1, next_quiet)
                        } else {
                            Ok(v)
                        }
                    }
                    Err(e) => Err(e),
                }
            };
            let val = match val {
                Ok(v) => -v,
                Err(_) => {
                    undo(&mut work, mv, cap);
                    res = Err(());
                    break;
                }
            };
            undo(&mut work, mv, cap);
            if val > new_best_score {
                new_best_score = val;
                new_best = mv;
            }
            if val > alpha {
                alpha = val;
                proven = Some(mv);
            }
            if alpha >= beta {
                break;
            }
        }
        let aborted_main = res.is_err();
        if aborted_main {
            failed = true;
        }
        let main_failed_high = windowed && new_best_score >= best_score + 50;
        let main_best = new_best;
        let mut research_proven: Option<Move> = None;
        // FIX vs oracle: re-search only on a genuine window failure, i.e. the
        // best score fell at or outside the aspiration window. (The oracle's
        // `new_best_score <= alpha` check is tautological after alpha was
        // raised in-loop, so it re-searches every depth ≥ 4.)
        if !failed && windowed && (new_best_score <= best_score - 50 || new_best_score >= best_score + 50) {
            let mut alpha = -INF;
            let beta = INF;
            new_best_score = -INF;
            picker.reset();
            while let Some(mv) = picker.next_move() {
                if ctx.check().is_err() {
                    failed = true;
                    break;
                }
                let cap = apply(&mut work, mv);
                let next_quiet = if cap.is_some() {
                    0
                } else {
                    context.since_capture.saturating_add(1)
                };
                match negamax(&mut work, depth - 1, -beta, -alpha, &mut tt, &mut killers, &mut history, &mut ctx, 1, next_quiet) {
                    Ok(v) => {
                        let v = -v;
                        undo(&mut work, mv, cap);
                        if v > new_best_score {
                            new_best_score = v;
                            new_best = mv;
                        }
                        if v > alpha {
                            alpha = v;
                            research_proven = Some(mv);
                        }
                    }
                    Err(_) => {
                        undo(&mut work, mv, cap);
                        failed = true;
                        break;
                    }
                }
            }
        }
        if failed {
            // Partial-iteration root move (E7b): a fail-high root move is
            // trusted even if the full-window re-search was cut short;
            // after a fail-low only moves the re-search itself proved count.
            let partial = if aborted_main {
                proven
            } else if main_failed_high {
                Some(main_best)
            } else {
                research_proven
            };
            if let Some(mv) = partial {
                best_move = mv;
            }
            break;
        }
        best_move = new_best;
        best_score = new_best_score;
        depth_completed = depth;
        // A proven win ends the search in every mode. In request-deadline
        // (standalone Hard) mode a proven loss may also answer early: more
        // searching cannot change a forced result within the completed
        // depth. Node-budgeted search keeps its historical behavior.
        if best_score >= MATE_THRESHOLD
            || (request_deadline && best_score <= -MATE_THRESHOLD)
        {
            break;
        }
        // No post-depth early stop: the pre-depth soft rule schedules the
        // next iteration, and the hard deadline aborts an overrunning one
        // (its partial result is discarded above, the last completed depth
        // stands). Idling away the budget here is what the soft rule fixes.
    }
    if !moves.as_slice().contains(&best_move) {
        best_move = moves.as_slice()[0];
    }
    SearchInfo {
        best_move: Some(best_move),
        nodes: ctx.nodes,
        depth_completed,
        score: if depth_completed > 0 { best_score } else { 0 },
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Difficulty {
    Easy,
    Medium,
    Hard,
}

impl Difficulty {
    /// Standalone (timed) presets: (max depth, search deadline ms).
    ///
    /// Documented weakening rule — only Easy and Medium are weakened, and
    /// only by search depth/time: Easy searches 3 plies (≤0.4 s), Medium 5
    /// plies (≤0.8 s). Hard is full strength within the brief's one-second
    /// request ceiling: no depth cap in practice (16) and a 950 ms search
    /// deadline, reserving `HARD_RETURN_RESERVE_MS` of the 1,000 ms request
    /// budget for the reply to reach the UI.
    pub fn budget(self) -> (u32, i64) {
        match self {
            Difficulty::Easy => (3, 400),
            Difficulty::Medium => (5, 800),
            Difficulty::Hard => (
                16,
                (HARD_REQUEST_BUDGET_MS - HARD_RETURN_RESERVE_MS) as i64,
            ),
        }
    }

    /// (max depth, node cap) for clock-free bounded search. Difficulty must
    /// stay distinguishable at any host budget, so the cap applies even
    /// when the host allows more.
    pub fn node_caps(self) -> (u32, u64) {
        match self {
            Difficulty::Easy => (3, 1_500),
            Difficulty::Medium => (7, 20_000),
            // 500k is the largest node budget an Arena host offers. Always
            // self-cap there so an out-of-contract larger value cannot make
            // the component run until the worker deadline/OOM forfeits it.
            Difficulty::Hard => (12, 500_000),
        }
    }

    fn discriminant(self) -> u64 {
        match self {
            Difficulty::Easy => 0,
            Difficulty::Medium => 1,
            Difficulty::Hard => 2,
        }
    }
}

/// Clock-free, node-budgeted, seeded search — the Arena `choose-move`
/// entry point. Deterministic for identical
/// `(state, difficulty, node_budget, seed)`. The budget is a hard ceiling;
/// on exhaustion the last completed iteration (or a seeded legal move if
/// none completed) is returned, so the result is always legal.
pub fn find_best_move_bounded(
    state: &State,
    difficulty: Difficulty,
    node_budget: u32,
    seed: u32,
) -> Option<Move> {
    find_best_move_bounded_with_context(
        state,
        difficulty,
        node_budget,
        seed,
        SearchContext::EMPTY,
    )
}

pub fn find_best_move_bounded_with_context(
    state: &State,
    difficulty: Difficulty,
    node_budget: u32,
    seed: u32,
    context: SearchContext<'_>,
) -> Option<Move> {
    find_best_move_bounded_with_info(state, difficulty, node_budget, seed, context).best_move
}

/// Bounded search plus its observable counters. `info.nodes` is accepted as
/// well as programmatically asserted never to exceed the effective budget.
pub fn find_best_move_bounded_with_info(
    state: &State,
    difficulty: Difficulty,
    node_budget: u32,
    seed: u32,
    context: SearchContext<'_>,
) -> SearchInfo {
    let (max_depth, cap) = difficulty.node_caps();
    let limit = (node_budget as u64).min(cap);
    let mixed_seed = (seed as u64)
        ^ state.hash
        ^ limit.wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ difficulty.discriminant().wrapping_mul(0xBF58_476D_1CE4_E5B9);
    find_best_move_impl(
        state,
        max_depth,
        ClockLimit::None,
        Some(limit),
        Some(mixed_seed),
        context,
    )
}

/// Difficulty presets mirror the oracle; `time_ms_override` replaces the clock
/// (None keeps it). `Some(0)`/negative disables the clock: deterministic.
pub fn search_with_difficulty(
    state: &State,
    diff: Difficulty,
    time_ms_override: Option<i64>,
) -> Option<Move> {
    search_with_difficulty_context(state, diff, time_ms_override, SearchContext::EMPTY)
}

pub fn search_with_difficulty_context(
    state: &State,
    diff: Difficulty,
    time_ms_override: Option<i64>,
    context: SearchContext<'_>,
) -> Option<Move> {
    let (d, t) = diff.budget();
    find_best_move_with_context(state, d, time_ms_override.unwrap_or(t), context)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::movegen::{Board, Piece};

    fn ctx() -> Ctx {
        Ctx {
            deadline_ms: None,
            nodes: 0,
            prior_counts: crate::hash::FxHashMap::default(),
            path_hashes: Vec::new(),
            root_side: Side::Bottom,
            node_limit: None,
        }
    }

    #[test]
    fn quiescence_scores_an_unanswerable_den_threat_two_plies_deep() {
        // Bottom to move at ply 5; Top's cat sits on (7,3), one step from
        // Bottom's den, and no Bottom piece can capture it or reach Top's
        // den. Bottom plays anything, Top enters at ply 7: the value must
        // match what negamax reports for the same line, -(WIN - 7).
        let mut board = Board { sq: [None; 63] };
        board.set(7, 3, Some((Side::Top, Piece::Cat)));
        board.set(0, 6, Some((Side::Top, Piece::Rat)));
        board.set(2, 0, Some((Side::Bottom, Piece::Dog)));
        let mut state = State::from_board(board, Side::Bottom);
        let mut history = HistoryTable::new();
        let mut c = ctx();
        let v = quiescence_child(&mut state, -INF, INF, &mut history, &mut c, 0, 0, 5).expect("no limit");
        assert_eq!(v, -WIN + 7);
        // The side next to the enemy den scores the exact win-in-1.
        let mut top = State::from_board(state.board.clone(), Side::Top);
        let v = quiescence_child(&mut top, -INF, INF, &mut history, &mut c, 0, 0, 5).expect("no limit");
        assert_eq!(v, WIN - 6);
    }
}
