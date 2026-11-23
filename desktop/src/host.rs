//! Desktop session host: pure session logic behind the shell commands.
//!
//! Zero third-party dependencies (only bridge + engine), so this file is
//! compiled and tested on any host. The Tauri glue (`main.rs`) maps these
//! plain structs to IPC values; the web worker (Phase 4) maps the same
//! contract to messages. Transport shapes mirror what `ui/js/main.js`
//! consumes: statuses, DTO move lists, and the 63-char board alphabet.

use jungle_bridge::Session;
use jungle_engine::movegen::{Piece, Side};
use jungle_engine::search::Difficulty;

/// The same engine crate version the Arena component reports.
pub const ENGINE_VERSION: &str = jungle_engine::VERSION;
pub const BACKEND: &str = "tauri-native";

fn side_name(s: Side) -> String {
    match s {
        Side::Top => "TOP".to_string(),
        Side::Bottom => "BOTTOM".to_string(),
    }
}

fn parse_side(s: &str) -> Option<Side> {
    match s {
        "TOP" => Some(Side::Top),
        "BOTTOM" => Some(Side::Bottom),
        _ => None,
    }
}

use jungle_bridge::piece_letter;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MoveView {
    pub fr: i32,
    pub fc: i32,
    pub tr: i32,
    pub tc: i32,
    pub piece: String,
    pub side: String,
    pub capture: bool,
    pub jump: bool,
}

impl MoveView {
    pub fn encode(&self) -> String {
        format!(
            "{},{}-{},{}:{}:{}:{}",
            self.fr, self.fc, self.tr, self.tc, self.piece,
            self.capture as u8, self.jump as u8
        )
    }
}

impl From<jungle_bridge::MoveDto> for MoveView {
    fn from(m: jungle_bridge::MoveDto) -> MoveView {
        MoveView {
            fr: m.fr,
            fc: m.fc,
            tr: m.tr,
            tc: m.tc,
            piece: m.piece.name().to_string(),
            side: side_name(m.side),
            capture: m.capture,
            jump: m.jump,
        }
    }
}

#[derive(Clone, Debug)]
pub struct StatusView {
    pub side: String,
    pub terminal: bool,
    pub winner: Option<String>,
    pub draw: bool,
    pub result_reason: String,
    pub plies: u32,
    pub since_capture: u32,
    pub captured: Vec<(String, String)>,
}

impl From<jungle_bridge::Status> for StatusView {
    fn from(s: jungle_bridge::Status) -> StatusView {
        StatusView {
            side: side_name(s.side),
            terminal: s.terminal,
            winner: s.winner.map(side_name),
            draw: s.draw,
            result_reason: s.result_reason.to_string(),
            plies: s.plies,
            since_capture: s.since_capture,
            captured: s
                .captured
                .into_iter()
                .map(|(sd, p)| (side_name(sd), p.name().to_string()))
                .collect(),
        }
    }
}

/// One reply shape for human/ai/undo: ok + optional move + full state.
#[derive(Clone, Debug)]
pub struct Reply {
    pub ok: bool,
    pub reason: String,
    pub mv: Option<MoveView>,
    pub status: StatusView,
    pub board: String,
}

pub struct Host {
    session: Session,
}

impl Host {
    pub fn new() -> Host {
        Host {
            session: Session::new(),
        }
    }

    pub fn info() -> (String, String) {
        (ENGINE_VERSION.to_string(), BACKEND.to_string())
    }

    pub fn set_difficulty(&mut self, d: &str) -> bool {
        let diff = match d {
            "easy" => Difficulty::Easy,
            "medium" => Difficulty::Medium,
            "hard" => Difficulty::Hard,
            _ => return false,
        };
        self.session.set_difficulty(diff);
        true
    }

