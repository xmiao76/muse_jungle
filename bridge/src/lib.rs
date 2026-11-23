//! Session protocol: the single bridge both consumers (desktop backend,
//! web worker) talk to. The session owns the authoritative position; the UI
//! never reimplements rules. All data crosses as plain DTOs plus the stable
//! `fr,fc-tr,tc:PIECE:capture:jump` move encoding shared with the corpus.

use jungle_engine::game::Game;
use jungle_engine::movegen::{Move, Piece, Side};
use jungle_engine::search::{
    clock_ms, find_best_move_before_deadline_with_context, find_best_move_with_context, Difficulty,
    SearchContext, HARD_REQUEST_BUDGET_MS,
};

pub mod rpc;

/// Data-transfer move: stable encoding, no engine internals.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MoveDto {
    pub fr: i32,
    pub fc: i32,
    pub tr: i32,
    pub tc: i32,
    pub piece: Piece,
    pub side: Side,
    pub capture: bool,
    pub jump: bool,
}

impl MoveDto {
    pub fn of(m: Move) -> MoveDto {
        MoveDto {
            fr: m.fr,
            fc: m.fc,
            tr: m.tr,
            tc: m.tc,
            piece: m.pt,
            side: m.side,
            capture: m.cap,
            jump: m.jump,
        }
    }

