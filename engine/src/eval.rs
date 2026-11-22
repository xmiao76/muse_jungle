//! Static evaluation from the side-to-move's perspective.
//!
//! Ported from the Python oracle's evaluator with one deliberate fix: the
//! oracle scores win threats asymmetrically (+240 own-adjacent vs −260
//! enemy-adjacent, +40 vs −45 at distance 2). This engine uses mirrored
//! magnitudes (240/40) so `evaluate(b, TOP) == -evaluate(b, BOTTOM)` holds
//! exactly (pinned in tests/eval_symmetry.rs). Elo impact is measured, not
//! assumed (see STRENGTH.md Phase 2 entry).

use crate::movegen::{
    is_river, is_trap, mobility_count, trap_owner, winner, Board, Piece, Side, COLS, ROWS,
};

/// Every tunable evaluation weight. `DEFAULT_PARAMS` is what the engine
/// plays with; the offline tuner (`engine/examples/tune.rs`) proposes other
/// sets, which ship only after a component-level A/B confirms them. Every
/// term is accumulated per side and differenced, so any parameter set keeps
/// `evaluate(b, Top) == -evaluate(b, Bottom)` by construction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Params {
    /// Material by rank (index 0 unused): rat .. elephant.
    pub values: [i32; 9],
    /// Advancement per step of true route distance saved (from 14).
    pub adv_slope: i32,
    /// Bonus when the true route to the enemy den is at most 2.
    pub route_near: i32,
    /// Bonus when the true route is 3 or 4.
    pub route_mid: i32,
    /// Centre file (d).
    pub file_center: i32,
    /// Centre file inside the river band.
    pub file_center_mid: i32,
    /// Files c and e.
    pub file_inner: i32,
    /// Rat in the river.
    pub rat_river: i32,
    /// Per river row advanced beyond the second.
    pub rat_river_depth: i32,
    /// Rat on a river column.
    pub rat_river_lane: i32,
    /// Rat on a river-bank launch square.
    pub rat_bank: i32,
    /// Lion/tiger on a jump lane beside the river.
    pub jumper_lane: i32,
    /// Lion on a bank square above/below the river.
    pub lion_bank: i32,
    /// Elephant within four steps of the enemy den.
    pub elephant_near: i32,
    /// Piece standing on an enemy trap (den pressure).
    pub enemy_trap: i32,
    /// Own piece guarding the den from a normal/own-trap square.
    pub den_guard: i32,
    /// Piece one step from the (empty) enemy den.
    pub threat_adj: i32,
    /// Piece two steps from the (empty) enemy den.
    pub threat_2: i32,
    /// Per swimming rat (side difference).
    pub river_rats: i32,
    /// Per piece on enemy traps (side difference).
    pub trap_occupancy: i32,
    /// Per den guard (side difference).
    pub den_defenders: i32,
    /// Per legal move (side difference).
    pub mobility: i32,
    /// Per centre square occupied (side difference).
    pub center: i32,
    /// Enemy piece in our trap with our attacker adjacent.
    pub trapped_attacked: i32,
}

pub const DEFAULT_PARAMS: Params = Params {
    values: [0, 150, 110, 200, 110, 220, 350, 820, 1110],
    adv_slope: 6,
    route_near: 152,
    route_mid: 113,
    file_center: -24,
    file_center_mid: -33,
    file_inner: -15,
    rat_river: -17,
    rat_river_depth: -19,
    rat_river_lane: -18,
    rat_bank: 12,
    jumper_lane: -18,
    lion_bank: 163,
    elephant_near: 79,
    enemy_trap: 35,
    den_guard: 66,
    threat_adj: 240,
    threat_2: 201,
    river_rats: 1,
    trap_occupancy: 22,
    den_defenders: 17,
    mobility: 9,
    center: -13,
    trapped_attacked: 18,
};

impl Params {
    /// Number of scalar weights exposed to the tuner: material for ranks
    /// 1..=8, then the positional terms in declaration order.
    pub const LEN: usize = 8 + 23;

    pub fn to_vec(&self) -> Vec<i32> {
        let mut v = self.values[1..].to_vec();
        v.extend_from_slice(&[
            self.adv_slope,
            self.route_near,
            self.route_mid,
            self.file_center,
            self.file_center_mid,
            self.file_inner,
            self.rat_river,
            self.rat_river_depth,
            self.rat_river_lane,
            self.rat_bank,
            self.jumper_lane,
            self.lion_bank,
            self.elephant_near,
            self.enemy_trap,
            self.den_guard,
            self.threat_adj,
            self.threat_2,
            self.river_rats,
            self.trap_occupancy,
            self.den_defenders,
            self.mobility,
            self.center,
            self.trapped_attacked,
        ]);
        v
    }

    /// Inverse of `to_vec`; `None` unless exactly `LEN` weights are given.
    pub fn from_slice(w: &[i32]) -> Option<Params> {
        if w.len() != Self::LEN {
            return None;
        }
        let mut values = [0i32; 9];
        values[1..].copy_from_slice(&w[..8]);
        let t = &w[8..];
        Some(Params {
            values,
            adv_slope: t[0],
            route_near: t[1],
            route_mid: t[2],
            file_center: t[3],
            file_center_mid: t[4],
            file_inner: t[5],
            rat_river: t[6],
            rat_river_depth: t[7],
            rat_river_lane: t[8],
            rat_bank: t[9],
            jumper_lane: t[10],
            lion_bank: t[11],
            elephant_near: t[12],
            enemy_trap: t[13],
            den_guard: t[14],
            threat_adj: t[15],
            threat_2: t[16],
            river_rats: t[17],
            trap_occupancy: t[18],
            den_defenders: t[19],
            mobility: t[20],
            center: t[21],
            trapped_attacked: t[22],
        })
    }
}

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
    evaluate_inner(board, side_to_move, None, &DEFAULT_PARAMS)
}

