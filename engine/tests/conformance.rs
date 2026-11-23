//! Portable conformance cases from jungle_prompt.md (desktop-jungle-v2):
//! 23 legality cases, the 6-row adjudication table, and the opening
//! handshake. Red = Side::Bottom, Blue = Side::Top, square = row*7+col.

use jungle_engine::game::{Game, Outcome};
use jungle_engine::movegen::{
    gen_moves, gen_moves_sorted, initial_board, Board, Move, Piece, Side, State,
};

fn piece(name: &str) -> Piece {
    match name {
        "rat" => Piece::Rat,
        "cat" => Piece::Cat,
        "dog" => Piece::Dog,
        "wolf" => Piece::Wolf,
        "leopard" => Piece::Leopard,
        "tiger" => Piece::Tiger,
        "lion" => Piece::Lion,
        "elephant" => Piece::Elephant,
        _ => panic!("bad animal {name}"),
    }
}

fn side(name: &str) -> Side {
    match name {
        "red" => Side::Bottom,
        "blue" => Side::Top,
        _ => panic!("bad side {name}"),
    }
}

/// Sparse position from (square, "side:animal") pairs, Red to move.
fn sparse(pieces: &[(u8, &str)]) -> State {
    let mut board = Board { sq: [None; 63] };
    for (sq, spec) in pieces {
        let (s, a) = spec.split_once(':').unwrap();
        board.sq[*sq as usize] = Some((side(s), piece(a)));
    }
    State::from_board(board, Side::Bottom)
}

fn legal(state: &State, src: u8, dst: u8) -> bool {
    gen_moves(state).iter().any(|m| m.src_dst() == (src, dst))
}

#[test]
fn portable_cases() {
    // [name, board, candidate, expected]
    let cases: &[(&str, &[(u8, &str)], (u8, u8), bool)] = &[
        (
            "lion-short",
            &[(21, "red:lion"), (0, "blue:rat")],
            (21, 24),
            true,
        ),
        (
            "lion-long",
            &[(15, "red:lion"), (0, "blue:rat")],
            (15, 43),
            true,
        ),
        (
            "tiger-short",
            &[(21, "red:tiger"), (0, "blue:rat")],
            (21, 24),
            true,
        ),
        (
            "tiger-long",
            &[(15, "red:tiger"), (0, "blue:rat")],
            (15, 43),
            false,
        ),
        (
            "jump-own-rat",
            &[(15, "red:lion"), (29, "red:rat"), (0, "blue:cat")],
            (15, 43),
            false,
        ),
        (
            "jump-enemy-rat",
            &[(21, "red:tiger"), (23, "blue:rat")],
            (21, 24),
            false,
        ),
        (
            "jump-capture",
            &[(21, "red:tiger"), (24, "blue:dog")],
            (21, 24),
            true,
        ),
        (
            "jump-stronger",
            &[(21, "red:tiger"), (24, "blue:elephant")],
            (21, 24),
            false,
        ),
        (
            "rat-swims",
            &[(21, "red:rat"), (0, "blue:cat")],
            (21, 22),
            true,
        ),
        (
            "cat-cannot-swim",
            &[(21, "red:cat"), (0, "blue:rat")],
            (21, 22),
            false,
        ),
        (
            "water-to-land",
            &[(22, "red:rat"), (21, "blue:elephant")],
            (22, 21),
            false,
        ),
        (
            "land-to-water",
            &[(21, "red:rat"), (22, "blue:rat")],
            (21, 22),
            false,
        ),
        (
            "water-capture",
            &[(22, "red:rat"), (23, "blue:rat")],
            (22, 23),
            true,
        ),
        (
            "rat-elephant",
            &[(42, "red:rat"), (43, "blue:elephant")],
            (42, 43),
            true,
        ),
        (
            "elephant-rat",
            &[(42, "red:elephant"), (43, "blue:rat")],
            (42, 43),
            false,
        ),
        (
            "equal-rank",
            &[(42, "red:dog"), (43, "blue:dog")],
            (42, 43),
            true,
        ),
        (
            "trapped-elephant",
            &[(51, "red:cat"), (52, "blue:elephant")],
            (51, 52),
            true,
        ),
        (
            "trapped-rat",
            &[(51, "red:elephant"), (52, "blue:rat")],
            (51, 52),
            true,
        ),
        (
            "trapped-attacker",
            &[(10, "red:tiger"), (11, "blue:cat")],
            (10, 11),
            false,
        ),
        (
            "leave-trap-empty",
            &[(10, "red:tiger"), (0, "blue:cat")],
            (10, 11),
            true,
        ),
        (
            "own-den",
            &[(58, "red:cat"), (0, "blue:rat")],
            (58, 59),
            false,
        ),
        (
            "enemy-den",
            &[(2, "red:cat"), (0, "blue:rat")],
            (2, 3),
            true,
        ),
        (
            "friendly-occupied",
            &[(42, "red:cat"), (43, "red:elephant"), (0, "blue:rat")],
            (42, 43),
            false,
        ),
    ];
    for (name, board, cand, expected) in cases {
        let state = sparse(board);
        assert_eq!(
            legal(&state, cand.0, cand.1),
            *expected,
            "case {name} failed"
        );
    }
}

