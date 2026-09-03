//! Deterministic Zobrist hashing for the transposition table.
//!
//! Keys are derived from a splitmix64 stream over (square, side, rank), so
//! they are identical on every run and platform — no RNG state, no seed file.

use crate::movegen::{Board, Side, COLS, ROWS};

fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E3779B97F4A7C15);
    let mut z = x;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    z ^ (z >> 31)
}

fn piece_key(sq: usize, side: Side, rank: u8) -> u64 {
    let side_bit = match side {
        Side::Top => 0u64,
        Side::Bottom => 1u64,
    };
    splitmix64((sq as u64) * 32 + side_bit * 16 + rank as u64)
}

const SIDE_KEY: u64 = 0xD1B5_3C7A_9E2F_41A9;

pub fn hash_position(board: &Board, side: Side) -> u64 {
    let mut h = 0u64;
    for r in 0..ROWS {
        for c in 0..COLS {
            if let Some((s, p)) = board.get(r, c) {
                let sq = (r * COLS + c) as usize;
                h ^= piece_key(sq, s, p.rank() as u8);
            }
        }
    }
    if side == Side::Bottom {
        h ^= SIDE_KEY;
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::movegen::initial_board;

    #[test]
    fn hash_stable_and_side_sensitive() {
        let b = initial_board();
        assert_eq!(hash_position(&b, Side::Top), hash_position(&b, Side::Top));
        assert_ne!(hash_position(&b, Side::Top), hash_position(&b, Side::Bottom));
    }
}
