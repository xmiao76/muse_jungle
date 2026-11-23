//! WIT-snapshot <-> engine adaptation, in host-independent types so it is
//! natively testable. The wasm shim in `lib.rs` converts generated binding
//! types into these. No panics and no `unwrap` on host-supplied data: a
//! trap inside `choose-move` forfeits the game.

use jungle_engine::movegen::{apply, gen_moves_sorted, initial_board, Board, Piece, Side, State};
use jungle_engine::search::{find_best_move_bounded_with_context, Difficulty, SearchContext};

// Identity constants live in crate::identity, the one module every
// surface (info(), menu, release filename, README) reads from.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WireSide {
    Red,
    Blue,
}

impl WireSide {
    pub fn to_engine(self) -> Side {
        match self {
            WireSide::Red => Side::Bottom,
            WireSide::Blue => Side::Top,
        }
    }
    pub fn from_engine(s: Side) -> WireSide {
        match s {
            Side::Bottom => WireSide::Red,
            Side::Top => WireSide::Blue,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            WireSide::Red => "RED",
            WireSide::Blue => "BLUE",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WireLevel {
    Easy,
    Medium,
    Hard,
}

impl WireLevel {
    pub fn to_difficulty(self) -> Difficulty {
        match self {
            WireLevel::Easy => Difficulty::Easy,
            WireLevel::Medium => Difficulty::Medium,
            WireLevel::Hard => Difficulty::Hard,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WirePhase {
    Playing,
    Won,
    Drawn,
    Forfeited,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct WirePiece {
    pub owner: WireSide,
    pub kind: Piece,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct WireMove {
    pub src: u8,
    pub dst: u8,
}

#[derive(Clone, PartialEq, Debug)]
pub struct WireSnapshot {
    pub rev: u32,
    pub board: Vec<Option<WirePiece>>,
    pub first_side: WireSide,
    pub to_play: WireSide,
    pub history: Vec<WireMove>,
    pub no_capture_plies: u32,
    pub status: WirePhase,
    pub winner: Option<WireSide>,
    pub reason: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct WireSettings {
    pub seat: WireSide,
    pub difficulty: WireLevel,
    pub seed: u32,
}

impl Default for WireSettings {
    fn default() -> Self {
        WireSettings {
            seat: WireSide::Red,
            difficulty: WireLevel::Medium,
            seed: 1,
        }
    }
}

/// Convert a snapshot to an engine state, defensively: at most 63 cells
/// are read and missing cells are empty.
pub fn snapshot_to_state(snapshot: &WireSnapshot) -> State {
    let mut board = Board { sq: [None; 63] };
    for (i, cell) in snapshot.board.iter().take(63).enumerate() {
        if let Some(p) = cell {
            board.sq[i] = Some((p.owner.to_engine(), p.kind));
        }
    }
    State::from_board(board, snapshot.to_play.to_engine())
}

/// Derive earlier position hashes by stepping the trailing quiet moves
/// back from the supplied board. Only positions since the last capture can
/// repeat, and each of those moves only relocated one piece, so this
/// recreates them exactly even for a synthetic starting board. Returns
/// None on any inconsistency; search then falls back to the current hash.
fn derive_quiet_tail_hashes(snapshot: &WireSnapshot, state: &State) -> Option<Vec<u64>> {
    if snapshot.history.len() > 4096 {
        return None;
    }
    let reversible = (snapshot.no_capture_plies as usize).min(snapshot.history.len());
    let mut board = state.board.clone();
    let mut side = state.side;
    let mut hashes = vec![state.hash];
    for wire in snapshot.history.iter().rev().take(reversible) {
        if wire.src >= 63 || wire.dst >= 63 {
            return None;
        }
        let (src, dst) = (wire.src as usize, wire.dst as usize);
        let piece = board.sq[dst]?;
        let mover = side.opposite();
        if board.sq[src].is_some() || piece.0 != mover {
            return None;
        }
        board.sq[src] = Some(piece);
        board.sq[dst] = None;
        side = mover;
        let earlier = State::from_board(board.clone(), side);
        // The reversed move must have been legal from the earlier board.
        if !gen_moves_sorted(&earlier)
            .iter()
            .any(|m| m.src_dst() == (wire.src, wire.dst))
        {
            return None;
        }
        hashes.push(earlier.hash);
    }
    hashes.reverse();
    Some(hashes)
}

/// Derive prior position hashes only when the snapshot history exactly
/// replays from the canonical opening to the supplied board/side/quiet
/// counter. Any mismatch falls back to the quiet-tail derivation above,
/// then to just the current hash; search still gets the authoritative
/// quiet counter either way.
pub fn derive_prior_hashes(snapshot: &WireSnapshot, state: &State) -> Vec<u64> {
    let fallback = || {
        derive_quiet_tail_hashes(snapshot, state).unwrap_or_else(|| vec![state.hash])
    };
    if snapshot.history.len() != snapshot.rev as usize || snapshot.history.len() > 4096 {
        return fallback();
    }
    let mut replay = State::from_board(initial_board(), snapshot.first_side.to_engine());
    let mut hashes = vec![replay.hash];
    let mut quiet = 0u32;
    for wire in &snapshot.history {
        if wire.src >= 63 || wire.dst >= 63 {
            return fallback();
        }
        let Some(mv) = gen_moves_sorted(&replay)
            .into_iter()
            .find(|m| m.src_dst() == (wire.src, wire.dst))
        else {
            return fallback();
        };
        let captured = apply(&mut replay, mv);
        quiet = if captured.is_some() { 0 } else { quiet + 1 };
        hashes.push(replay.hash);
    }
    if replay.board.sq != state.board.sq
        || replay.side != state.side
        || quiet != snapshot.no_capture_plies
    {
        return fallback();
    }
    hashes
}

/// Choose an index into the referee's exact legal list. The engine picks a
/// `(src, dst)`; the index is found by scanning that exact list. Any
/// disagreement falls back to the first referee move the engine also
/// considers legal, else index 0. Empty list -> 0.
pub fn choose_index(
    snapshot: &WireSnapshot,
    legal: &[WireMove],
    node_budget: u32,
    settings: &WireSettings,
) -> u32 {
    if legal.is_empty() {
        return 0;
    }
    let state = snapshot_to_state(snapshot);
    let prior_hashes = derive_prior_hashes(snapshot, &state);
    let context = SearchContext::new(snapshot.no_capture_plies, &prior_hashes);
    let best = find_best_move_bounded_with_context(
        &state,
        settings.difficulty.to_difficulty(),
        node_budget,
        settings.seed,
        context,
    );
    if let Some(mv) = best {
        let want = mv.src_dst();
        if let Some(i) = legal.iter().position(|m| (m.src, m.dst) == want) {
            return i as u32;
        }
    }
    // Linear membership table over the 63x63 wire-move space; replaces an
    // O(|legal| * |own|) scan if a hostile host supplies a huge legal list.
    let mut own = [false; 63 * 63];
    for mv in gen_moves_sorted(&state) {
        let (src, dst) = mv.src_dst();
        own[src as usize * 63 + dst as usize] = true;
    }
    if let Some(i) = legal
        .iter()
        .position(|m| m.src < 63 && m.dst < 63 && own[m.src as usize * 63 + m.dst as usize])
    {
        return i as u32;
    }
    0
}
