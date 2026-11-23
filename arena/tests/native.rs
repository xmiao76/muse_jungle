//! Native tests for the arena adapter + renderer (no wasm needed).

use jungle_arena::adapter::{
    choose_index, derive_prior_hashes, snapshot_to_state, WireLevel, WireMove, WirePhase,
    WirePiece, WireSettings, WireSide, WireSnapshot,
};
use jungle_arena::identity::GITHUB_URL;
use jungle_arena::render::{draw_frame, FRAME_BYTES};
use jungle_engine::movegen::{gen_moves_sorted, initial_board, Piece, Side};
use jungle_engine::rng::SplitMix64;
use jungle_engine::search::{find_best_move_bounded, Difficulty};

fn opening(to_play: WireSide) -> WireSnapshot {
    let b = initial_board();
    let board =
        b.sq.iter()
            .map(|c| {
                c.map(|(s, p)| WirePiece {
                    owner: WireSide::from_engine(s),
                    kind: p,
                })
            })
            .collect();
    WireSnapshot {
        rev: 0,
        board,
        first_side: WireSide::Red,
        to_play,
        history: Vec::new(),
        no_capture_plies: 0,
        status: WirePhase::Playing,
        winner: None,
        reason: String::new(),
    }
}

fn legal_of(snap: &WireSnapshot) -> Vec<WireMove> {
    gen_moves_sorted(&snapshot_to_state(snap))
        .iter()
        .map(|m| {
            let (src, dst) = m.src_dst();
            WireMove { src, dst }
        })
        .collect()
}

fn settings(seed: u32) -> WireSettings {
    WireSettings {
        seat: WireSide::Red,
        difficulty: WireLevel::Medium,
        seed,
    }
}

#[test]
fn github_url_metadata_is_the_public_repository() {
    assert_eq!(GITHUB_URL, "https://github.com/xmiao76/muse_jungle");
}

#[test]
fn quiet_tail_fallback_derives_synthetic_history_hashes() {
    // Sparse board after the brief's seven shuffle plies; rev deliberately
    // disagrees with the history length so full canonical replay cannot
    // validate and the quiet-tail undo derivation must supply the hashes.
    let mut snap = opening(WireSide::Blue);
    snap.board = vec![None; 63];
    snap.board[42] = Some(WirePiece { owner: WireSide::Red, kind: Piece::Cat });
    snap.board[5] = Some(WirePiece { owner: WireSide::Blue, kind: Piece::Dog });
    snap.first_side = WireSide::Red;
    snap.history = [
        (42, 43), (6, 5), (43, 42), (5, 6), (42, 43), (6, 5), (43, 42),
    ]
    .iter()
    .map(|&(src, dst)| WireMove { src, dst })
    .collect();
    snap.no_capture_plies = 7;
    snap.rev = 999;
    let state = snapshot_to_state(&snap);
    let hashes = derive_prior_hashes(&snap, &state);
    assert_eq!(hashes.len(), 8, "starting position plus seven plies");
    assert_eq!(*hashes.last().unwrap(), state.hash);
    // The starting sparse position (cat 42, dog 6, Red to move) is first.
    let mut initial_board = jungle_engine::movegen::Board { sq: [None; 63] };
    initial_board.set(6, 0, Some((jungle_engine::movegen::Side::Bottom, Piece::Cat)));
    initial_board.set(0, 6, Some((jungle_engine::movegen::Side::Top, Piece::Dog)));
    let initial = jungle_engine::movegen::State::from_board(
        initial_board,
        jungle_engine::movegen::Side::Bottom,
    );
    assert_eq!(hashes[0], initial.hash);

    // Garbage history falls back to just the current hash, never panics.
    let mut hostile = snap.clone();
    hostile.history = vec![WireMove { src: 63, dst: 0 }];
    assert_eq!(derive_prior_hashes(&hostile, &state), vec![state.hash]);
}

#[test]
fn frame_contract() {
    let snap = opening(WireSide::Red);
    let a = draw_frame(&snap, false, 1000);
    assert_eq!(a.len(), FRAME_BYTES);
    assert_eq!(a.len(), 1_032_192);
    assert!(a.chunks_exact(4).all(|p| p[3] == 255), "all pixels opaque");
    let b = draw_frame(&snap, false, 1000);
    assert_eq!(a, b, "settled redraw is byte-identical");
    let flipped = draw_frame(&snap, true, 1000);
    assert_ne!(a, flipped, "flipped frame differs");
}

#[test]
fn opening_pixel_probes() {
    let snap = opening(WireSide::Red);
    let f = draw_frame(&snap, false, 1000);
    let px = |sq: usize| {
        let (r, c) = (sq / 7, sq % 7);
        let (x, y) = (c * 64 + 32, r * 64 + 32);
        let i = (y * 448 + x) * 4;
        [f[i], f[i + 1], f[i + 2]]
    };
    // Center of a piece disc is the cream face (offset from glyph center
    // is not guaranteed ink/face, so probe the rim: north point of disc).
    let rim = |sq: usize| {
        let (r, c) = (sq / 7, sq % 7);
        let (x, y) = (c * 64 + 32, r * 64 + 32 - 26);
        let i = (y * 448 + x) * 4;
        [f[i], f[i + 1], f[i + 2]]
    };
    assert_eq!(
        rim(42),
        [194, 59, 50],
        "square 42 holds a red piece (elephant)"
    );
    assert_eq!(rim(0), [37, 99, 196], "square 0 holds a blue piece (lion)");
    // River square 22 center is river-deep; den 3 center is the den gold ring area.
    assert_eq!(px(22), [33, 90, 120]);
    let _ = px(3);
}

