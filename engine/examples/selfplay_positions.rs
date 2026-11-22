//! Self-play position generator for offline evaluation tuning.
//!
//!   cargo run --release --manifest-path engine/Cargo.toml \
//!     --example selfplay_positions -- <out.txt> [games] [nodes] [threads]
//!
//! Plays Hard (node-bounded) self-play games from the paired openings in
//! `tests/golden/openings.txt`, with a few seeded random moves early on for
//! diversity, and writes every quiet position (no capture available, no
//! piece one step from either den) labelled with the final result from
//! Bottom's point of view: `<63-char board> <b|t> <1|0.5|0> <game>`.
//! Output is deterministic for identical arguments (games are written in
//! index order regardless of thread scheduling).

use jungle_engine::game::{Game, Outcome};
use jungle_engine::movegen::{gen_moves, Board, Piece, Side};
use jungle_engine::rng::SplitMix64;
use jungle_engine::search::{find_best_move_bounded_with_context, Difficulty, SearchContext};

const MAX_PLIES: u32 = 400;
const RANDOM_PLIES: u32 = 16;
const RANDOM_ONE_IN: usize = 8;

fn load_openings() -> Vec<Vec<(u8, u8)>> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../tests/golden/openings.txt");
    let text = std::fs::read_to_string(path).expect("read openings");
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .map(|l| {
            l.split_whitespace()
                .map(|mv| {
                    let (a, b) = mv.split_once('-').expect("src-dst");
                    (a.parse().expect("src"), b.parse().expect("dst"))
                })
                .collect()
        })
        .collect()
}

pub fn board_text(board: &Board) -> String {
    board
        .sq
        .iter()
        .map(|sq| match sq {
            None => '.',
            Some((side, kind)) => {
                let ch = match kind {
                    Piece::Rat => 'r',
                    Piece::Cat => 'c',
                    Piece::Dog => 'd',
                    Piece::Wolf => 'w',
                    Piece::Leopard => 'l',
                    Piece::Tiger => 't',
                    Piece::Lion => 'n',
                    Piece::Elephant => 'e',
                };
                if *side == Side::Top {
                    ch.to_ascii_uppercase()
                } else {
                    ch
                }
            }
        })
        .collect()
}

fn next_to_den(board: &Board, side: Side) -> bool {
    let (dr, inner) = match side {
        Side::Top => (8, 7),
        Side::Bottom => (0, 1),
    };
    [(dr, 2), (dr, 4), (inner, 3)]
        .iter()
        .any(|&(r, c)| matches!(board.get(r, c), Some((s, _)) if s == side))
}

fn play_game(index: usize, opening: &[(u8, u8)], nodes: u32) -> Vec<String> {
    let mut game = Game::new_game(Side::Bottom);
    for &(src, dst) in opening {
        let Some(mv) = game.legal_moves().into_iter().find(|m| m.src_dst() == (src, dst)) else {
            return Vec::new();
        };
        game.apply(mv);
    }
    let mut rng = SplitMix64::new(0x5E1F_0000 ^ index as u64);
    let mut recorded: Vec<(String, Side)> = Vec::new();
    let start = game.plies;
    while game.outcome() == Outcome::Playing && game.plies < start + MAX_PLIES {
        let legal = gen_moves(&game.state);
        let quiet = !legal.iter().any(|m| m.cap)
            && !next_to_den(&game.state.board, Side::Top)
            && !next_to_den(&game.state.board, Side::Bottom);
        if quiet && game.plies >= start + 2 {
            recorded.push((board_text(&game.state.board), game.state.side));
        }
        let explore = game.plies < start + RANDOM_PLIES && rng.below(RANDOM_ONE_IN) == 0;
        let mv = if explore {
            legal[rng.below(legal.len())]
        } else {
            let context = SearchContext::new(game.since_capture, game.position_hashes());
            let seed = (index as u32).wrapping_mul(7919).wrapping_add(game.plies);
            match find_best_move_bounded_with_context(&game.state, Difficulty::Hard, nodes, seed, context) {
                Some(m) => m,
                None => break,
            }
        };
        game.apply(mv);
    }
    // Drawn games and games cut off at MAX_PLIES are both labelled 0.5.
    let label = match game.outcome() {
        Outcome::Won(Side::Bottom, _) => "1",
        Outcome::Won(Side::Top, _) => "0",
        _ => "0.5",
    };
    recorded
        .into_iter()
        .map(|(b, side)| {
            let side = if side == Side::Top { 't' } else { 'b' };
            format!("{b} {side} {label} {index}")
        })
        .collect()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = args.first().cloned().unwrap_or_else(|| "target/tune/positions.txt".into());
    let games: usize = args.get(1).and_then(|v| v.parse().ok()).unwrap_or(2000);
    let nodes: u32 = args.get(2).and_then(|v| v.parse().ok()).unwrap_or(4000);
    let threads: usize = args.get(3).and_then(|v| v.parse().ok()).unwrap_or(8).max(1);
    let openings = load_openings();
    assert!(!openings.is_empty(), "no openings");
    let started = std::time::Instant::now();
    let mut per_game: Vec<Vec<String>> = vec![Vec::new(); games];
    std::thread::scope(|scope| {
        let handles: Vec<_> = (0..threads)
            .map(|t| {
                let openings = &openings;
                scope.spawn(move || {
                    (t..games)
                        .step_by(threads)
                        .map(|g| (g, play_game(g, &openings[g % openings.len()], nodes)))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        for h in handles {
            for (g, lines) in h.join().expect("worker") {
                per_game[g] = lines;
            }
        }
    });
    if let Some(dir) = std::path::Path::new(&out).parent() {
        std::fs::create_dir_all(dir).expect("mkdir");
    }
    let mut text = String::new();
    let mut count = 0usize;
    let mut results = [0usize; 3];
    for lines in &per_game {
        if let Some(last) = lines.last() {
            match last.split(' ').nth(2) {
                Some("1") => results[0] += 1,
                Some("0") => results[2] += 1,
                _ => results[1] += 1,
            }
        }
        for l in lines {
            text.push_str(l);
            text.push('\n');
            count += 1;
        }
    }
    std::fs::write(&out, text).expect("write positions");
    println!(
        "games={games} nodes={nodes} positions={count} bottom-wins/draws/top-wins={}/{}/{} secs={:.1}",
        results[0],
        results[1],
        results[2],
        started.elapsed().as_secs_f64()
    );
}