#[test]
fn trapped_rat_cannot_take_elephant() {
    // Regression for the canonical-v1 edge: red rat on a blue trap (10)
    // next to an untrapped blue elephant — trapped attacker, must fail.
    // The same rat may take a *trapped* elephant (defender rank 0).
    let trapped = sparse(&[(10, "red:rat"), (11, "blue:elephant")]);
    assert!(!legal(&trapped, 10, 11));
    let def_trapped = sparse(&[(51, "red:rat"), (52, "blue:elephant")]);
    assert!(legal(&def_trapped, 51, 52));
}

fn find_move(state: &State, src: u8, dst: u8) -> Move {
    gen_moves(state)
        .into_iter()
        .find(|m| m.src_dst() == (src, dst))
        .expect("move must be legal")
}

#[test]
fn adjudication_table() {
    // (position, move, quiet before, quiet after, expected outcome)
    let rows: &[(&[(u8, &str)], (u8, u8), u32, u32, Outcome)] = &[
        (
            &[(2, "red:cat"), (0, "blue:rat")],
            (2, 3),
            99,
            100,
            Outcome::Won(Side::Bottom, "den"),
        ),
        (
            &[(42, "red:rat"), (43, "blue:elephant")],
            (42, 43),
            99,
            0,
            Outcome::Won(Side::Bottom, "elimination"),
        ),
        (
            &[(2, "red:dog"), (7, "red:cat"), (0, "blue:rat")],
            (2, 1),
            99,
            100,
            Outcome::Won(Side::Bottom, "immobilization"),
        ),
        (
            &[(42, "red:cat"), (6, "blue:dog")],
            (42, 43),
            98,
            99,
            Outcome::Playing,
        ),
        (
            &[(42, "red:cat"), (6, "blue:dog")],
            (42, 43),
            99,
            100,
            Outcome::Drawn("no-capture"),
        ),
        (
            &[(42, "red:wolf"), (43, "blue:cat"), (6, "blue:dog")],
            (42, 43),
            99,
            0,
            Outcome::Playing,
        ),
    ];
    for (pos, mv, before, after, expected) in rows {
        let mut g = Game::from_state(sparse(pos), *before);
        let m = find_move(&g.state, mv.0, mv.1);
        g.apply(m);
        assert_eq!(g.since_capture, *after, "quiet counter for {mv:?}");
        assert_eq!(g.outcome(), *expected, "outcome for {mv:?}");
        // to-play flips to the opponent even in the terminal snapshot,
        // and exactly one history item was added.
        assert_eq!(g.state.side, Side::Top);
        assert_eq!(g.plies, 1);
        assert_eq!(g.history_moves().len(), 1);
    }
}

#[test]
fn repetition_adjudication_rows() {
    // The brief's multi-ply rows: Red cat 42<->43 against Blue dog 6<->5.
    let seq: [(u8, u8); 8] = [
        (42, 43),
        (6, 5),
        (43, 42),
        (5, 6),
        (42, 43),
        (6, 5),
        (43, 42),
        (5, 6),
    ];
    let pos = &[(42, "red:cat"), (6, "blue:dog")];
    for (quiet_before, quiet_after, plies, expected) in [
        (0, 7, 7, Outcome::Playing),
        (0, 8, 8, Outcome::Drawn("repetition")),
        (92, 100, 8, Outcome::Drawn("repetition")),
    ] {
        let mut g = Game::from_state(sparse(pos), quiet_before);
        for &(src, dst) in &seq[..plies] {
            let m = find_move(&g.state, src, dst);
            g.apply(m);
        }
        assert_eq!(g.since_capture, quiet_after);
        assert_eq!(g.outcome(), expected);
        assert_eq!(g.plies as usize, plies);
        assert_eq!(g.history_moves().len(), plies);
        if plies == 8 {
            assert_eq!(g.state.side, Side::Bottom, "Red to move in the drawn snapshot");
        }
    }
}

#[test]
fn opening_handshake() {
    let red_first = State::from_board(initial_board(), Side::Bottom);
    let red_moves = gen_moves_sorted(&red_first);
    assert_eq!(red_moves.len(), 24);
    assert_eq!(red_moves[0].src_dst(), (42, 35));
    assert_eq!(red_moves[23].src_dst(), (62, 61));

    let blue_first = State::from_board(initial_board(), Side::Top);
    let blue_moves = gen_moves_sorted(&blue_first);
    assert_eq!(blue_moves.len(), 24);
    assert_eq!(blue_moves[0].src_dst(), (0, 1));

    // Send index 0 once: revision-1 position.
    let mut g = Game::new_game(Side::Bottom);
    assert_eq!(g.since_capture, 0);
    assert_eq!(g.plies, 0);
    let m = red_moves[0];
    g.apply(m);
    assert_eq!(g.state.board.sq[42], None);
    assert_eq!(g.state.board.sq[35], Some((Side::Bottom, Piece::Elephant)));
    assert_eq!(g.since_capture, 1);
    assert_eq!(g.state.side, Side::Top);
    assert_eq!(
        g.history_moves()
            .iter()
            .map(|m| m.src_dst())
            .collect::<Vec<_>>(),
        vec![(42, 35)]
    );
    assert_eq!(g.outcome(), Outcome::Playing);
}
