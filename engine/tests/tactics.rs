//! Tactical suite (v1.1 plan Phase 1): forced den wins, trap and
//! rat/elephant tactics, jump blocks, immobilization, and draw-horizon
//! (100 quiet plies / repetition) behaviour of the search. Positions are
//! synthetic sparse boards; every assertion is about the move the search
//! must find, not about internal scores (except the forced-win check).
use jungle_engine::movegen::{apply, gen_moves, Board, Piece, Side, State};
use jungle_engine::search::{
    find_best_move, find_best_move_bounded_with_info, find_best_move_with_context, Difficulty,
    SearchContext, WIN,
};

fn board_with(pieces: &[(i32, i32, Side, Piece)]) -> Board {
    let mut board = Board { sq: [None; 63] };
    for &(r, c, side, kind) in pieces {
        board.set(r, c, Some((side, kind)));
    }
    board
}

#[test]
fn bottom_takes_immediate_den_win() {
    // Bottom (Red) cat next to the Top den (0,3) steps in and wins.
    let board = board_with(&[
        (1, 3, Side::Bottom, Piece::Cat),
        (8, 6, Side::Top, Piece::Rat),
    ]);
    let s = State::from_board(board, Side::Bottom);
    let m = find_best_move(&s, 2, 0).expect("move");
    assert_eq!((m.tr, m.tc), (0, 3));
}

#[test]
fn den_threat_is_met_by_capturing_the_intruder() {
    // Top wolf sits on Bottom's trap (7,3), one step from Bottom's den.
    // The only saving move is Dog (6,3) capturing it (trapped = rank 0);
    // anything else loses to the den entry next ply.
    let board = board_with(&[
        (7, 3, Side::Top, Piece::Wolf),
        (6, 3, Side::Bottom, Piece::Dog),
        (8, 0, Side::Bottom, Piece::Rat),
        (0, 6, Side::Top, Piece::Cat),
    ]);
    let s = State::from_board(board, Side::Bottom);
    let m = find_best_move(&s, 2, 0).expect("move");
    assert_eq!((m.fr, m.fc, m.tr, m.tc), (6, 3, 7, 3));
    assert!(m.cap);
}

#[test]
fn horizon_den_threat_outweighs_a_free_capture() {
    // Bottom elephant (7,4) guards its trap (7,3). Taking the wolf on (6,4)
    // looks like free material at depth 2, but Top's tiger then steps onto
    // (7,3), out of reach, and walks into the den. Quiescence must not
    // stand pat while an enemy piece is one step from its den.
    let board = board_with(&[
        (6, 3, Side::Top, Piece::Tiger),
        (6, 4, Side::Top, Piece::Wolf),
        (0, 0, Side::Top, Piece::Rat),
        (7, 4, Side::Bottom, Piece::Elephant),
        (8, 6, Side::Bottom, Piece::Rat),
    ]);
    let s = State::from_board(board, Side::Bottom);
    let m = find_best_move(&s, 2, 0).expect("move");
    assert_ne!(
        (m.fr, m.fc, m.tr, m.tc),
        (7, 4, 6, 4),
        "grabbing the wolf abandons the den"
    );
}

#[test]
fn rat_takes_the_elephant() {
    let board = board_with(&[
        (6, 0, Side::Bottom, Piece::Rat),
        (6, 1, Side::Top, Piece::Elephant),
        (0, 0, Side::Top, Piece::Cat),
        (8, 6, Side::Bottom, Piece::Dog),
    ]);
    let s = State::from_board(board, Side::Bottom);
    let m = find_best_move(&s, 2, 0).expect("move");
    assert_eq!((m.tr, m.tc), (6, 1), "rat must take the elephant");
    assert!(m.cap);
}

#[test]
fn elephant_has_no_move_onto_an_untrapped_rat() {
    let board = board_with(&[
        (6, 1, Side::Top, Piece::Elephant),
        (6, 0, Side::Bottom, Piece::Rat),
    ]);
    let s = State::from_board(board, Side::Top);
    assert!(
        gen_moves(&s).iter().all(|m| (m.tr, m.tc) != (6, 0)),
        "elephant may never capture an untrapped rat"
    );
}

#[test]
fn trapped_elephant_is_captured_by_the_rat() {
    // Top elephant on Bottom's trap (7,3) is rank 0: even the rat takes it,
    // and the rat lands on its OWN trap, so it keeps its rank afterwards.
    let board = board_with(&[
        (7, 3, Side::Top, Piece::Elephant),
        (6, 3, Side::Bottom, Piece::Rat),
        (0, 6, Side::Top, Piece::Dog),
        (8, 0, Side::Bottom, Piece::Cat),
    ]);
    let s = State::from_board(board, Side::Bottom);
    let m = find_best_move(&s, 2, 0).expect("move");
    assert_eq!((m.tr, m.tc), (7, 3));
    assert!(m.cap);
}

#[test]
fn tiger_jump_capture_is_found() {
    // Tiger (3,0) leaps the two river squares (3,1)-(3,2) onto the dog.
    let board = board_with(&[
        (3, 0, Side::Bottom, Piece::Tiger),
        (3, 3, Side::Top, Piece::Dog),
        (0, 0, Side::Top, Piece::Cat),
        (8, 6, Side::Bottom, Piece::Rat),
    ]);
    let s = State::from_board(board, Side::Bottom);
    let m = find_best_move(&s, 2, 0).expect("move");
    assert_eq!((m.fr, m.fc, m.tr, m.tc), (3, 0, 3, 3));
    assert!(m.jump && m.cap);
}

