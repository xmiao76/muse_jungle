//! Game layer: undo fidelity, winners, and the no-capture draw rule.
use jungle_engine::game::{Game, DRAW_PLIES};
use jungle_engine::movegen::{Board, Side};

fn encode(board: &Board) -> String {
    let mut out = String::new();
    for r in 0..9 {
        for c in 0..7 {
            match board.get(r, c) {
                None => out.push('.'),
                Some((s, p)) => {
                    let ch = match p {
                        jungle_engine::movegen::Piece::Rat => 'R',
                        jungle_engine::movegen::Piece::Cat => 'C',
                        jungle_engine::movegen::Piece::Dog => 'D',
                        jungle_engine::movegen::Piece::Wolf => 'W',
                        jungle_engine::movegen::Piece::Leopard => 'L',
                        jungle_engine::movegen::Piece::Tiger => 'T',
                        jungle_engine::movegen::Piece::Lion => 'N',
                        jungle_engine::movegen::Piece::Elephant => 'E',
                    };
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

fn apply_uci(g: &mut Game, fr: i32, fc: i32, tr: i32, tc: i32) {
    let m = g
        .legal_moves()
        .into_iter()
        .find(|m| m.fr == fr && m.fc == fc && m.tr == tr && m.tc == tc)
        .expect("test move must be legal");
    g.apply(m);
}

#[test]
fn undo_restores_everything() {
    let mut g = Game::new();
    let before = encode(&g.state.board);
    for (a, b, c, d) in [(2, 0, 3, 0), (6, 6, 5, 6), (3, 0, 4, 0)] {
        apply_uci(&mut g, a, b, c, d);
    }
    assert_eq!(g.plies, 3);
    for _ in 0..3 {
        g.undo();
    }
    assert_eq!(encode(&g.state.board), before);
    assert_eq!(g.state.side, Side::Top);
    assert_eq!(g.plies, 0);
    assert_eq!(g.since_capture, 0);
    assert!(g.undo().is_none());
}

#[test]
fn elimination_and_stalemate_win() {
    // Empty board: side to move has no moves and loses.
    let mut g = Game::new();
    g.state.board = Board { sq: [None; 63] };
    assert!(g.is_terminal());
    assert_eq!(g.winner(), Some(Side::Bottom)); // TOP to move loses
}

#[test]
fn den_entry_wins() {
    let mut g = Game::new();
    g.state.board = Board { sq: [None; 63] };
    g.state.board.set(
        7,
        3,
        Some((Side::Top, jungle_engine::movegen::Piece::Cat)),
    );
    apply_uci(&mut g, 7, 3, 8, 3);
    assert_eq!(g.winner(), Some(Side::Top));
    assert!(g.is_terminal());
}

#[test]
fn hundred_quiet_plies_draw() {
    // One quiet move at 99 spent plies reaches the no-capture horizon
    // (a longer shuffle would draw by repetition first under v2).
    use jungle_engine::movegen::{Piece, State};
    let mut board = Board { sq: [None; 63] };
    board.set(6, 0, Some((Side::Bottom, Piece::Cat)));
    board.set(0, 6, Some((Side::Top, Piece::Dog)));
    let mut g = Game::from_state(State::from_board(board, Side::Bottom), DRAW_PLIES - 1);
    apply_uci(&mut g, 6, 0, 6, 1);
    assert_eq!(g.since_capture, DRAW_PLIES);
    assert_eq!(
        g.outcome(),
        jungle_engine::game::Outcome::Drawn("no-capture")
    );
    assert!(g.is_terminal());
    assert_eq!(g.winner(), None);
    g.undo();
    assert!(!g.is_draw());
}

#[test]
fn third_repetition_draws_and_undo_restores() {
    use jungle_engine::game::Outcome;
    use jungle_engine::movegen::{Piece, State};
    let mut board = Board { sq: [None; 63] };
    board.set(6, 0, Some((Side::Bottom, Piece::Cat))); // red cat @42
    board.set(0, 6, Some((Side::Top, Piece::Dog))); // blue dog @6
    // The brief's repetition sequence: four plies recreate the starting
    // position; the eighth creates it for the third time.
    let seq = [
        (6, 0, 6, 1),
        (0, 6, 0, 5),
        (6, 1, 6, 0),
        (0, 5, 0, 6),
        (6, 0, 6, 1),
        (0, 6, 0, 5),
        (6, 1, 6, 0),
        (0, 5, 0, 6),
    ];
    let mut g = Game::from_state(State::from_board(board.clone(), Side::Bottom), 0);
    for &(a, b, c, d) in &seq[..7] {
        apply_uci(&mut g, a, b, c, d);
    }
    assert_eq!(g.outcome(), Outcome::Playing, "no third occurrence yet");
    apply_uci(&mut g, 0, 5, 0, 6);
    assert_eq!(g.outcome(), Outcome::Drawn("repetition"));
    assert_eq!(g.state.side, Side::Bottom, "to-play flips even when terminal");
    g.undo();
    assert_eq!(g.outcome(), Outcome::Playing);

    // Repetition is checked before the no-capture limit.
    let mut g = Game::from_state(State::from_board(board, Side::Bottom), 92);
    for &(a, b, c, d) in &seq {
        apply_uci(&mut g, a, b, c, d);
    }
    assert_eq!(g.since_capture, DRAW_PLIES);
    assert_eq!(g.outcome(), Outcome::Drawn("repetition"));
}

#[test]
fn water_rat_cannot_capture_land_rat() {
    use jungle_engine::movegen::{gen_moves, Piece, State};
    let mut board = Board { sq: [None; 63] };
    board.set(3, 1, Some((Side::Top, Piece::Rat))); // water
    board.set(3, 0, Some((Side::Bottom, Piece::Rat))); // land
    let s = State::from_board(board, Side::Top);
    let caps: Vec<_> = gen_moves(&s).into_iter().filter(|m| m.cap).collect();
    assert!(caps.is_empty(), "water rat must not capture ashore: {caps:?}");
    // Swimming and coming ashore quietly stay legal.
    let mut quiet: Vec<(i32, i32)> = gen_moves(&s)
        .into_iter()
        .filter(|m| !m.cap)
        .map(|m| (m.tr, m.tc))
        .collect();
    quiet.sort_unstable();
    assert_eq!(quiet, vec![(2, 1), (3, 2), (4, 1)]);
}

#[test]
fn land_rat_cannot_capture_water_rat() {
    use jungle_engine::movegen::{gen_moves, Piece, State};
    let mut board = Board { sq: [None; 63] };
    board.set(3, 0, Some((Side::Bottom, Piece::Rat))); // land
    board.set(3, 1, Some((Side::Top, Piece::Rat))); // water
    let s = State::from_board(board, Side::Bottom);
    let caps: Vec<_> = gen_moves(&s).into_iter().filter(|m| m.cap).collect();
    assert!(caps.is_empty(), "land rat must not take the swimmer: {caps:?}");
}

#[test]
fn water_rat_can_capture_water_rat() {
    use jungle_engine::movegen::{gen_moves, Piece, State};
    let mut board = Board { sq: [None; 63] };
    board.set(3, 1, Some((Side::Top, Piece::Rat))); // water
    board.set(3, 2, Some((Side::Bottom, Piece::Rat))); // water
    let s = State::from_board(board, Side::Top);
    let caps: Vec<_> = gen_moves(&s).into_iter().filter(|m| m.cap).collect();
    assert_eq!(caps.len(), 1);
    assert_eq!((caps[0].tr, caps[0].tc), (3, 2));
}
