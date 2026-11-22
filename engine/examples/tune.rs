//! Offline Texel tuning of `eval::Params` (linear weights only).
//!
//!   cargo run --release --manifest-path engine/Cargo.toml \
//!     --example tune -- <positions.txt> [passes] [threads] [all|positional]
//!
//! Input lines come from `selfplay_positions`: `<board> <b|t> <result> <game>`
//! with the result from Bottom's view. Loss is the mean squared error
//! between the result and `1 / (1 + 10^(-K * eval / 400))`, eval taken
//! from Bottom's view (the evaluation is exactly antisymmetric). K is
//! fitted once on the default weights, then coordinate descent moves one
//! weight at a time by its step while the training loss improves. Games
//! with `game % 10 == 0` are held out and reported, never trained on.
//! `positional` freezes the material values and tunes only the rest. The
//! weights of the pass with the lowest holdout loss are reported as BEST.
//! A tuned set is only a candidate: it ships after a component A/B.

use jungle_engine::eval::{evaluate_params, Params, DEFAULT_PARAMS};
use jungle_engine::movegen::{Board, Piece, Side};

struct Sample {
    board: Board,
    result: f64,
}

fn parse_board(text: &str) -> Option<Board> {
    if text.len() != 63 {
        return None;
    }
    let mut sq = [None; 63];
    for (i, ch) in text.chars().enumerate() {
        if ch == '.' {
            continue;
        }
        let side = if ch.is_ascii_uppercase() { Side::Top } else { Side::Bottom };
        let kind = match ch.to_ascii_lowercase() {
            'r' => Piece::Rat,
            'c' => Piece::Cat,
            'd' => Piece::Dog,
            'w' => Piece::Wolf,
            'l' => Piece::Leopard,
            't' => Piece::Tiger,
            'n' => Piece::Lion,
            'e' => Piece::Elephant,
            _ => return None,
        };
        sq[i] = Some((side, kind));
    }
    Some(Board { sq })
}

fn load(path: &str) -> (Vec<Sample>, Vec<Sample>) {
    let text = std::fs::read_to_string(path).expect("read positions");
    let mut train = Vec::new();
    let mut hold = Vec::new();
    for line in text.lines() {
        let parts: Vec<&str> = line.split(' ').collect();
        if parts.len() != 4 {
            continue;
        }
        let (Some(board), Ok(result), Ok(game)) =
            (parse_board(parts[0]), parts[2].parse::<f64>(), parts[3].parse::<u64>())
        else {
            continue;
        };
        let sample = Sample { board, result };
        if game % 10 == 0 {
            hold.push(sample);
        } else {
            train.push(sample);
        }
    }
    (train, hold)
}

fn loss(samples: &[Sample], params: &Params, k: f64, threads: usize) -> f64 {
    let chunk = samples.len().div_ceil(threads).max(1);
    let total: f64 = std::thread::scope(|scope| {
        samples
            .chunks(chunk)
            .map(|part| {
                scope.spawn(move || {
                    part.iter()
                        .map(|s| {
                            let e = evaluate_params(&s.board, Side::Bottom, params) as f64;
                            let p = 1.0 / (1.0 + 10f64.powf(-k * e / 400.0));
                            (s.result - p) * (s.result - p)
                        })
                        .sum::<f64>()
                })
            })
            .collect::<Vec<_>>()
            .into_iter()
            .map(|h| h.join().expect("worker"))
            .sum()
    });
    total / samples.len().max(1) as f64
}

fn fit_k(samples: &[Sample], threads: usize) -> f64 {
    // Golden-section search on K in [0.05, 3].
    let (mut a, mut b) = (0.05f64, 3.0f64);
    let g = (5f64.sqrt() - 1.0) / 2.0;
    for _ in 0..40 {
        let c = b - g * (b - a);
        let d = a + g * (b - a);
        if loss(samples, &DEFAULT_PARAMS, c, threads) < loss(samples, &DEFAULT_PARAMS, d, threads) {
            b = d;
        } else {
            a = c;
        }
    }
    (a + b) / 2.0
}

fn step_for(index: usize, value: i32) -> i32 {
    if index < 8 {
        10
    } else {
        (value.abs() / 10).clamp(1, 20)
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let path = args.first().cloned().unwrap_or_else(|| "target/tune/positions.txt".into());
    let passes: usize = args.get(1).and_then(|v| v.parse().ok()).unwrap_or(8);
    let threads: usize = args.get(2).and_then(|v| v.parse().ok()).unwrap_or(8).max(1);
    let first = if args.get(3).map(String::as_str) == Some("positional") { 8 } else { 0 };
    let (train, hold) = load(&path);
    assert!(!train.is_empty(), "no training positions in {path}");
    assert!(!hold.is_empty(), "no holdout positions (games with index % 10 == 0) in {path}");
    let k = fit_k(&train, threads);
    let mut weights = DEFAULT_PARAMS.to_vec();
    let mut params = DEFAULT_PARAMS;
    let mut best = loss(&train, &params, k, threads);
    let mut best_hold = (loss(&hold, &params, k, threads), 0usize, weights.clone());
    println!(
        "train={} holdout={} K={k:.4} start train={best:.6} holdout={:.6}",
        train.len(),
        hold.len(),
        loss(&hold, &params, k, threads)
    );
    for pass in 0..passes {
        let mut improved = false;
        for i in first..weights.len() {
            let step = step_for(i, weights[i]);
            for delta in [step, -step] {
                let mut trial = weights.clone();
                trial[i] += delta;
                if i < 8 && trial[i] < 1 {
                    continue;
                }
                let candidate = Params::from_slice(&trial).expect("length");
                let l = loss(&train, &candidate, k, threads);
                if l < best {
                    best = l;
                    weights = trial;
                    params = candidate;
                    improved = true;
                    break;
                }
            }
        }
        let hold_loss = loss(&hold, &params, k, threads);
        if hold_loss < best_hold.0 {
            best_hold = (hold_loss, pass + 1, weights.clone());
        }
        println!("pass {} train={best:.6} holdout={hold_loss:.6} weights={:?}", pass + 1, weights);
        if !improved {
            break;
        }
    }
    println!("FINAL {:?}", params);
    println!("BEST pass={} holdout={:.6} weights={:?}", best_hold.1, best_hold.0, best_hold.2);
}
