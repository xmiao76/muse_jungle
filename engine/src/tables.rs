//! Fixed-size deterministic search tables.
//!
//! Replaces per-search hash maps for the transposition table, killer moves
//! and history heuristic. Sizes and replacement are deterministic; no OS
//! randomness or unbounded allocator growth enters the search.

use crate::movegen::Move;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TTEntry {
    pub key: u64,
    pub depth: u32,
    pub value: i32,
    pub flag: u8, // 0 exact, 1 lower, 2 upper
    pub best: Option<Move>,
}

pub struct TranspositionTable {
    entries: Vec<Option<TTEntry>>,
    mask: usize,
}

impl TranspositionTable {
    pub fn new_for_budget(node_limit: Option<u64>) -> Self {
        let desired = match node_limit {
            Some(limit) => (limit.saturating_mul(2)).clamp(1024, 262_144) as usize,
            None => 65_536,
        };
        let size = desired.next_power_of_two();
        Self {
            entries: vec![None; size],
            mask: size - 1,
        }
    }

    fn index(&self, key: u64) -> usize {
        (key as usize) & self.mask
    }

    pub fn probe(&self, key: u64) -> Option<TTEntry> {
        match self.entries[self.index(key)] {
            Some(entry) if entry.key == key => Some(entry),
            _ => None,
        }
    }

    pub fn store(&mut self, key: u64, depth: u32, value: i32, flag: u8, best: Option<Move>) {
        let index = self.index(key);
        let replace = match self.entries[index] {
            None => true,
            Some(old) => old.key != key || depth >= old.depth,
        };
        if replace {
            self.entries[index] = Some(TTEntry {
                key,
                depth,
                value,
                flag,
                best,
            });
        }
    }
}

const HISTORY_SIZE: usize = 63 * 63 * 9;

/// Flat history heuristic indexed by from/to/rank. Values saturate rather
/// than growing without bound in a hash map entry.
pub struct HistoryTable {
    values: Box<[i32; HISTORY_SIZE]>,
}

impl HistoryTable {
    pub fn new() -> Self {
        Self {
            values: Box::new([0; HISTORY_SIZE]),
        }
    }

    fn index(m: Move) -> usize {
        let from = (m.fr * 7 + m.fc) as usize;
        let to = (m.tr * 7 + m.tc) as usize;
        ((from * 63) + to) * 9 + m.pt.rank() as usize
    }

    pub fn get(&self, m: Move) -> i32 {
        self.values[Self::index(m)]
    }

    pub fn add(&mut self, m: Move, bonus: i32) {
        let index = Self::index(m);
        self.values[index] = self.values[index].saturating_add(bonus);
    }
}

impl Default for HistoryTable {
    fn default() -> Self {
        Self::new()
    }
}

const MAX_KILLER_PLY: usize = 256;

pub struct KillerTable {
    moves: [Option<Move>; MAX_KILLER_PLY],
}

impl KillerTable {
    pub fn new() -> Self {
        Self {
            moves: [None; MAX_KILLER_PLY],
        }
    }

    pub fn get(&self, ply: u32) -> Option<Move> {
        self.moves.get(ply as usize).copied().flatten()
    }

    pub fn insert(&mut self, ply: u32, mv: Move) {
        if let Some(slot) = self.moves.get_mut(ply as usize) {
            *slot = Some(mv);
        }
    }
}

impl Default for KillerTable {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::movegen::{Piece, Side};

    fn mv(fr: i32, fc: i32, tr: i32, tc: i32) -> Move {
        Move {
            fr,
            fc,
            tr,
            tc,
            pt: Piece::Rat,
            side: Side::Bottom,
            cap: false,
            jump: false,
        }
    }

    #[test]
    fn tt_replacement_and_key_verification() {
        let mut tt = TranspositionTable::new_for_budget(Some(10));
        tt.store(42, 3, 10, 0, Some(mv(6, 6, 5, 6)));
        assert_eq!(tt.probe(42).map(|e| e.value), Some(10));
        tt.store(42, 2, 99, 0, None);
        assert_eq!(tt.probe(42).map(|e| e.value), Some(10), "shallower same-key entry must not replace");
        assert_eq!(tt.probe(43), None);
    }

    #[test]
    fn history_and_killers_are_bounded() {
        let mut history = HistoryTable::new();
        let m = mv(6, 6, 5, 6);
        history.add(m, 9);
        history.add(m, 16);
        assert_eq!(history.get(m), 25);
        let mut killers = KillerTable::new();
        killers.insert(9999, m);
        assert_eq!(killers.get(9999), None);
    }
}
