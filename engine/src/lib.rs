//! Shared Jungle engine core: one rules implementation for both targets.
//!
//! Layout: `movegen` (board, rules, move generation — promoted from the
//! Phase-1 spike, proven byte-identical to the Python oracle on perft(1..5)
//! and all 10,000 golden-corpus positions), `hash` (deterministic Zobrist),
//! `game` (position + clocks + termination, incl. the no-capture draw rule),
//! `eval` (symmetric static evaluation), `search` (bounded iterative
//! deepening), `ffi` (C ABI for harnesses; consumers use `bridge` instead).

pub mod distance;
pub mod eval;
// The legacy C ABI is for native/test harnesses and the clocked standalone
// core module. Exclude it from the clock-free Arena component build.
#[cfg(any(not(target_arch = "wasm32"), feature = "host-clock"))]
pub mod ffi;
pub mod game;
pub mod hash;
pub mod movegen;
pub mod order;
pub mod rng;
pub mod search;
pub mod tables;

/// Engine crate version (reported as Arena `engine-version`).
pub const VERSION: &str = match option_env!("CARGO_PKG_VERSION") {
    Some(v) => v,
    None => "0.1.0",
};
/// Canonical rules profile identity (`desktop-jungle-v1`).
pub const RULES_ID: &str = "desktop-jungle-v1";
/// SHA-256 of `rules/desktop-jungle-v1.json` (gated by tools/check_rules_digest.py).
pub const RULES_DIGEST: &str = "a0936f1eee833dd11107ed581dc7c5c2f72f0612d9fc7055c93a1d2fbb0c3d63";