#[test]
fn choose_index_matches_bounded_search_opening() {
    let snap = opening(WireSide::Red);
    let legal = legal_of(&snap);
    assert_eq!(legal.len(), 24);
    assert_eq!((legal[0].src, legal[0].dst), (42, 35));
    let idx = choose_index(&snap, &legal, 1_000, &settings(1));
    assert!((idx as usize) < legal.len());
    let state = snapshot_to_state(&snap);
    let best = find_best_move_bounded(&state, Difficulty::Medium, 1_000, 1).expect("move");
    assert_eq!(
        (legal[idx as usize].src, legal[idx as usize].dst),
        best.src_dst()
    );
    // Blue opening too.
    let snap_b = opening(WireSide::Blue);
    let legal_b = legal_of(&snap_b);
    assert_eq!(legal_b.len(), 24);
    assert_eq!((legal_b[0].src, legal_b[0].dst), (0, 1));
    let idx_b = choose_index(&snap_b, &legal_b, 20_000, &settings(7));
    assert!((idx_b as usize) < legal_b.len());
}

#[test]
fn render_does_not_change_choice_and_determinism() {
    let snap = opening(WireSide::Red);
    let legal = legal_of(&snap);
    let first = choose_index(&snap, &legal, 5_000, &settings(42));
    for _ in 0..3 {
        let _ = draw_frame(&snap, false, 1000);
        let _ = draw_frame(&snap, true, 333);
    }
    let second = choose_index(&snap, &legal, 5_000, &settings(42));
    assert_eq!(first, second);
}

#[test]
fn seek_and_progress_frames() {
    let mut snap = opening(WireSide::Blue);
    snap.rev = 1;
    snap.history = vec![WireMove { src: 42, dst: 35 }];
    snap.board[42] = None;
    snap.board[35] = Some(WirePiece {
        owner: WireSide::Red,
        kind: Piece::Elephant,
    });
    snap.no_capture_plies = 1;
    let settled = draw_frame(&snap, false, 1000);
    assert_eq!(settled.len(), FRAME_BYTES);
    let mid = draw_frame(&snap, false, 500);
    assert_ne!(settled, mid, "mid-animation interpolates the elephant");
    // Seeking straight to this revision on a fresh draw is identical.
    assert_eq!(settled, draw_frame(&snap, false, 1000));
    // Jump + capture-ish geometry and a terminal snapshot render fine.
    let mut term = snap.clone();
    term.status = WirePhase::Won;
    term.winner = Some(WireSide::Red);
    term.reason = "den".to_string();
    let tf = draw_frame(&term, true, 1000);
    assert_eq!(tf.len(), FRAME_BYTES);
    assert_ne!(tf, draw_frame(&snap, true, 1000));
}

#[test]
fn fuzz_lite_random_snapshots() {
    // Random sparse snapshots must never panic and must always yield a
    // legal index + a valid frame.
    let mut rng = SplitMix64::new(0xC0FFEE);
    let animals = Piece::all_low_to_high();
    for _ in 0..60 {
        let mut board: Vec<Option<WirePiece>> = vec![None; 63];
        let n = 2 + rng.below(14);
        for _ in 0..n {
            let sq = rng.below(63);
            let owner = if rng.below(2) == 0 {
                WireSide::Red
            } else {
                WireSide::Blue
            };
            board[sq] = Some(WirePiece {
                owner,
                kind: animals[rng.below(8)],
            });
        }
        // Guarantee the side to move has at least one piece sometimes not:
        // both paths are exercised (legal list comes from the engine view).
        let to_play = if rng.below(2) == 0 {
            WireSide::Red
        } else {
            WireSide::Blue
        };
        let snap = WireSnapshot {
            rev: rng.below(50) as u32,
            board,
            first_side: WireSide::Red,
            to_play,
            history: Vec::new(),
            no_capture_plies: 0,
            status: WirePhase::Playing,
            winner: None,
            reason: String::new(),
        };
        let legal = legal_of(&snap);
        let idx = choose_index(&snap, &legal, 2_000, &settings(3));
        if legal.is_empty() {
            assert_eq!(idx, 0);
        } else {
            assert!((idx as usize) < legal.len());
            assert_eq!(snapshot_to_state(&snap).side, to_play.to_engine());
        }
        let f = draw_frame(&snap, rng.below(2) == 0, 1000);
        assert_eq!(f.len(), FRAME_BYTES);
        assert!(f.chunks_exact(4).all(|p| p[3] == 255));
    }
    // Side mapping sanity.
    assert_eq!(Side::Bottom, WireSide::Red.to_engine());
}
