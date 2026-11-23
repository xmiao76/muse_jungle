//! Bridge contract: the exact behaviors both consumers rely on.
//! Consumers (desktop, web) assert against the same encodings; any change
//! here must change them too ("change both, or neither").
use jungle_bridge::{Reject, Session};
use jungle_engine::game::Game;
use jungle_engine::movegen::{Board, Piece, Side};
use jungle_engine::search::Difficulty;

#[test]
fn initial_position_contract() {
    let s = Session::new();
    let st = s.status();
    assert_eq!(st.side, Side::Top);
    assert!(!st.terminal);
    assert_eq!(st.plies, 0);
    assert!(st.captured.is_empty());
    // perft(1) == 24 legal moves for the side to move.
    assert_eq!(s.legal_moves().len(), 24);
    // Stable encoding sample shared with consumers.
    let first = s.moves_for(2, 0);
    assert!(first.iter().any(|m| m.encode() == "2,0-1,0:RAT:0:0"));
    assert!(first.iter().any(|m| m.encode() == "2,0-3,0:RAT:0:0"));
}

#[test]
fn human_move_flow_and_rejects() {
    let mut s = Session::new();
    // Empty square.
    assert_eq!(s.human_move(3, 3, 3, 4), Err(Reject::EmptySquare));
    // Opponent's piece on our turn.
    assert_eq!(s.human_move(6, 6, 5, 6), Err(Reject::WrongSide));
    // Own piece, illegal destination.
    assert_eq!(s.human_move(2, 0, 4, 0), Err(Reject::IllegalMove));
    // State untouched by rejects.
    assert_eq!(s.status().plies, 0);
    assert_eq!(s.status().side, Side::Top);
    // Legal move applies and flips the side.
    let a = s.human_move(2, 0, 3, 0).expect("legal");
    assert_eq!(a.mv.encode(), "2,0-3,0:RAT:0:0");
    assert!(!a.terminal);
    assert_eq!(s.status().side, Side::Bottom);
    assert_eq!(s.status().plies, 1);
    // Undo restores.
    let u = s.undo().expect("undo");
    assert_eq!(u.encode(), "2,0-3,0:RAT:0:0");
    assert_eq!(s.status().side, Side::Top);
    assert_eq!(s.status().plies, 0);
    assert!(s.undo().is_none());
}

#[test]
fn capture_is_recorded() {
    // TOP lion takes BOTTOM rat on open land.
    let mut g = Game::new();
    g.state.board = Board { sq: [None; 63] };
    g.state.board.set(4, 2, Some((Side::Top, Piece::Lion)));
    g.state.board.set(4, 3, Some((Side::Bottom, Piece::Rat)));
    g.state.board.set(0, 0, Some((Side::Bottom, Piece::Elephant)));
    let mut s = Session::from_game(g, Difficulty::Medium);
    let a = s.human_move(4, 2, 4, 3).expect("capture");
    assert!(a.mv.capture);
    assert_eq!(s.status().captured, vec![(Side::Bottom, Piece::Rat)]);
    s.undo();
    assert!(s.status().captured.is_empty());
}

#[test]
fn ai_move_deterministic_capped() {
    let mut a = Session::new();
    let mut b = Session::new();
    let ma = a.ai_move_capped(3, 0).expect("ai");
    let mb = b.ai_move_capped(3, 0).expect("ai");
    assert_eq!(ma.encode(), mb.encode());
    assert_eq!(a.status().plies, 1);
}

#[test]
fn ai_move_before_deadline_applies_one_legal_ply() {
    use jungle_engine::search::clock_ms;
    let mut s = Session::new();
    s.set_difficulty(Difficulty::Hard);
    assert!(s.ai_move_before_deadline(clock_ms() + 200).is_some());
    assert_eq!(s.status().plies, 1);

    let mut expired = Session::new();
    expired.set_difficulty(Difficulty::Hard);
    assert!(expired.ai_move_before_deadline(1).is_some());
    assert_eq!(expired.status().plies, 1);
    assert_eq!(expired.status().result_reason, "");
}

#[test]
fn status_reports_repetition_reason() {
    use jungle_engine::game::Game;
    use jungle_engine::movegen::{Board, Piece, State};
    let mut board = Board { sq: [None; 63] };
    board.set(6, 0, Some((Side::Bottom, Piece::Cat)));
    board.set(0, 6, Some((Side::Top, Piece::Dog)));
    let mut s = Session::from_game(
        Game::from_state(State::from_board(board, Side::Bottom), 0),
        Difficulty::Medium,
    );
    // Human-move both sides through the brief's eight-ply shuffle.
    for (fr, fc, tr, tc) in [
        (6, 0, 6, 1),
        (0, 6, 0, 5),
        (6, 1, 6, 0),
        (0, 5, 0, 6),
        (6, 0, 6, 1),
        (0, 6, 0, 5),
        (6, 1, 6, 0),
        (0, 5, 0, 6),
    ] {
        s.human_move(fr, fc, tr, tc).expect("shuffle move");
    }
    let st = s.status();
    assert!(st.terminal && st.draw);
    assert_eq!(st.result_reason, "repetition");
}

#[test]
fn first_side_and_difficulty() {
    let mut s = Session::new();
    s.new_game(Side::Bottom);
    assert_eq!(s.status().side, Side::Bottom);
    assert_eq!(s.legal_moves().len(), 24);
    s.set_difficulty(Difficulty::Hard);
    assert!(s.ai_move_capped(1, 0).is_some());
}

#[test]
fn ai_vs_ai_reaches_coherent_status() {
    let mut s = Session::new();
    let mut n = 0u32;
    while !s.status().terminal && n < 400 {
        assert!(s.ai_move_capped(2, 0).is_some(), "AI stalled at ply {n}");
        n += 1;
    }
    let st = s.status();
    assert_eq!(st.plies, n);
    // Every one of the 16 initial pieces is either on the board or captured.
    let mut seen = std::collections::HashMap::new();
    for row in s.board_snapshot() {
        for sq in row {
            if let Some(p) = sq {
                *seen.entry(p).or_insert(0u32) += 1;
            }
        }
    }
    for p in &st.captured {
        *seen.entry(*p).or_insert(0u32) += 1;
    }
    assert_eq!(seen.values().sum::<u32>(), 16);
    assert!(seen.values().all(|&v| v == 1), "piece duplicated/lost: {seen:?}");
    println!("ai-vs-ai: {n} plies terminal={} winner={:?} draw={} captured={}",
        st.terminal, st.winner, st.draw, st.captured.len());
    if n < 400 {
        assert!(st.terminal);
    }
}