    pub fn board_string(&self) -> String {
        let mut out = String::with_capacity(63);
        for row in self.session.board_snapshot() {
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

    pub fn status(&self) -> StatusView {
        StatusView::from(self.session.status())
    }

    pub fn new_game(&mut self, first: &str) -> StatusView {
        if let Some(s) = parse_side(first) {
            self.session.new_game(s);
        } else {
            self.session.new_game(Side::Top);
        }
        self.status()
    }

    pub fn legal_moves(&self) -> Vec<MoveView> {
        self.session.legal_moves().into_iter().map(MoveView::from).collect()
    }

    pub fn moves_for(&self, r: i32, c: i32) -> Vec<MoveView> {
        self.session.moves_for(r, c).into_iter().map(MoveView::from).collect()
    }

    fn reply(&self, ok: bool, reason: &str, mv: Option<MoveView>) -> Reply {
        Reply {
            ok,
            reason: reason.to_string(),
            mv,
            status: self.status(),
            board: self.board_string(),
        }
    }

    pub fn human_move(&mut self, fr: i32, fc: i32, tr: i32, tc: i32) -> Reply {
        match self.session.human_move(fr, fc, tr, tc) {
            Ok(a) => self.reply(true, "", Some(MoveView::from(a.mv))),
            Err(e) => self.reply(
                false,
                match e {
                    jungle_bridge::Reject::EmptySquare => "empty",
                    jungle_bridge::Reject::WrongSide => "wrong-side",
                    jungle_bridge::Reject::IllegalMove => "illegal",
                    jungle_bridge::Reject::GameOver => "game-over",
                },
                None,
            ),
        }
    }

    /// Blocking search; the shell must run it off the UI thread
    /// (Tauri: spawn_blocking; web: worker). Limits override the session
    /// difficulty when given; non-positive time_ms disables the clock.
    pub fn ai_move(&mut self, max_depth: Option<u32>, time_ms: Option<i64>) -> Reply {
        match max_depth {
            Some(d) => match self.session.ai_move_capped(d, time_ms.unwrap_or(-1)) {
                Some(m) => self.reply(true, "", Some(MoveView::from(m))),
                None => self.reply(true, "", None),
            },
            None => match self.session.ai_move() {
                Some(m) => self.reply(true, "", Some(MoveView::from(m))),
                None => self.reply(true, "", None),
            },
        }
    }

    pub fn undo(&mut self) -> Reply {
        match self.session.undo() {
            Some(m) => self.reply(true, "", Some(MoveView::from(m))),
            None => self.reply(true, "", None),
        }
    }
}

impl Default for Host {
    fn default() -> Self {
        Host::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn info_and_initial_contract() {
        let (v, b) = Host::info();
        assert!(!v.is_empty() && !b.is_empty());
        let h = Host::new();
        let st = h.status();
        assert_eq!(st.side, "TOP");
        assert!(!st.terminal);
        assert_eq!(h.board_string().len(), 63);
        assert_eq!(h.board_string().chars().filter(|&c| c != '.').count(), 16);
        assert!(h.board_string().starts_with('N'));
        assert_eq!(h.legal_moves().len(), 24);
        let opts = h.moves_for(2, 0);
        assert!(opts.iter().any(|m| m.encode() == "2,0-3,0:RAT:0:0"));
    }

    #[test]
    fn difficulty_gate() {
        let mut h = Host::new();
        assert!(h.set_difficulty("hard"));
        assert!(!h.set_difficulty("extreme"));
    }

    #[test]
    fn human_flow_and_rejects() {
        let mut h = Host::new();
        assert!(!h.human_move(3, 3, 3, 4).ok); // empty
        assert!(!h.human_move(6, 6, 5, 6).ok); // wrong side
        assert!(!h.human_move(2, 0, 4, 0).ok); // illegal
        let r = h.human_move(2, 0, 3, 0);
        assert!(r.ok);
        assert_eq!(r.mv.expect("move").encode(), "2,0-3,0:RAT:0:0");
        assert_eq!(r.status.side, "BOTTOM");
        assert_eq!(r.board.len(), 63);
        let u = h.undo();
        assert!(u.ok && u.status.side == "TOP");
    }

    #[test]
    fn ai_move_deterministic_capped() {
        let mut a = Host::new();
        let mut b = Host::new();
        let ma = a.ai_move(Some(3), Some(0)).mv.expect("ai");
        let mb = b.ai_move(Some(3), Some(0)).mv.expect("ai");
        assert_eq!(ma.encode(), mb.encode());
    }

    #[test]
    fn new_game_first_side() {
        let mut h = Host::new();
        let st = h.new_game("BOTTOM");
        assert_eq!(st.side, "BOTTOM");
        assert_eq!(h.legal_moves().len(), 24);
    }
}