/// Evaluate with an explicit parameter set (offline tuning only).
#[doc(hidden)]
pub fn evaluate_params(board: &Board, side_to_move: Side, params: &Params) -> i32 {
    evaluate_inner(board, side_to_move, None, params)
}

/// Evaluate when the caller has already generated the side-to-move's legal
/// moves (quiescence does), avoiding one duplicate mobility generation.
pub(crate) fn evaluate_with_self_mobility(
    board: &Board,
    side_to_move: Side,
    self_mobility: usize,
) -> i32 {
    evaluate_inner(board, side_to_move, Some(self_mobility), &DEFAULT_PARAMS)
}

#[inline]
fn evaluate_inner(
    board: &Board,
    side_to_move: Side,
    self_mobility: Option<usize>,
    p: &Params,
) -> i32 {
    if let Some(w) = winner(board) {
        return if w == side_to_move { 100000 } else { -100000 };
    }
    let mut score = 0;
    let mut river_rats = [0i32, 0i32];
    let mut trap_occ = [0i32, 0i32];
    let mut den_def = [0i32, 0i32];
    let mut threat_score = 0;
    let opp_den_square = opp_den(side_to_move);
    let own_den_square = own_den(side_to_move);
    let opp_den_empty = board.get(opp_den_square.0, opp_den_square.1).is_none();
    let own_den_empty = board.get(own_den_square.0, own_den_square.1).is_none();
    let idx = |s: Side| s as usize;

    for r in 0..ROWS {
        for c in 0..COLS {
            let (side, pt) = match board.get(r, c) {
                Some(p) => p,
                None => continue,
            };
            let base = p.values[pt.rank() as usize];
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
            // Advancement uses the true move distance for this piece's
            // movement class (around/over/through the river), not Manhattan
            // distance, so walkers stuck behind water are not over-valued.
            let route = crate::distance::to_enemy_den(side, pt, r, c);
            let mut adv = (14 - route) * p.adv_slope;
            if route <= 2 {
                adv += p.route_near;
            } else if route <= 4 {
                adv += p.route_mid;
            }
            if c == 3 {
                adv += p.file_center;
                if (3..=5).contains(&r) {
                    adv += p.file_center_mid;
                }
            } else if c == 2 || c == 4 {
                adv += p.file_inner;
            }
            if pt == Piece::Rat {
                if is_river(r, c) {
                    river_rats[idx(side)] += 1;
                    let depth = match side {
                        Side::Top => r,
                        Side::Bottom => 8 - r,
                    };
                    adv += p.rat_river + (depth - 2).max(0) * p.rat_river_depth;
                    if matches!(c, 1 | 2 | 4 | 5) {
                        adv += p.rat_river_lane;
                    }
                } else if matches!(
                    (r, c),
                    (2, 0) | (2, 1) | (2, 5) | (2, 6) | (6, 0) | (6, 1) | (6, 5) | (6, 6)
                ) {
                    adv += p.rat_bank;
                }
            }
            if pt == Piece::Lion || pt == Piece::Tiger {
                if (3..=5).contains(&r) && matches!(c, 0 | 3 | 6) {
                    adv += p.jumper_lane;
                }
                if pt == Piece::Lion && matches!(c, 1 | 2 | 4 | 5) && (r == 2 || r == 6) {
                    adv += p.lion_bank;
                }
            }
            if pt == Piece::Elephant && dist <= 4 {
                adv += p.elephant_near;
            }
            if opp_traps(side).contains(&(r, c)) {
                adv += p.enemy_trap;
                trap_occ[idx(side)] += 1;
            }
            let nd = own_den(side);
            // Every den neighbour is its owner's own trap, so a piece
            // here is always a full-strength guard.
            if manhattan(r, c, nd.0, nd.1) == 1 {
                adv += p.den_guard;
                den_def[idx(side)] += 1;
            }
            // `dist` is to this piece's opposing den, which is exactly the
            // den whose threat the former separate scans evaluated.
            if side == side_to_move {
                if opp_den_empty {
                    match dist {
                        1 => threat_score += p.threat_adj,
                        2 => threat_score += p.threat_2,
                        _ => {}
                    }
                }
            } else if own_den_empty {
                match dist {
                    1 => threat_score -= p.threat_adj,
                    2 => threat_score -= p.threat_2,
                    _ => {}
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
    score += (river_rats[s] - river_rats[o]) * p.river_rats;
    score += (trap_occ[s] - trap_occ[o]) * p.trap_occupancy;
    score += (den_def[s] - den_def[o]) * p.den_defenders;

    // Mobility (allocation-free counts; quiescence can supply its own).
    let mob_self = self_mobility
        .map(|n| n as i32)
        .unwrap_or_else(|| mobility_count(board, side_to_move) as i32);
    let mob_opp = mobility_count(board, side_to_move.opposite()) as i32;
    score += (mob_self - mob_opp) * p.mobility;
    score += threat_score;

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
    score += center * p.center;

    // Trapped piece with an adjacent attacker: only six trap squares exist.
    for (r, c) in [(0, 2), (0, 4), (1, 3), (8, 2), (8, 4), (7, 3)] {
        {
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
                            score += p.trapped_attacked;
                        } else {
                            score -= p.trapped_attacked;
                        }
                        break;
                    }
                }
            }
        }
    }
    score
}
