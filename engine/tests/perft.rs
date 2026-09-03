//! Frozen perft counts: pins move generation exhaustively.
//!
//! Depths 1-4 were frozen on the Python oracle (Phase 0); depth 5 was
//! cross-verified by running the oracle once offline (68.5 s):
//! oracle perft(5) = 5,111,620 — exact match. A decided game counts as a leaf.
use jungle_engine::movegen::{perft, State};

const FROZEN: [(u32, u64); 5] = [
    (1, 24),
    (2, 576),
    (3, 12240),
    (4, 260099),
    (5, 5111620),
];

#[test]
fn perft_frozen() {
    let mut s = State::new();
    for (depth, expected) in FROZEN {
        assert_eq!(perft(&mut s, depth), expected, "perft({depth}) changed");
    }
}
