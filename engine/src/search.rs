//! Bounded iterative-deepening negamax: TT, killers, history, quiescence.
//!
//! Faithful port of the Python oracle's search with two deliberate fixes,
//! both noted inline: correct aspiration re-search triggering (the oracle
//! re-searches every depth ≥ 4 due to a tautological condition), and a
//! platform-safe clock (`crate::clock_ms`, never `Instant`, which panics on
//! the browser target). Strength impact is measured via the Elo gate.

use crate::eval::evaluate;
use crate::hash::hash_position;
use crate::movegen::{apply, gen_moves, is_trap, trap_owner, undo, Move, Side, State};
use std::collections::HashMap;
use std::time::Duration;

pub const INF: i32 = 1_000_000_000;
pub const WIN: i32 = 100_000;

/// Host-provided millisecond clock for the browser target, where the
/// standard clock traps. The JS host passes `Date.now()` at instantiate.
#[cfg(target_arch = "wasm32")]
unsafe extern "C" {
    fn jungle_now_ms() -> u64;
}

/// Milliseconds since the Unix epoch. Native uses the system clock; wasm
/// uses the host-provided `jungle_now_ms` import (never Instant/SystemTime,
/// which trap on the browser target).
pub fn clock_ms() -> u64 {
    #[cfg(target_arch = "wasm32")]
    return unsafe { jungle_now_ms() };
    #[cfg(not(target_arch = "wasm32"))]
    {
        use std::time::{SystemTime, UNIX_EPOCH};
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or(Duration::ZERO)
            .as_millis() as u64
    }
}

#[derive(Clone, Copy)]
struct TTEntry {
    depth: u32,
    value: i32,
    flag: u8, // 0 exact, 1 lower, 2 upper
    best: Option<Move>,
}

type Key = (i32, i32, i32, i32, u8);

fn move_key(m: Move) -> Key {
    (m.fr, m.fc, m.tr, m.tc, m.pt.rank() as u8)
}

fn order_moves(
    state: &State,
    moves: Vec<Move>,
    tt_move: Option<Move>,
    killer: Option<Move>,
    history: &HashMap<Key, i32>,
) -> Vec<Move> {
    let mut scored: Vec<(i32, Move)> = moves
        .into_iter()
        .map(|m| {
            let mut s = 0;
            if tt_move == Some(m) {
                return (20000, m);
            }
            let opp_den = match m.side {
                Side::Top => (8, 3),
                Side::Bottom => (0, 3),
            };
            if (m.tr, m.tc) == opp_den {
                return (15000, m);
            }
            if m.cap {
                match state.board.get(m.tr, m.tc) {
                    Some((_, victim)) => {
                        s += 1200 + (victim.rank() as i32) * 50 - (m.pt.rank() as i32) * 2;
                        if is_trap(m.tr, m.tc) {
                            if let Some(owner) = trap_owner(m.tr, m.tc) {
                                // victim side: occupant of destination
                                let (d_side, _) =
                                    state.board.get(m.tr, m.tc).expect("capture target");
                                if owner != d_side {
                                    s += 400;
                                }
                            }
                        }
                    }
                    None => s += 800,
                }
                s += history.get(&move_key(m)).copied().unwrap_or(0) / 4;
            } else if m.jump {
                s += 600 + history.get(&move_key(m)).copied().unwrap_or(0) / 8;
            } else {
                s += history.get(&move_key(m)).copied().unwrap_or(0);
            }
            if killer == Some(m) {
                s += 900;
            }
            let before =
                (m.fr - opp_den.0).abs() + (m.fc - opp_den.1).abs();
            let after = (m.tr - opp_den.0).abs() + (m.tc - opp_den.1).abs();
            if after < before {
                s += (before - after) * 8;
            }
            (s, m)
        })
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0));
    scored.into_iter().map(|(_, m)| m).collect()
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

pub struct Ctx {
    pub deadline_ms: Option<u64>,
    pub nodes: u64,
}

impl Ctx {
    pub fn check(&self) -> Result<(), ()> {
        if let Some(dl) = self.deadline_ms {
            if clock_ms() > dl {
                return Err(());
            }
        }
        Ok(())
    }
}

