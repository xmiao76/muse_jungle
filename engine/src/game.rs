//! Game layer: position plus clocks and termination.
//!
//! Move generation itself never consults the clocks, so perft and the golden
//! corpus are unaffected by them. Terminal adjudication follows canonical
//! `desktop-jungle-v2` order: den, elimination, immobilization, repetition,
//! no-capture.

use crate::movegen::{gen_moves, winner as den_winner, Move, Side, Square, State};

/// Plies without a capture after which the game is drawn.
pub const DRAW_PLIES: u32 = 100;
/// Occurrences of one position (board + side to move) that draw the game.
pub const REPETITION_LIMIT: usize = 3;

/// Terminal/ongoing status with the canonical wire reason string.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    Playing,
    Won(Side, &'static str),
    Drawn(&'static str),
}

impl Outcome {
    pub fn winner(self) -> Option<Side> {
        match self {
            Outcome::Won(s, _) => Some(s),
            _ => None,
        }
    }
    pub fn reason(self) -> &'static str {
        match self {
            Outcome::Playing => "",
            Outcome::Won(_, r) | Outcome::Drawn(r) => r,
        }
    }
    pub fn is_terminal(self) -> bool {
        !matches!(self, Outcome::Playing)
    }
}

pub struct Game {
    pub state: State,
    pub plies: u32,
    pub since_capture: u32,
    hist: Vec<(Move, Square, u32)>,
    position_hashes: Vec<u64>,
}

impl Game {
    pub fn new() -> Game {
        let state = State::new();
        let hash = state.hash;
        Game {
            state,
            plies: 0,
            since_capture: 0,
            hist: Vec::new(),
            position_hashes: vec![hash],
        }
    }

    pub fn new_game(first: Side) -> Game {
        let mut g = Game::new();
        g.state.set_side(first);
        g.position_hashes[0] = g.state.hash;
        g
    }

    /// Construct a game around an arbitrary position. Search repetition
    /// context starts at this position; no earlier history is invented.
    pub fn from_state(state: State, since_capture: u32) -> Game {
        let hash = state.hash;
        Game {
            state,
            plies: 0,
            since_capture,
            hist: Vec::new(),
            position_hashes: vec![hash],
        }
    }

    /// Hashes for the initial position and after every committed ply.
    pub fn position_hashes(&self) -> &[u64] {
        &self.position_hashes
    }

    pub fn legal_moves(&self) -> Vec<Move> {
        gen_moves(&self.state)
    }

    pub fn history_moves(&self) -> Vec<Move> {
        self.hist.iter().map(|(m, _, _)| *m).collect()
    }

    pub fn apply(&mut self, m: Move) {
        let captured = crate::movegen::apply(&mut self.state, m);
        self.hist.push((m, captured, self.since_capture));
        self.position_hashes.push(self.state.hash);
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
        self.position_hashes.pop();
        self.since_capture = since_capture;
        self.plies -= 1;
        Some(m)
    }

    fn piece_count(&self, side: Side) -> usize {
        self.state
            .board
            .sq
            .iter()
            .filter(|sq| matches!(sq, Some((s, _)) if *s == side))
            .count()
    }

    /// Canonical terminal checks, in order. Evaluated on the current side to
    /// move (after a commit, that is the opponent of the mover).
    pub fn outcome(&self) -> Outcome {
        if let Some(w) = den_winner(&self.state.board) {
            return Outcome::Won(w, "den");
        }
        if self.piece_count(self.state.side) == 0 {
            return Outcome::Won(self.state.side.opposite(), "elimination");
        }
        if self.piece_count(self.state.side.opposite()) == 0 {
            return Outcome::Won(self.state.side, "elimination");
        }
        if gen_moves(&self.state).is_empty() {
            return Outcome::Won(self.state.side.opposite(), "immobilization");
        }
        if self
            .position_hashes
            .iter()
            .filter(|&&h| h == self.state.hash)
            .count()
            >= REPETITION_LIMIT
        {
            return Outcome::Drawn("repetition");
        }
        if self.since_capture >= DRAW_PLIES {
            return Outcome::Drawn("no-capture");
        }
        Outcome::Playing
    }

    /// Den winner, or the opponent of a side with no pieces / no legal moves.
    pub fn winner(&self) -> Option<Side> {
        self.outcome().winner()
    }

    pub fn is_draw(&self) -> bool {
        matches!(self.outcome(), Outcome::Drawn(_))
    }

    pub fn is_terminal(&self) -> bool {
        self.outcome().is_terminal()
    }
}

impl Default for Game {
    fn default() -> Self {
        Game::new()
    }
}
