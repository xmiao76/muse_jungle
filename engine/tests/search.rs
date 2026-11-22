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
    let s = State::from_board(board, Side::Top);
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
fn hard_request_deadline_returns_before_the_request_ceiling() {
    use jungle_engine::search::{
        clock_ms, find_best_move_before_deadline, Difficulty, HARD_REQUEST_BUDGET_MS,
        HARD_RETURN_RESERVE_MS,
    };
    use std::time::Instant;

    assert_eq!(HARD_REQUEST_BUDGET_MS, 1_000);
    assert_eq!(HARD_RETURN_RESERVE_MS, 50);
    assert_eq!(Difficulty::Hard.budget(), (16, 950));

    let s = State::new();
    let t0 = Instant::now();
    let m = find_best_move_before_deadline(&s, 64, clock_ms() + 200).expect("move");
    let dt = t0.elapsed().as_millis();
    assert!(dt < 225, "request deadline overran: {dt}ms");
    assert!(jungle_engine::movegen::gen_moves(&s).contains(&m));

    // Already expired: legal fallback promptly, never a fresh full search.
    let t0 = Instant::now();
    let m = find_best_move_before_deadline(&s, 64, 1).expect("legal fallback");
    assert!(t0.elapsed().as_millis() < 50, "expired deadline was not prompt");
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
fn bounded_search_deterministic_and_legal() {
    use jungle_engine::movegen::{gen_moves, initial_board};
    use jungle_engine::search::{find_best_move_bounded, Difficulty};
    let s = State::from_board(initial_board(), Side::Bottom);
    for _ in 0..5 {
        let a = find_best_move_bounded(&s, Difficulty::Medium, 20_000, 20261120).expect("move");
        let b = find_best_move_bounded(&s, Difficulty::Medium, 20_000, 20261120).expect("move");
        assert_eq!(a, b);
        assert!(gen_moves(&s).contains(&a));
    }
}

#[test]
fn bounded_search_tiny_budgets_still_legal() {
    use jungle_engine::movegen::{gen_moves, initial_board};
    use jungle_engine::search::{find_best_move_bounded, Difficulty};
    let s = State::from_board(initial_board(), Side::Bottom);
    for budget in [0u32, 1, 10, 100, 1_000] {
        let m = find_best_move_bounded(&s, Difficulty::Hard, budget, 99).expect("legal fallback");
        assert!(gen_moves(&s).contains(&m), "budget {budget}");
        // Deterministic fallback at budget 0.
        let m2 = find_best_move_bounded(&s, Difficulty::Hard, budget, 99).expect("move");
        assert_eq!(m, m2);
    }
    // Single-legal-move position is honored.
    let mut board = Board { sq: [None; 63] };
    board.set(7, 3, Some((Side::Top, Piece::Cat))); // on bottom traps? moves exist
    board.set(0, 0, Some((Side::Bottom, Piece::Rat)));
    let one = State::from_board(board, Side::Top);
    let m = find_best_move_bounded(&one, Difficulty::Easy, 0, 1).expect("move");
    assert!(gen_moves(&one).contains(&m));
}

#[test]
fn bounded_search_never_exceeds_node_budget() {
    use jungle_engine::movegen::{gen_moves, initial_board};
    use jungle_engine::search::{find_best_move_bounded_with_info, Difficulty, SearchContext};
    let s = State::from_board(initial_board(), Side::Bottom);
    for budget in [0u32, 1, 5, 10, 100, 1_000, 20_000] {
        let info = find_best_move_bounded_with_info(
            &s,
            Difficulty::Hard,
            budget,
            1234,
            SearchContext::EMPTY,
        );
        assert!(
            info.nodes <= budget as u64,
            "budget {budget}: visited {} nodes",
            info.nodes
        );
        let m = info.best_move.expect("legal fallback");
        assert!(gen_moves(&s).contains(&m), "budget {budget}");
    }
    // Out-of-contract huge budgets are self-capped at the Arena maximum.
    assert_eq!(Difficulty::Hard.node_caps().1, 500_000);
}

#[test]
#[cfg(not(debug_assertions))]
fn bounded_search_deadline_scale() {
    // 20k nodes must be well under a second; 500k (Hard, full budget) under
    // the Arena's 5s move deadline — measured natively (wasm is slower,
    // browser spot-checks are recorded in README).
    use jungle_engine::movegen::initial_board;
    use jungle_engine::search::{find_best_move_bounded, Difficulty};
    use std::time::Instant;
    let s = State::from_board(initial_board(), Side::Bottom);
    let t0 = Instant::now();
    find_best_move_bounded(&s, Difficulty::Hard, 20_000, 5).expect("move");
    let t20k = t0.elapsed().as_millis();
    assert!(t20k < 1000, "20k nodes took {t20k}ms");
    let t0 = Instant::now();
    find_best_move_bounded(&s, Difficulty::Hard, 500_000, 5).expect("move");
    let t500k = t0.elapsed().as_millis();
    println!("bounded timing: 20k={t20k}ms 500k={t500k}ms");
    assert!(t500k < 4500, "500k nodes took {t500k}ms");
}

#[test]
fn setup_helper_reaches_p1() {
    let mut s = State::new();
    let m = by_coords(&s, 2, 0, 3, 0);
    jungle_engine::movegen::apply(&mut s, m);
    assert_eq!(s.side, Side::Bottom);
}

#[test]
fn tt_move_is_ordered_first_even_against_huge_history() {
    use jungle_engine::movegen::{gen_moves_into, MoveList};
    use jungle_engine::order::MovePicker;
    use jungle_engine::tables::HistoryTable;
    // The root's partial-iteration rule assumes the previous best move is
    // searched first; history scores are unbounded, so pump one quiet move
    // far beyond any fixed TT bonus and check the TT move still leads.
    let s = State::new();
    let mut moves = MoveList::new();
    gen_moves_into(&s, &mut moves);
    let tt = moves.as_slice()[0];
    let hot = moves.as_slice()[moves.len() - 1];
    assert_ne!(tt, hot);
    let mut history = HistoryTable::new();
    for _ in 0..1000 {
        history.add(hot, 1_000_000);
    }
    let mut picker = MovePicker::new(&s, moves.clone(), Some(tt), None, &history);
    assert_eq!(picker.next_move(), Some(tt));
    assert_eq!(picker.next_move(), Some(hot));
}

#[test]
fn hostile_search_context_never_overflows() {
    use jungle_engine::search::{
        find_best_move_bounded_with_context, find_best_move_with_context, Difficulty,
        SearchContext,
    };
    // A host may claim any quiet counter and any history; search must still
    // return a legal move (debug builds trap on arithmetic overflow).
    let s = State::new();
    let legal = jungle_engine::movegen::gen_moves(&s);
    let long: Vec<u64> = (0..5000u64).map(|i| i.wrapping_mul(0x9E37_79B9_7F4A_7C15)).collect();
    for quiet in [0, 99, 100, 101, u32::MAX] {
        let ctx = SearchContext::new(quiet, &long);
        let m = find_best_move_with_context(&s, 2, 0, ctx).expect("move");
        assert!(legal.contains(&m));
        let m = find_best_move_bounded_with_context(&s, Difficulty::Hard, 500, 7, ctx).expect("move");
        assert!(legal.contains(&m));
    }
}