    pub fn encode(self) -> String {
        format!(
            "{},{}-{},{}:{}:{}:{}",
            self.fr,
            self.fc,
            self.tr,
            self.tc,
            self.piece.name(),
            self.capture as u8,
            self.jump as u8
        )
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reject {
    EmptySquare,
    WrongSide,
    IllegalMove,
    GameOver,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Applied {
    pub mv: MoveDto,
    pub terminal: bool,
    pub winner: Option<Side>,
    pub draw: bool,
}

#[derive(Clone, Debug)]
pub struct Status {
    pub side: Side,
    pub terminal: bool,
    pub winner: Option<Side>,
    pub draw: bool,
    /// Canonical terminal reason (`den`, `repetition`, ...), "" if playing.
    pub result_reason: &'static str,
    pub plies: u32,
    pub since_capture: u32,
    /// (owner side, piece) captured so far, in order.
    pub captured: Vec<(Side, Piece)>,
}

pub struct Session {
    game: Game,
    difficulty: Difficulty,
    captured: Vec<(Side, Piece)>,
}

impl Session {
    pub fn new() -> Session {
        Session {
            game: Game::new(),
            difficulty: Difficulty::Medium,
            captured: Vec::new(),
        }
    }

    pub fn new_game(&mut self, first: Side) {
        self.game = Game::new_game(first);
        self.captured.clear();
    }

    /// Load an arbitrary position (tests, puzzles, loaded games).
    pub fn from_game(game: Game, difficulty: Difficulty) -> Session {
        Session {
            game,
            difficulty,
            captured: Vec::new(),
        }
    }

    pub fn set_difficulty(&mut self, d: Difficulty) {
        self.difficulty = d;
    }

    pub fn legal_moves(&self) -> Vec<MoveDto> {
        self.game.legal_moves().into_iter().map(MoveDto::of).collect()
    }

    pub fn moves_for(&self, r: i32, c: i32) -> Vec<MoveDto> {
        self.legal_moves()
            .into_iter()
            .filter(|m| m.fr == r && m.fc == c)
            .collect()
    }

    fn record_capture(&mut self, m: Move) {
        if m.cap {
            if let Some(p) = self.game.state.board.get(m.tr, m.tc) {
                self.captured.push(p);
            }
        }
    }

    fn applied(&self, m: Move) -> Applied {
        Applied {
            mv: MoveDto::of(m),
            terminal: self.game.is_terminal(),
            winner: self.game.winner(),
            draw: self.game.is_draw(),
        }
    }

    pub fn human_move(&mut self, fr: i32, fc: i32, tr: i32, tc: i32) -> Result<Applied, Reject> {
        if self.game.is_terminal() {
            return Err(Reject::GameOver);
        }
        let piece = match self.game.state.board.get(fr, fc) {
            None => return Err(Reject::EmptySquare),
            Some(p) => p,
        };
        if piece.0 != self.game.state.side {
            return Err(Reject::WrongSide);
        }
        let hit = self
            .game
            .legal_moves()
            .into_iter()
            .find(|m| m.fr == fr && m.fc == fc && m.tr == tr && m.tc == tc);
        match hit {
            None => Err(Reject::IllegalMove),
            Some(m) => {
                self.record_capture(m);
                self.game.apply(m);
                Ok(self.applied(m))
            }
        }
    }

    /// AI move at the session difficulty (clock-bounded: not deterministic).
    /// Hard anchors its one-second request budget at this call when the
    /// shell did not supply an earlier deadline.
    pub fn ai_move(&mut self) -> Option<MoveDto> {
        if self.difficulty == Difficulty::Hard {
            return self
                .ai_move_before_deadline(clock_ms().saturating_add(HARD_REQUEST_BUDGET_MS));
        }
        let (depth, ms) = self.difficulty.budget();
        self.ai_move_capped(depth, ms)
    }

    /// AI move against an absolute shell-request deadline (epoch ms, the
    /// `Date.now()` domain). Worker/queue time already spent counts
    /// against it; an expired deadline still applies a legal fallback.
    pub fn ai_move_before_deadline(&mut self, deadline_epoch_ms: u64) -> Option<MoveDto> {
        if self.game.is_terminal() {
            return None;
        }
        let (depth, _) = self.difficulty.budget();
        let context = SearchContext::new(self.game.since_capture, self.game.position_hashes());
        let m = find_best_move_before_deadline_with_context(
            &self.game.state,
            depth,
            deadline_epoch_ms,
            context,
        )?;
        self.record_capture(m);
        self.game.apply(m);
        Some(MoveDto::of(m))
    }

    /// AI move with explicit limits; `time_ms <= 0` is fully deterministic.
    pub fn ai_move_capped(&mut self, max_depth: u32, time_ms: i64) -> Option<MoveDto> {
        if self.game.is_terminal() {
            return None;
        }
        let context = SearchContext::new(self.game.since_capture, self.game.position_hashes());
        let m = find_best_move_with_context(&self.game.state, max_depth, time_ms, context)?;
        self.record_capture(m);
        self.game.apply(m);
        Some(MoveDto::of(m))
    }

    pub fn undo(&mut self) -> Option<MoveDto> {
        let m = self.game.undo()?;
        if m.cap {
            self.captured.pop();
        }
        Some(MoveDto::of(m))
    }

    /// Full board for renderers (row-major). Plain data, no engine types leak
    /// beyond Side/Piece enums, which consumers already name.
    pub fn board_snapshot(&self) -> [[Option<(Side, Piece)>; 7]; 9] {
        let mut out = [[None; 7]; 9];
        for r in 0..9 {
            for c in 0..7 {
                out[r as usize][c as usize] = self.game.state.board.get(r, c);
            }
        }
        out
    }

    pub fn status(&self) -> Status {
        Status {
            side: self.game.state.side,
            terminal: self.game.is_terminal(),
            winner: self.game.winner(),
            draw: self.game.is_draw(),
            result_reason: self.game.outcome().reason(),
            plies: self.game.plies,
            since_capture: self.game.since_capture,
            captured: self.captured.clone(),
        }
    }
}

impl Default for Session {
    fn default() -> Self {
        Session::new()
    }
}

/// Corpus-alphabet board encoding shared by every consumer and test.
pub fn piece_letter(p: Piece) -> char {
    match p {
        Piece::Rat => 'R',
        Piece::Cat => 'C',
        Piece::Dog => 'D',
        Piece::Wolf => 'W',
        Piece::Leopard => 'L',
        Piece::Tiger => 'T',
        Piece::Lion => 'N',
        Piece::Elephant => 'E',
    }
}

/// 63-char row-major board string ('.' empty, upper = TOP, lower = BOTTOM).
pub fn board_string(session: &Session) -> String {
    let mut out = String::with_capacity(63);
    for row in session.board_snapshot() {
        for sq in row {
            match sq {
                None => out.push('.'),
                Some((s, p)) => {
                    let ch = piece_letter(p);
                    out.push(if s == Side::Top {
                        ch
                    } else {
                        ch.to_ascii_lowercase()
                    });
                }
            }
        }
    }
    out
}
