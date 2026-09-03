//! Shared Jungle engine core: one rules implementation for both targets.
//!
//! Layout: `movegen` (board, rules, move generation — promoted from the
//! Phase-1 spike, proven byte-identical to the Python oracle on perft(1..5)
//! and all 10,000 golden-corpus positions), `hash` (deterministic Zobrist),
//! `game` (position + clocks + termination, incl. the no-capture draw rule),
//! `eval` (symmetric static evaluation), `search` (bounded iterative
//! deepening), `ffi` (C ABI for harnesses; consumers use `bridge` instead).

pub mod eval;
pub mod ffi;
pub mod game;
pub mod hash;
pub mod movegen;
pub mod search;