#[test]
fn swimming_rat_blocks_the_jump() {
    let board = board_with(&[
        (3, 0, Side::Bottom, Piece::Tiger),
        (3, 1, Side::Top, Piece::Rat), // in the river, on the jump path
        (3, 3, Side::Top, Piece::Dog),
    ]);
    let s = State::from_board(board, Side::Bottom);
    assert!(
        gen_moves(&s)
            .iter()
            .all(|m| !((m.fr, m.fc) == (3, 0) && (m.tr, m.tc) == (3, 3))),
        "any rat on the traversed water blocks the leap"
    );
}

#[test]
fn immobilization_is_a_forced_win() {
    // Dog (1,1)->(1,0) completes the box around Top's rat on (0,0): both
    // neighbours are Bottom dogs it cannot capture, so Top has no move.
    let board = board_with(&[
        (0, 0, Side::Top, Piece::Rat),
        (0, 1, Side::Bottom, Piece::Dog),
        (1, 1, Side::Bottom, Piece::Dog),
    ]);
    let s = State::from_board(board, Side::Bottom);
    let info = find_best_move_bounded_with_info(
        &s,
        Difficulty::Hard,
        20_000,
        7,
        SearchContext::EMPTY,
    );
    let m = info.best_move.expect("move");
    // Two moves win at once: boxing the rat in (immobilization) and the
    // dog capturing it (elimination). The search must take one of them,
    // never a slower win, and score it as a win in one ply.
    let immediate: Vec<(i32, i32, i32, i32)> = vec![(1, 1, 1, 0), (0, 1, 0, 0)];
    assert!(
        immediate.contains(&(m.fr, m.fc, m.tr, m.tc)),
        "expected an immediate win, got {m:?}"
    );
    assert!(info.score >= WIN - 2, "score {} should be a win in one ply", info.score);
}

#[test]
fn winning_side_captures_before_the_quiet_horizon() {
    // 99 quiet plies already spent: any quiet move concedes the draw, so
    // the side that is winning on material must take the hanging cat.
    let board = board_with(&[
        (6, 3, Side::Bottom, Piece::Wolf),
        (6, 4, Side::Top, Piece::Cat),
        (8, 0, Side::Bottom, Piece::Elephant),
        (0, 6, Side::Top, Piece::Rat),
    ]);
    let s = State::from_board(board, Side::Bottom);
    let ctx = SearchContext::new(99, &[]);
    let m = find_best_move_with_context(&s, 2, 0, ctx).expect("move");
    assert!(m.cap, "at 99 quiet plies the winning side must capture, got {m:?}");
    assert_eq!((m.tr, m.tc), (6, 4));
}

#[test]
fn losing_side_steers_into_the_repeated_position() {
    // Bottom is down an elephant and a lion. One wolf step produces a
    // position that has already occurred twice, drawing immediately under
    // v2; every other step keeps the losing evaluation. Search must
    // prefer the third repetition.
    let board = board_with(&[
        (6, 3, Side::Bottom, Piece::Wolf),
        (2, 3, Side::Top, Piece::Elephant),
        (2, 0, Side::Top, Piece::Lion),
    ]);
    let s = State::from_board(board, Side::Bottom);
    let repeat = gen_moves(&s)
        .into_iter()
        .find(|m| (m.tr, m.tc) == (6, 2))
        .expect("wolf can step to (6,2)");
    let mut after = s.clone();
    apply(&mut after, repeat);
    let prior = [after.hash, after.hash, s.hash];
    let ctx = SearchContext::new(40, &prior);
    let m = find_best_move_with_context(&s, 2, 0, ctx).expect("move");
    assert_eq!(
        (m.tr, m.tc),
        (6, 2),
        "the losing side should take the third repetition"
    );
}

#[test]
fn ahead_refuses_and_behind_takes_third_repetition_from_game_history() {
    use jungle_engine::game::Game;
    use jungle_engine::search::find_best_move_bounded_with_context;

    // The brief's shuffle: after seven plies Blue (Top) dog on square 5
    // can step back to 6 and recreate the starting position a third time.
    fn shuffled(extra: (i32, i32, Side)) -> Game {
        let board = board_with(&[
            (6, 0, Side::Bottom, Piece::Cat),
            (0, 6, Side::Top, Piece::Dog),
            (extra.0, extra.1, extra.2, Piece::Elephant),
        ]);
        let mut g = Game::from_state(State::from_board(board, Side::Bottom), 0);
        for (fr, fc, tr, tc) in [
            (6, 0, 6, 1),
            (0, 6, 0, 5),
            (6, 1, 6, 0),
            (0, 5, 0, 6),
            (6, 0, 6, 1),
            (0, 6, 0, 5),
            (6, 1, 6, 0),
        ] {
            let m = gen_moves(&g.state)
                .into_iter()
                .find(|m| (m.fr, m.fc, m.tr, m.tc) == (fr, fc, tr, tc))
                .expect("shuffle move is legal");
            g.apply(m);
        }
        assert_eq!(g.state.side, Side::Top);
        g
    }
    let choose = |g: &Game| {
        let ctx = SearchContext::new(g.since_capture, g.position_hashes());
        find_best_move_bounded_with_context(&g.state, Difficulty::Hard, 20_000, 5, ctx)
            .expect("move")
    };

    // Extra Blue elephant: Blue is ahead and keeps playing.
    let ahead = shuffled((0, 0, Side::Top));
    let m = choose(&ahead);
    assert_ne!((m.fr, m.fc, m.tr, m.tc), (0, 5, 0, 6), "ahead must not draw");

    // Extra Red elephant: Blue is behind and takes the draw.
    let behind = shuffled((8, 6, Side::Bottom));
    let m = choose(&behind);
    assert_eq!((m.fr, m.fc, m.tr, m.tc), (0, 5, 0, 6), "behind takes the draw");
}
