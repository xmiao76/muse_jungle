//! Native search benchmark over a fixed mix of opening, corpus, sparse
//! tactical and endgame positions.
//!
//!   cargo run --release --manifest-path engine/Cargo.toml \
//!     --example bench_search -- [budget] [repeat-count]
//!
//! Defaults: 20,000 nodes, each position once. Reports SearchInfo nodes so
//! NPS comparisons count exactly the same unit as the Arena budget.

use jungle_engine::movegen::{initial_board, Board, Piece, Side, State};
use jungle_engine::search::{
    find_best_move_bounded_with_info, Difficulty, SearchContext,
};
use std::time::Instant;

fn parse_board(text: &str, side_top: bool) -> State {
    let mut sq = [None; 63];
    for (i, ch) in text.chars().take(63).enumerate() {
        if ch == '.' {
            continue;
        }
        let side = if ch.is_ascii_uppercase() {
            Side::Top
        } else {
            Side::Bottom
        };
        let kind = match ch.to_ascii_uppercase() {
            'R' => Piece::Rat,
            'C' => Piece::Cat,
            'D' => Piece::Dog,
            'W' => Piece::Wolf,
            'L' => Piece::Leopard,
            'T' => Piece::Tiger,
            'N' => Piece::Lion,
            'E' => Piece::Elephant,
            _ => continue,
        };
        sq[i] = Some((side, kind));
    }
    State::from_board(
        Board { sq },
        if side_top { Side::Top } else { Side::Bottom },
    )
}

fn corpus_positions() -> Vec<(String, State)> {
    let path = std::env::var("CORPUS_PATH")
        .unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../tests/golden/corpus.txt").into());
    let text = std::fs::read_to_string(path).expect("read corpus");
    let lines: Vec<&str> = text.lines().filter(|l| !l.starts_with('#')).collect();
    [0usize, 999, 2500, 5000, 7500, 9999]
        .into_iter()
        .filter_map(|index| {
            let line = lines.get(index)?;
            let board = line.split('"').nth(3)?;
            let side_top = line.contains("\"side\":\"TOP\"");
            Some((format!("corpus-{index}"), parse_board(board, side_top)))
        })
        .collect()
}

fn sparse(name: &str, pieces: &[(usize, Side, Piece)], side: Side) -> (String, State) {
    let mut board = Board { sq: [None; 63] };
    for (sq, owner, kind) in pieces {
        board.sq[*sq] = Some((*owner, *kind));
    }
    (name.into(), State::from_board(board, side))
}

fn main() {
    let budget: u32 = std::env::args()
        .nth(1)
        .and_then(|v| v.parse().ok())
        .unwrap_or(20_000);
    let repeats: usize = std::env::args()
        .nth(2)
        .and_then(|v| v.parse().ok())
        .unwrap_or(1);
    let mut positions = vec![
        (
            "opening-red".into(),
            State::from_board(initial_board(), Side::Bottom),
        ),
        (
            "opening-blue".into(),
            State::from_board(initial_board(), Side::Top),
        ),
        sparse(
            "jump-capture",
            &[
                (21, Side::Bottom, Piece::Tiger),
                (24, Side::Top, Piece::Dog),
                (0, Side::Top, Piece::Rat),
                (62, Side::Bottom, Piece::Lion),
            ],
            Side::Bottom,
        ),
        sparse(
            "endgame-race",
            &[
                (10, Side::Bottom, Piece::Tiger),
                (11, Side::Top, Piece::Cat),
                (48, Side::Bottom, Piece::Rat),
                (20, Side::Top, Piece::Elephant),
            ],
            Side::Bottom,
        ),
    ];
    positions.extend(corpus_positions());

    println!("position,budget,nodes,depth,score,ms,nps,move");
    let mut total_nodes = 0u64;
    let mut total_ms = 0f64;
    for _ in 0..repeats {
        for (name, state) in &positions {
            let start = Instant::now();
            let info = find_best_move_bounded_with_info(
                state,
                Difficulty::Hard,
                budget,
                20261121,
                SearchContext::EMPTY,
            );
            let ms = start.elapsed().as_secs_f64() * 1000.0;
            total_nodes += info.nodes;
            total_ms += ms;
            let mv = info
                .best_move
                .map(|m| {
                    let (src, dst) = m.src_dst();
                    format!("{src}-{dst}")
                })
                .unwrap_or_else(|| "none".into());
            println!(
                "{name},{budget},{},{},{},{:.3},{:.0},{mv}",
                info.nodes,
                info.depth_completed,
                info.score,
                ms,
                if ms > 0.0 {
                    info.nodes as f64 / (ms / 1000.0)
                } else {
                    0.0
                }
            );
        }
    }
    println!(
        "TOTAL positions={} repeats={repeats} nodes={total_nodes} ms={total_ms:.1} nps={:.0}",
        positions.len(),
        total_nodes as f64 / (total_ms / 1000.0)
    );
}
