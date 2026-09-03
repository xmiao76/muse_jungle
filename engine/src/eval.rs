//! Static evaluation from the side-to-move's perspective.
//!
//! Ported from the Python oracle's evaluator with one deliberate fix: the
//! oracle scores win threats asymmetrically (+240 own-adjacent vs −260
//! enemy-adjacent, +40 vs −45 at distance 2). This engine uses mirrored
//! magnitudes (240/40) so `evaluate(b, TOP) == -evaluate(b, BOTTOM)` holds
//! exactly (pinned in tests/eval_symmetry.rs). Elo impact is measured, not
//! assumed (see STRENGTH.md Phase 2 entry).

use crate::movegen::{gen_moves, is_river, is_trap, trap_owner, winner, Board, Piece, Side, COLS, ROWS};

const VALUES: [i32; 9] = [0, 170, 200, 310, 410, 520, 650, 720, 810];

const WIN_THREAT_ADJ: i32 = 240;
const WIN_THREAT_2: i32 = 40;

fn opp_den(side: Side) -> (i32, i32) {
    match side {
        Side::Top => (8, 3),
        Side::Bottom => (0, 3),
    }
}

fn own_den(side: Side) -> (i32, i32) {
    match side {
        Side::Top => (0, 3),
        Side::Bottom => (8, 3),
    }
}

fn opp_traps(side: Side) -> [(i32, i32); 3] {
    match side {
        Side::Top => [(8, 2), (8, 4), (7, 3)],
        Side::Bottom => [(0, 2), (0, 4), (1, 3)],
    }
}

const CENTER: [(i32, i32); 5] = [(3, 3), (4, 3), (5, 3), (4, 2), (4, 4)];

fn manhattan(r1: i32, c1: i32, r2: i32, c2: i32) -> i32 {
    (r1 - r2).abs() + (c1 - c2).abs()
}

pub fn evaluate(board: &Board, side_to_move: Side) -> i32 {
    if let Some(w) = winner(board) {
        return if w == side_to_move { 100000 } else { -100000 };
    }
    let mut score = 0;
    let mut river_rats = [0i32, 0i32];
    let mut trap_occ = [0i32, 0i32];
    let mut den_def = [0i32, 0i32];
    let idx = |s: Side| s as usize;

    for r in 0..ROWS {
        for c in 0..COLS {
            let (side, pt) = match board.get(r, c) {
                Some(p) => p,
                None => continue,
            };
            let base = VALUES[pt.rank() as usize];
            let mut eff = base;
            if is_trap(r, c) {
                if let Some(owner) = trap_owner(r, c) {
                    if owner != side {
                        eff = base / 8;
                    }
                }
            }
            let od = opp_den(side);
            let dist = manhattan(r, c, od.0, od.1);
            let mut adv = (14 - dist) * 4;
            if dist <= 2 {
                adv += 25;
            } else if dist <= 4 {
                adv += 10;
            }
            if c == 3 {
                adv += 8;
                if (3..=5).contains(&r) {
                    adv += 4;
                }
            } else if c == 2 || c == 4 {
                adv += 3;
            }
            if pt == Piece::Rat {
                if is_river(r, c) {
                    river_rats[idx(side)] += 1;
                    let depth = match side {
                        Side::Top => r,
                        Side::Bottom => 8 - r,
                    };
                    adv += 12 + (depth - 2).max(0) * 3;
                    if matches!(c, 1 | 2 | 4 | 5) {
                        adv += 6;
                    }
                } else if matches!(
                    (r, c),
                    (2, 0) | (2, 1) | (2, 5) | (2, 6) | (6, 0) | (6, 1) | (6, 5) | (6, 6)
                ) {
                    adv += 6;
                }
            }
            if pt == Piece::Lion || pt == Piece::Tiger {
                if (3..=5).contains(&r) && matches!(c, 0 | 3 | 6) {
                    adv += 12;
                }
                if pt == Piece::Lion && matches!(c, 1 | 2 | 4 | 5) && (r == 2 || r == 6) {
                    adv += 14;
                }
            }
            if pt == Piece::Elephant && dist <= 4 {
                adv += 6;
            }
            if opp_traps(side).contains(&(r, c)) {
                adv += 35;
                trap_occ[idx(side)] += 1;
            }
            let nd = own_den(side);
            if manhattan(r, c, nd.0, nd.1) == 1 {
                if !is_trap(r, c) || trap_owner(r, c) == Some(side) {
                    adv += 18;
                    den_def[idx(side)] += 1;
                } else {
                    adv += 8;
                }
            }
            let total = eff + adv;
            if side == side_to_move {
                score += total;
            } else {
                score -= total;
            }
        }
    }

    let o = idx(side_to_move.opposite());
    let s = idx(side_to_move);
    score += (river_rats[s] - river_rats[o]) * 35;
    score += (trap_occ[s] - trap_occ[o]) * 22;
    score += (den_def[s] - den_def[o]) * 12;

    // Mobility (fresh movegen counts, like the oracle).
    let mut probe_self = crate::movegen::State {
        board: board.clone(),
        side: side_to_move,
    };
    let mob_self = gen_moves(&probe_self).len() as i32;
    probe_self.side = side_to_move.opposite();
    let mob_opp = gen_moves(&probe_self).len() as i32;
    score += (mob_self - mob_opp) * 5;

    // Win threats, mirrored magnitudes (symmetry fix, see module docs).
    let od = opp_den(side_to_move);
    if board.get(od.0, od.1).is_none() {
        for r in 0..ROWS {
            for c in 0..COLS {
                if let Some((p_side, _)) = board.get(r, c) {
                    if p_side == side_to_move {
                        match manhattan(r, c, od.0, od.1) {
                            1 => score += WIN_THREAT_ADJ,
                            2 => score += WIN_THREAT_2,
                            _ => {}
                        }
                    }
                }
            }
        }
    }
    let nd = own_den(side_to_move);
    if board.get(nd.0, nd.1).is_none() {
        for r in 0..ROWS {
            for c in 0..COLS {
                if let Some((p_side, _)) = board.get(r, c) {
                    if p_side == side_to_move.opposite() {
                        match manhattan(r, c, nd.0, nd.1) {
                            1 => score -= WIN_THREAT_ADJ,
                            2 => score -= WIN_THREAT_2,
                            _ => {}
                        }
                    }
                }
            }
        }
    }

    let mut center = 0;
    for (cr, cc) in CENTER {
        if let Some((p_side, _)) = board.get(cr, cc) {
            if p_side == side_to_move {
                center += 1;
            } else {
                center -= 1;
            }
        }
    }
    score += center * 7;

    // Trapped piece with an adjacent attacker.
    for r in 0..ROWS {
        for c in 0..COLS {
            if !is_trap(r, c) {
                continue;
            }
            let owner = match trap_owner(r, c) {
                Some(o) => o,
                None => continue,
            };
            let occupant = match board.get(r, c) {
                Some(p) if p.0 != owner => p,
                _ => continue,
            };
            let _ = occupant;
            for (dr, dc) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let (nr, nc) = (r + dr, c + dc);
                if nr < 0 || nr >= ROWS || nc < 0 || nc >= COLS {
                    continue;
                }
                if let Some((a_side, _)) = board.get(nr, nc) {
                    if a_side == owner {
                        if side_to_move == owner {
                            score += 18;
                        } else {
                            score -= 18;
                        }
                        break;
                    }
                }
            }
        }
    }
    score
}
