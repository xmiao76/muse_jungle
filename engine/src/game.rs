//! Game layer: position plus clocks and termination.
//!
//! Move generation itself never consults the clocks, so perft and the golden
//! corpus are unaffected by them. The no-capture draw rule is a template
//! requirement the Python v1 oracle lacks (documented in docs/RULES.md).

use crate::movegen::{gen_moves, winner, Move, Square, State, Side};

/// Plies without a capture after which the game is drawn.
pub const DRAW_PLIES: u32 = 100;

pub struct Game {
    pub state: State,
    pub plies: u32,
    pub since_capture: u32,
    hist: Vec<(Move, Square, u32)>,
}

impl Game {
    pub fn new() -> Game {
        Game {
            state: State::new(),
            plies: 0,
            since_capture: 0,
            hist: Vec::new(),
        }
    }

    pub fn new_game(first: Side) -> Game {
        let mut g = Game::new();
        g.state.side = first;
        g
    }

    pub fn legal_moves(&self) -> Vec<Move> {
        gen_moves(&self.state)
    }

    pub fn apply(&mut self, m: Move) {
        let captured = crate::movegen::apply(&mut self.state, m);
        self.hist.push((m, captured, self.since_capture));
        self.plies += 1;
        if captured.is_some() {
            self.since_capture = 0;
        } else {
            self.since_capture += 1;
        }
    }

    pub fn undo(&mut self) -> Option<Move> {
        let (m, captured, since_capture) = self.hist.pop()?;
        crate::movegen::undo(&mut self.state, m, captured);
        self.since_capture = since_capture;
        self.plies -= 1;
        Some(m)
    }

    /// Den winner, or the opponent of a side with no legal moves (covers
    /// both stalemate and elimination). Draws report no winner.
    pub fn winner(&self) -> Option<Side> {
        if let Some(w) = winner(&self.state.board) {
            return Some(w);
        }
        if gen_moves(&self.state).is_empty() {
            return Some(self.state.side.opposite());
        }
        None
    }

    pub fn is_draw(&self) -> bool {
        self.winner().is_none() && self.since_capture >= DRAW_PLIES
    }

    pub fn is_terminal(&self) -> bool {
        self.winner().is_some() || self.is_draw()
    }
}

impl Default for Game {
    fn default() -> Self {
        Game::new()
    }
}
