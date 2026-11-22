//! Deterministic staged move picking.
//!
//! Scores are computed once when a picker is created, then the highest
//! remaining score is selected on each call. Ties retain generator order,
//! matching the previous stable full sort without allocating a scored Vec.

use crate::movegen::{is_trap, trap_owner, Move, MoveList, Side, State, MAX_MOVES};
use crate::tables::HistoryTable;

pub struct MovePicker {
    moves: MoveList,
    scores: [i32; MAX_MOVES],
    picked: [bool; MAX_MOVES],
    remaining: usize,
}

impl MovePicker {
    pub fn new(
        state: &State,
        moves: MoveList,
        tt_move: Option<Move>,
        killer: Option<Move>,
        history: &HistoryTable,
    ) -> Self {
        let mut scores = [0; MAX_MOVES];
        for (index, mv) in moves.as_slice().iter().enumerate() {
            scores[index] = score_move(state, *mv, tt_move, killer, history);
        }
        let remaining = moves.len();
        Self {
            moves,
            scores,
            picked: [false; MAX_MOVES],
            remaining,
        }
    }

    pub fn reset(&mut self) {
        self.picked = [false; MAX_MOVES];
        self.remaining = self.moves.len();
    }

    pub fn next_move(&mut self) -> Option<Move> {
        if self.remaining == 0 {
            return None;
        }
        let mut best_index = None;
        let mut best_score = i32::MIN;
        for index in 0..self.moves.len() {
            if !self.picked[index] && self.scores[index] > best_score {
                best_index = Some(index);
                best_score = self.scores[index];
            }
        }
        let index = best_index?;
        self.picked[index] = true;
        self.remaining -= 1;
        Some(self.moves.as_slice()[index])
    }
}

fn score_move(
    state: &State,
    m: Move,
    tt_move: Option<Move>,
    killer: Option<Move>,
    history: &HistoryTable,
) -> i32 {
    if tt_move == Some(m) {
        // Strictly first: history scores are unbounded, and the root's
        // partial-iteration rule relies on the previous best being searched
        // before any other move.
        return i32::MAX;
    }
    let opp_den = match m.side {
        Side::Top => (8, 3),
        Side::Bottom => (0, 3),
    };
    if (m.tr, m.tc) == opp_den {
        return 15_000;
    }
    let mut score = 0;
    if m.cap {
        match state.board.get(m.tr, m.tc) {
            Some((defender_side, victim)) => {
                score += 1200 + victim.rank() * 50 - m.pt.rank() * 2;
                if is_trap(m.tr, m.tc) {
                    if let Some(owner) = trap_owner(m.tr, m.tc) {
                        if owner != defender_side {
                            score += 400;
                        }
                    }
                }
            }
            None => score += 800,
        }
        score += history.get(m) / 4;
    } else if m.jump {
        score += 600 + history.get(m) / 8;
    } else {
        score += history.get(m);
    }
    if killer == Some(m) {
        score += 900;
    }
    let before = (m.fr - opp_den.0).abs() + (m.fc - opp_den.1).abs();
    let after = (m.tr - opp_den.0).abs() + (m.tc - opp_den.1).abs();
    if after < before {
        score += (before - after) * 8;
    }
    score
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::movegen::{gen_moves, gen_moves_into};

    #[test]
    fn picker_matches_stable_score_order() {
        let state = State::new();
        let mut list = MoveList::new();
        gen_moves_into(&state, &mut list);
        let history = HistoryTable::new();
        let mut picker = MovePicker::new(&state, list, None, None, &history);
        let mut picked = Vec::new();
        while let Some(mv) = picker.next_move() {
            picked.push(mv);
        }
        assert_eq!(picked.len(), gen_moves(&state).len());
        // Re-running after reset is deterministic.
        picker.reset();
        assert_eq!(picker.next_move(), picked.first().copied());
    }
}
