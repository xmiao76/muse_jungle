//! Deterministic Zobrist hashing for the transposition table.
//!
//! Keys are derived from a splitmix64 stream over (square, side, rank), so
//! they are identical on every run and platform — no RNG state, no seed file.

use crate::movegen::{Board, Side, COLS, ROWS};
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

/// Fixed (non-randomized) hasher for search tables. `HashMap`'s default
/// RandomState would need OS randomness, which the Arena component must not
/// touch; this hasher is identical on every instance and platform.
#[derive(Default)]
pub struct FixedHasher(u64);

impl Hasher for FixedHasher {
    fn finish(&self) -> u64 {
        splitmix64(self.0 ^ 0xA076_1D64_78BD_642F)
    }
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 = (self.0 ^ b as u64).wrapping_mul(0x0100_0000_01B3);
            self.0 = self.0.rotate_left(13);
        }
    }
    fn write_u64(&mut self, n: u64) {
        // Keys are already well-mixed Zobrist values: keep them near-identity.
        self.0 = splitmix64(self.0 ^ n);
    }
    fn write_u32(&mut self, n: u32) {
        self.write_u64(n as u64);
    }
    fn write_i32(&mut self, n: i32) {
        self.write_u64(n as u32 as u64);
    }
    fn write_u8(&mut self, n: u8) {
        self.write_u64(n as u64);
    }
}

pub type FixedBuildHasher = BuildHasherDefault<FixedHasher>;
pub type FxHashMap<K, V> = HashMap<K, V, FixedBuildHasher>;

fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E3779B97F4A7C15);
    let mut z = x;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    z ^ (z >> 31)
}

pub(crate) fn piece_key(sq: usize, side: Side, rank: u8) -> u64 {
    let side_bit = match side {
        Side::Top => 0u64,
        Side::Bottom => 1u64,
    };
    splitmix64((sq as u64) * 32 + side_bit * 16 + rank as u64)
}

pub(crate) const SIDE_KEY: u64 = 0xD1B5_3C7A_9E2F_41A9;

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
        assert_ne!(
            hash_position(&b, Side::Top),
            hash_position(&b, Side::Bottom)
        );
    }

    #[test]
    fn incremental_hash_matches_recompute_through_apply_and_undo() {
        use crate::movegen::{apply, gen_moves_sorted, undo, State};
        let mut state = State::from_board(initial_board(), Side::Bottom);
        let mut history = Vec::new();
        for ply in 0..24 {
            assert_eq!(state.hash, hash_position(&state.board, state.side));
            let moves = gen_moves_sorted(&state);
            if moves.is_empty() {
                break;
            }
            let mv = moves[(ply * 7 + 3) % moves.len()];
            let captured = apply(&mut state, mv);
            history.push((mv, captured));
        }
        while let Some((mv, captured)) = history.pop() {
            undo(&mut state, mv, captured);
            assert_eq!(state.hash, hash_position(&state.board, state.side));
        }
        assert_eq!(
            state.hash,
            State::from_board(initial_board(), Side::Bottom).hash
        );
    }
}