fn quiescence(
    state: &mut State,
    mut alpha: i32,
    beta: i32,
    tt: &mut HashMap<u64, TTEntry>,
    history: &mut HashMap<Key, i32>,
    ctx: &mut Ctx,
    depth: u32,
) -> Result<i32, ()> {
    ctx.nodes += 1;
    if ctx.nodes % 3072 == 0 {
        ctx.check()?;
    }
    // Terminal: winner relative to side to move, like the oracle.
    if let Some(w) = crate::movegen::winner(&state.board) {
        return Ok(if w == state.side { WIN } else { -WIN });
    }
    if gen_moves(state).is_empty() {
        return Ok(0);
    }
    let stand_pat = evaluate(&state.board, state.side);
    if stand_pat >= beta {
        return Ok(beta);
    }
    if alpha < stand_pat {
        alpha = stand_pat;
    }
    let mut tacticals: Vec<Move> = gen_moves(state)
        .into_iter()
        .filter(|m| is_tactical(state, *m))
        .collect();
    if tacticals.is_empty() {
        return Ok(stand_pat);
    }
    tacticals = order_moves(state, tacticals, None, None, history);
    if tacticals.len() > 12 {
        tacticals.truncate(12);
    }
    for mv in tacticals {
        ctx.check()?;
        let cap = apply(state, mv);
        let score = match quiescence(state, -beta, -alpha, tt, history, ctx, depth + 1) {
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
        if depth > 4 {
            break;
        }
    }
    Ok(alpha)
}

#[allow(clippy::too_many_arguments)]
fn negamax(
    state: &mut State,
    depth: u32,
    mut alpha: i32,
    beta: i32,
    tt: &mut HashMap<u64, TTEntry>,
    killers: &mut HashMap<u32, Move>,
    history: &mut HashMap<Key, i32>,
    ctx: &mut Ctx,
    ply: u32,
) -> Result<i32, ()> {
    ctx.nodes += 1;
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
    if depth == 0 {
        return quiescence(state, alpha, beta, tt, history, ctx, 0);
    }
    let h = hash_position(&state.board, state.side);
    let mut beta = beta;
    if let Some(e) = tt.get(&h).copied() {
        if e.depth >= depth {
            match e.flag {
                0 => return Ok(e.value),
                1 => alpha = alpha.max(e.value),
                _ => beta = beta.min(e.value),
            }
            if alpha >= beta {
                return Ok(e.value);
            }
        }
    }
    let entry_best = tt.get(&h).and_then(|e| e.best);
    let moves = gen_moves(state);
    if moves.is_empty() {
        return Ok(-WIN + ply as i32);
    }
    let killer = killers.get(&ply).copied();
    let moves = order_moves(state, moves, entry_best, killer, history);
    let mut best_val = -INF;
    let mut best_move = None;
    let orig_alpha = alpha;
    for mv in moves {
        let cap = apply(state, mv);
        let val = match negamax(state, depth - 1, -beta, -alpha, tt, killers, history, ctx, ply + 1)
        {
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
                let k = move_key(mv);
                *history.entry(k).or_insert(0) += (depth * depth) as i32;
            }
        }
        if alpha >= beta {
            if !mv.cap {
                killers.insert(ply, mv);
                let k = move_key(mv);
                *history.entry(k).or_insert(0) += (depth * depth) as i32;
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
    let replace = tt.get(&h).map(|e| depth >= e.depth).unwrap_or(true);
    if replace {
        tt.insert(
            h,
            TTEntry {
                depth,
                value: best_val,
                flag,
                best: best_move,
            },
        );
    }
    Ok(best_val)
}

/// Fixed-depth-or-time search. `time_ms <= 0` means no clock: fully
/// deterministic, used by pins and parity matches.
pub fn find_best_move(state: &State, max_depth: u32, time_ms: i64) -> Option<Move> {
    let moves = gen_moves(state);
    if moves.is_empty() {
        return None;
    }
    if moves.len() == 1 {
        return Some(moves[0]);
    }
    let opp_den = match state.side {
        Side::Top => (8, 3),
        Side::Bottom => (0, 3),
    };
    for mv in &moves {
        if (mv.tr, mv.tc) == opp_den {
            return Some(*mv);
        }
    }
    let deadline_ms = if time_ms > 0 {
        Some(clock_ms() + time_ms as u64)
    } else {
        None
    };
    // Soft deadline: a completed iteration's score is kept, an aborted one
    // is discarded, so overrun safety comes from the hard deadline while
    // depth scheduling uses elapsed time. Deeper iterations typically cost
    // several times the previous one: start one only while elapsed time is
    // at most half the budget.
    let start_ms = deadline_ms.map(|_| clock_ms());
    let mut tt: HashMap<u64, TTEntry> = HashMap::new();
    let mut killers: HashMap<u32, Move> = HashMap::new();
    let mut history: HashMap<Key, i32> = HashMap::new();
    let mut ctx = Ctx {
        deadline_ms,
        nodes: 0,
    };
    let mut work = state.clone();
    let mut best_move = moves[0];
    let mut best_score = -INF;
    for depth in 1..=max_depth {
        if let (Some(dl), Some(start)) = (deadline_ms, start_ms) {
            let elapsed = clock_ms().saturating_sub(start);
            if depth > 1 && elapsed.saturating_mul(2) > dl.saturating_sub(start) {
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
        let ordered = order_moves(&work, moves.clone(), Some(best_move), None, &history);
        let mut new_best = best_move;
        let mut new_best_score = -INF;
        let mut failed = false;
        let mut res = Ok(());
        for (i, mv) in ordered.iter().enumerate() {
            if let Some(dl) = deadline_ms {
                if clock_ms() + 20 > dl {
                    res = Err(());
                    break;
                }
            }
            let cap = apply(&mut work, *mv);
            // negamax returns opponent-relative values (side already flipped);
            // the single negation below converts to our perspective.
            let val = if i == 0 {
                negamax(&mut work, depth - 1, -beta, -alpha, &mut tt, &mut killers, &mut history, &mut ctx, 1)
            } else {
                match negamax(&mut work, depth - 1, -alpha - 1, -alpha, &mut tt, &mut killers, &mut history, &mut ctx, 1) {
                    Ok(v) => {
                        if -v > alpha && -v < beta {
                            negamax(&mut work, depth - 1, -beta, -alpha, &mut tt, &mut killers, &mut history, &mut ctx, 1)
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
                    undo(&mut work, *mv, cap);
                    res = Err(());
                    break;
                }
            };
            undo(&mut work, *mv, cap);
            if val > new_best_score {
                new_best_score = val;
                new_best = *mv;
            }
            if val > alpha {
                alpha = val;
            }
            if alpha >= beta {
                break;
            }
        }
        if res.is_err() {
            failed = true;
        }
        // FIX vs oracle: re-search only on a genuine window failure, i.e. the
        // best score fell at or outside the aspiration window. (The oracle's
        // `new_best_score <= alpha` check is tautological after alpha was
        // raised in-loop, so it re-searches every depth ≥ 4.)
        if !failed && windowed && (new_best_score <= best_score - 50 || new_best_score >= best_score + 50) {
            let mut alpha = -INF;
            let beta = INF;
            new_best_score = -INF;
            for mv in &ordered {
                if ctx.check().is_err() {
                    failed = true;
                    break;
                }
                let cap = apply(&mut work, *mv);
                match negamax(&mut work, depth - 1, -beta, -alpha, &mut tt, &mut killers, &mut history, &mut ctx, 1) {
                    Ok(v) => {
                        let v = -v;
                        undo(&mut work, *mv, cap);
                        if v > new_best_score {
                            new_best_score = v;
                            new_best = *mv;
                        }
                        alpha = alpha.max(v);
                    }
                    Err(_) => {
                        undo(&mut work, *mv, cap);
                        failed = true;
                        break;
                    }
                }
            }
        }
        if failed {
            break;
        }
        best_move = new_best;
        best_score = new_best_score;
        if best_score >= 90000 {
            break;
        }
        // No post-depth early stop: the pre-depth soft rule schedules the
        // next iteration, and the hard deadline aborts an overrunning one
        // (its partial result is discarded above, the last completed depth
        // stands). Idling away the budget here is what the soft rule fixes.
    }
    if !moves.contains(&best_move) {
        best_move = moves[0];
    }
    Some(best_move)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Difficulty {
    Easy,
    Medium,
    Hard,
}

impl Difficulty {
    /// Measured depth costs (native, opening): d5 ≈ 39ms, d6 ≈ 85ms,
    /// d7 ≈ 290ms, d8 ≈ 900ms; midgame is cheaper (fewer pieces). Caps are
    /// backstops — the soft deadline usually returns much earlier — while
    /// depths are what buy strength. Easy stays shallow on purpose.
    pub fn budget(self) -> (u32, i64) {
        match self {
            Difficulty::Easy => (3, 700),
            Difficulty::Medium => (6, 2000),
            Difficulty::Hard => (8, 5000),
        }
    }
}

/// Difficulty presets mirror the oracle; `time_ms_override` replaces the clock
/// (None keeps it). `Some(0)`/negative disables the clock: deterministic.
pub fn search_with_difficulty(
    state: &State,
    diff: Difficulty,
    time_ms_override: Option<i64>,
) -> Option<Move> {
    let (d, t) = diff.budget();
    find_best_move(state, d, time_ms_override.unwrap_or(t))
}
