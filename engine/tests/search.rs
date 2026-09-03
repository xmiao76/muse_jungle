//! Search behavior: determinism, tactics, and a full AI-vs-AI smoke game.
use jungle_engine::game::Game;
use jungle_engine::movegen::{Board, Piece, Side, State};
use jungle_engine::search::find_best_move;

fn by_coords(state: &State, fr: i32, fc: i32, tr: i32, tc: i32) -> jungle_engine::movegen::Move {
    jungle_engine::movegen::gen_moves(state)
        .into_iter()
        .find(|m| m.fr == fr && m.fc == fc && m.tr == tr && m.tc == tc)
        .expect("setup move must be legal")
}

#[test]
fn search_deterministic_without_clock() {
    let s = State::new();
    let a = find_best_move(&s, 3, 0).expect("move");
    let b = find_best_move(&s, 3, 0).expect("move");
    assert_eq!(a, b);
}

#[test]
fn search_takes_immediate_den_win() {
    // TOP cat on (7,3) steps into the open BOTTOM den (8,3).
    let mut board = Board { sq: [None; 63] };
    board.set(7, 3, Some((Side::Top, Piece::Cat)));
    board.set(0, 0, Some((Side::Bottom, Piece::Rat)));
    let s = State {
        board,
        side: Side::Top,
    };
    let m = find_best_move(&s, 1, 0).expect("move");
    assert_eq!((m.tr, m.tc), (8, 3));
}

#[test]
fn ai_vs_ai_smoke() {
    let mut g = Game::new();
    let mut plies = 0u32;
    while !g.is_terminal() && plies < 400 {
        let m = find_best_move(&g.state, 2, 0).expect("AI must move");
        g.apply(m);
        plies += 1;
    }
    println!("smoke: {plies} plies, winner={:?} draw={}", g.winner(), g.is_draw());
    assert!(plies > 10, "game ended suspiciously fast");
    if plies < 400 {
        assert!(g.is_terminal());
    }
}

#[test]
fn search_respects_time_budget() {
    // Deep cap with a small clock: must stop at the hard deadline (with
    // headroom for abort latency), never run to depth 64, and still return
    // a legal move from the last completed iteration.
    use std::time::Instant;
    let s = State::new();
    let t0 = Instant::now();
    let m = find_best_move(&s, 64, 150).expect("move");
    let dt = t0.elapsed().as_millis();
    assert!(dt < 150 + 3000, "overran budget badly: {dt}ms");
    assert!(jungle_engine::movegen::gen_moves(&s).contains(&m));
}

#[test]
fn hard_preset_terminates_with_legal_move() {
    // Preset plumbing: full Hard budget on a small clock still returns
    // quickly with a legal move (depth cap 8, 300ms clock here).
    use jungle_engine::search::{search_with_difficulty, Difficulty};
    use std::time::Instant;
    let s = State::new();
    let t0 = Instant::now();
    let m = search_with_difficulty(&s, Difficulty::Hard, Some(300)).expect("move");
    assert!(t0.elapsed().as_millis() < 300 + 3000);
    assert!(jungle_engine::movegen::gen_moves(&s).contains(&m));
}

#[test]
fn setup_helper_reaches_p1() {
    let mut s = State::new();
    let m = by_coords(&s, 2, 0, 3, 0);
    jungle_engine::movegen::apply(&mut s, m);
    assert_eq!(s.side, Side::Bottom);
}
