//! Evaluation symmetry: every term is side-relative, so flipping the side
//! to move must negate the score exactly.
use jungle_engine::eval::evaluate;
use jungle_engine::movegen::{Board, Piece, Side};

fn place(board: &mut Board, r: i32, c: i32, s: Side, p: Piece) {
    board.set(r, c, Some((s, p)));
}

fn empty() -> Board {
    Board { sq: [None; 63] }
}

fn positions() -> Vec<Board> {
    let mut out = vec![jungle_engine::movegen::initial_board()];

    // P1: TOP rat 2,0-3,0.
    let mut b = jungle_engine::movegen::initial_board();
    b.set(3, 0, b.get(2, 0));
    b.set(2, 0, None);
    out.push(b);

    // Crafted: traps, river, den threats on both sides.
    let mut b = empty();
    place(&mut b, 8, 2, Side::Top, Piece::Elephant); // TOP on enemy trap
    place(&mut b, 7, 2, Side::Bottom, Piece::Rat);
    place(&mut b, 4, 1, Side::Bottom, Piece::Rat); // river rat
    place(&mut b, 3, 0, Side::Top, Piece::Lion);
    place(&mut b, 5, 6, Side::Bottom, Piece::Tiger);
    place(&mut b, 7, 3, Side::Top, Piece::Cat); // adjacent own... (enemy trap of TOP? (7,3) is BOTTOM trap; TOP cat on it = trapped)
    place(&mut b, 1, 3, Side::Bottom, Piece::Dog); // BOTTOM on TOP trap
    place(&mut b, 6, 3, Side::Top, Piece::Wolf); // two from BOTTOM den
    place(&mut b, 2, 4, Side::Bottom, Piece::Leopard);
    out.push(b);

    out
}

#[test]
fn eval_is_antisymmetric() {
    for (i, b) in positions().iter().enumerate() {
        let a = evaluate(b, Side::Top);
        let c = evaluate(b, Side::Bottom);
        assert_eq!(a, -c, "asymmetry on position {i}: {a} vs {c}");
    }
}

#[test]
fn eval_initial_is_balanced() {
    let b = jungle_engine::movegen::initial_board();
    // Symmetric position must score ~0; mobility differs by side to move only.
    let a = evaluate(&b, Side::Top);
    assert!(a.abs() < 60, "initial eval {a} not near zero");
}

