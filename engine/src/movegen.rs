//! Minimal Jungle movegen port for the Phase-1 language spike.
//! Faithful to docs/RULES.md and jungle/engine (mailbox board, same logic).
//! Throwaway location; promoted into engine/ only if Rust wins the spike.

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Side {
    Top,
    Bottom,
}

impl Side {
    pub fn opposite(self) -> Side {
        match self {
            Side::Top => Side::Bottom,
            Side::Bottom => Side::Top,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum Piece {
    Rat = 1,
    Cat = 2,
    Dog = 3,
    Wolf = 4,
    Leopard = 5,
    Tiger = 6,
    Lion = 7,
    Elephant = 8,
}

impl Piece {
    pub fn from_rank(rank: u8) -> Option<Piece> {
        match rank {
            1 => Some(Piece::Rat),
            2 => Some(Piece::Cat),
            3 => Some(Piece::Dog),
            4 => Some(Piece::Wolf),
            5 => Some(Piece::Leopard),
            6 => Some(Piece::Tiger),
            7 => Some(Piece::Lion),
            8 => Some(Piece::Elephant),
            _ => None,
        }
    }
    pub fn all_low_to_high() -> [Piece; 8] {
        [
            Piece::Rat,
            Piece::Cat,
            Piece::Dog,
            Piece::Wolf,
            Piece::Leopard,
            Piece::Tiger,
            Piece::Lion,
            Piece::Elephant,
        ]
    }
    pub fn rank(self) -> i32 {
        self as i32
    }
    pub fn name(self) -> &'static str {
        match self {
            Piece::Rat => "RAT",
            Piece::Cat => "CAT",
            Piece::Dog => "DOG",
            Piece::Wolf => "WOLF",
            Piece::Leopard => "LEOPARD",
            Piece::Tiger => "TIGER",
            Piece::Lion => "LION",
            Piece::Elephant => "ELEPHANT",
        }
    }
}

pub const ROWS: i32 = 9;
pub const COLS: i32 = 7;

pub fn is_river(r: i32, c: i32) -> bool {
    (3..=5).contains(&r) && matches!(c, 1 | 2 | 4 | 5)
}

pub fn is_den(r: i32, c: i32) -> bool {
    (r == 0 || r == 8) && c == 3
}

pub fn den_owner(r: i32, c: i32) -> Option<Side> {
    if r == 0 && c == 3 {
        Some(Side::Top)
    } else if r == 8 && c == 3 {
        Some(Side::Bottom)
    } else {
        None
    }
}

pub fn is_trap(r: i32, c: i32) -> bool {
    trap_owner(r, c).is_some()
}

pub fn trap_owner(r: i32, c: i32) -> Option<Side> {
    match (r, c) {
        (0, 2) | (0, 4) | (1, 3) => Some(Side::Top),
        (8, 2) | (8, 4) | (7, 3) => Some(Side::Bottom),
        _ => None,
    }
}

pub type Square = Option<(Side, Piece)>;

#[derive(Clone)]
pub struct Board {
    pub sq: [Square; 63],
}

impl Board {
    pub fn get(&self, r: i32, c: i32) -> Square {
        self.sq[(r * COLS + c) as usize]
    }
    pub fn set(&mut self, r: i32, c: i32, v: Square) {
        self.sq[(r * COLS + c) as usize] = v;
    }
}

/// Exact copy of jungle/engine/board.py INITIAL_POSITIONS.
pub fn initial_board() -> Board {
    let mut b = Board { sq: [None; 63] };
    let put = |b: &mut Board, r: i32, c: i32, s: Side, p: Piece| b.set(r, c, Some((s, p)));
    put(&mut b, 0, 0, Side::Top, Piece::Lion);
    put(&mut b, 0, 6, Side::Top, Piece::Tiger);
    put(&mut b, 1, 1, Side::Top, Piece::Dog);
    put(&mut b, 1, 5, Side::Top, Piece::Cat);
    put(&mut b, 2, 0, Side::Top, Piece::Rat);
    put(&mut b, 2, 2, Side::Top, Piece::Leopard);
    put(&mut b, 2, 4, Side::Top, Piece::Wolf);
    put(&mut b, 2, 6, Side::Top, Piece::Elephant);
    put(&mut b, 8, 6, Side::Bottom, Piece::Lion);
    put(&mut b, 8, 0, Side::Bottom, Piece::Tiger);
    put(&mut b, 7, 5, Side::Bottom, Piece::Dog);
    put(&mut b, 7, 1, Side::Bottom, Piece::Cat);
    put(&mut b, 6, 6, Side::Bottom, Piece::Rat);
    put(&mut b, 6, 4, Side::Bottom, Piece::Leopard);
    put(&mut b, 6, 2, Side::Bottom, Piece::Wolf);
    put(&mut b, 6, 0, Side::Bottom, Piece::Elephant);
    b
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Move {
    pub fr: i32,
    pub fc: i32,
    pub tr: i32,
    pub tc: i32,
    pub pt: Piece,
    pub side: Side,
    pub cap: bool,
    pub jump: bool,
}

/// Wire square index: `row * 7 + col`, origin top-left (0..=62).
pub fn square_index(r: i32, c: i32) -> u8 {
    (r * COLS + c) as u8
}

impl Move {
    /// `(src, dst)` in wire square numbering.
    pub fn src_dst(self) -> (u8, u8) {
        (square_index(self.fr, self.fc), square_index(self.tr, self.tc))
    }
    pub fn encode(self) -> String {
        format!(
            "{},{}-{},{}:{}:{}:{}",
            self.fr,
            self.fc,
            self.tr,
            self.tc,
            self.pt.name(),
            self.cap as u8,
            self.jump as u8
        )
    }
}

#[derive(Clone)]
pub struct State {
    pub board: Board,
    pub side: Side,
    /// Incremental Zobrist hash, identical to
    /// `crate::hash::hash_position(&board, side)` when maintained through
    /// `from_board`, `set_side`, `apply`, and `undo`.
    pub hash: u64,
}

/// Upper bound used by the allocation-free move buffer. A side has at most
/// eight pieces; each has at most four steps plus lion/tiger jump targets,
/// so 64 is comfortably above any legal Jungle move count. Corpus and fuzz
/// tests pin this bound.
pub const MAX_MOVES: usize = 64;

const DUMMY_MOVE: Move = Move {
    fr: 0,
    fc: 0,
    tr: 0,
    tc: 0,
    pt: Piece::Rat,
    side: Side::Top,
    cap: false,
    jump: false,
};

/// Fixed-capacity move list for search hot paths. `gen_moves` remains the
/// allocating compatibility API and delegates to the same generator.
#[derive(Clone)]
pub struct MoveList {
    moves: [Move; MAX_MOVES],
    len: usize,
}

impl MoveList {
    pub fn new() -> Self {
        Self {
            moves: [DUMMY_MOVE; MAX_MOVES],
            len: 0,
        }
    }

    pub fn clear(&mut self) {
        self.len = 0;
    }

    pub fn push(&mut self, mv: Move) {
        debug_assert!(self.len < MAX_MOVES, "legal move count exceeds MAX_MOVES");
        if self.len < MAX_MOVES {
            self.moves[self.len] = mv;
            self.len += 1;
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn as_slice(&self) -> &[Move] {
        &self.moves[..self.len]
    }

    pub fn as_mut_slice(&mut self) -> &mut [Move] {
        &mut self.moves[..self.len]
    }

    pub fn truncate(&mut self, len: usize) {
        self.len = self.len.min(len);
    }
}

impl Default for MoveList {
    fn default() -> Self {
        Self::new()
    }
}

impl State {
    pub fn new() -> State {
        Self::from_board(initial_board(), Side::Top)
    }

    pub fn from_board(board: Board, side: Side) -> State {
        let hash = crate::hash::hash_position(&board, side);
        State { board, side, hash }
    }

    pub fn set_side(&mut self, side: Side) {
        if self.side != side {
            self.hash ^= crate::hash::SIDE_KEY;
            self.side = side;
        }
    }

    pub fn recompute_hash(&mut self) {
        self.hash = crate::hash::hash_position(&self.board, self.side);
    }
}

fn effective_rank(_board: &Board, r: i32, c: i32, side: Side, pt: Piece) -> i32 {
    if is_trap(r, c) {
        if let Some(owner) = trap_owner(r, c) {
            if owner != side {
                return 0;
            }
        }
    }
    pt.rank()
}

fn can_capture_full(board: &Board, fr: i32, fc: i32, tr: i32, tc: i32) -> bool {
    let (att_side, att_pt) = match board.get(fr, fc) {
        Some(p) => p,
        None => return false,
    };
    let (def_side, def_pt) = match board.get(tr, tc) {
        Some(p) => p,
        None => return false,
    };
    if att_side == def_side {
        return false;
    }
    let def_rank = effective_rank(board, tr, tc, def_side, def_pt);
    let att_rank_eff = effective_rank(board, fr, fc, att_side, att_pt);
    if att_pt == Piece::Elephant && def_pt == Piece::Rat {
        return def_rank == 0;
    }
    if att_pt == Piece::Rat && def_pt == Piece::Elephant {
        if is_river(fr, fc) {
            return false;
        }
        // Canonical v1: only an *untrapped* rat takes an elephant. A trapped
        // elephant (effective rank 0) is capturable by any attacker.
        return def_rank == 0 || att_rank_eff > 0;
    }
    if def_pt == Piece::Rat && is_river(tr, tc) {
        if att_pt != Piece::Rat {
            return false;
        }
        if !is_river(fr, fc) {
            return false;
        }
        return true;
    }
    if att_pt == Piece::Rat && is_river(fr, fc) {
        // A swimming rat can only take the enemy swimming rat (handled
        // above); it cannot capture anything ashore and must come out of
        // the water first.
        return false;
    }
    att_rank_eff >= def_rank
}

fn jump_blocked(board: &Board, fr: i32, fc: i32, tr: i32, tc: i32) -> bool {
    if fr == tr {
        let (c1, c2) = if fc < tc { (fc, tc) } else { (tc, fc) };
        for c in (c1 + 1)..c2 {
            if is_river(fr, c) {
                if let Some((_, Piece::Rat)) = board.get(fr, c) {
                    return true;
                }
            }
        }
    } else if fc == tc {
        let (r1, r2) = if fr < tr { (fr, tr) } else { (tr, fr) };
        for r in (r1 + 1)..r2 {
            if is_river(r, fc) {
                if let Some((_, Piece::Rat)) = board.get(r, fc) {
                    return true;
                }
            }
        }
    }
    false
}

const DIRS: [(i32, i32); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

fn own_den(side: Side, r: i32, c: i32) -> bool {
    is_den(r, c) && den_owner(r, c) == Some(side)
}

/// Port of rules.generate_moves, same scan order (r, c, DIRS, then jumps).
pub fn gen_moves(state: &State) -> Vec<Move> {
    let mut moves = MoveList::new();
    gen_moves_into(state, &mut moves);
    moves.as_slice().to_vec()
}

/// Allocation-free form of `gen_moves`, with identical scan order/results.
pub fn gen_moves_into(state: &State, moves: &mut MoveList) {
    generate_into(&state.board, state.side, moves);
}

/// Count legal moves for a board/side without allocating or hashing a State.
pub fn mobility_count(board: &Board, side: Side) -> usize {
    let mut moves = MoveList::new();
    generate_into(board, side, &mut moves);
    moves.len()
}

fn generate_into(board: &Board, side: Side, moves: &mut MoveList) {
    moves.clear();
    for r in 0..ROWS {
        for c in 0..COLS {
            let (_, pt) = match board.get(r, c) {
                Some(p) if p.0 == side => p,
                _ => continue,
            };
            for (dr, dc) in DIRS {
                let (nr, nc) = (r + dr, c + dc);
                if nr < 0 || nr >= ROWS || nc < 0 || nc >= COLS {
                    continue;
                }
                if own_den(side, nr, nc) {
                    continue;
                }
                if is_river(nr, nc) && pt != Piece::Rat {
                    continue;
                }
                match board.get(nr, nc) {
                    None => moves.push(Move {
                        fr: r,
                        fc: c,
                        tr: nr,
                        tc: nc,
                        pt,
                        side,
                        cap: false,
                        jump: false,
                    }),
                    Some((ds, _)) if ds == side => continue,
                    Some(_) => {
                        if can_capture_full(board, r, c, nr, nc) {
                            moves.push(Move {
                                fr: r,
                                fc: c,
                                tr: nr,
                                tc: nc,
                                pt,
                                side,
                                cap: true,
                                jump: false,
                            });
                        }
                    }
                }
            }
            if pt == Piece::Lion || pt == Piece::Tiger {
                for dc in [3, -3] {
                    let (nr, nc) = (r, c + dc);
                    if nr < 0 || nr >= ROWS || nc < 0 || nc >= COLS {
                        continue;
                    }
                    if is_river(r, c) || is_river(nr, nc) {
                        continue;
                    }
                    if !(3..=5).contains(&r) {
                        continue;
                    }
                    let (c1, c2) = if c < nc { (c, nc) } else { (nc, c) };
                    let mut ok = false;
                    for cc in (c1 + 1)..c2 {
                        if is_river(r, cc) {
                            ok = true;
                        } else {
                            ok = false;
                            break;
                        }
                    }
                    if !ok {
                        continue;
                    }
                    if own_den(side, nr, nc) {
                        continue;
                    }
                    if jump_blocked(board, r, c, nr, nc) {
                        continue;
                    }
                    match board.get(nr, nc) {
                        None => moves.push(Move {
                            fr: r,
                            fc: c,
                            tr: nr,
                            tc: nc,
                            pt,
                            side,
                            cap: false,
                            jump: true,
                        }),
                        Some((ds, _)) if ds == side => continue,
                        Some(_) => {
                            if can_capture_full(board, r, c, nr, nc) {
                                moves.push(Move {
                                    fr: r,
                                    fc: c,
                                    tr: nr,
                                    tc: nc,
                                    pt,
                                    side,
                                    cap: true,
                                    jump: true,
                                });
                            }
                        }
                    }
                }
                if pt == Piece::Lion {
                    for dr in [4, -4] {
                        let (nr, nc) = (r + dr, c);
                        if nr < 0 || nr >= ROWS || nc < 0 || nc >= COLS {
                            continue;
                        }
                        if is_river(r, c) || is_river(nr, nc) {
                            continue;
                        }
                        if !matches!(c, 1 | 2 | 4 | 5) {
                            continue;
                        }
                        let (r1, r2) = if r < nr { (r, nr) } else { (nr, r) };
                        if r2 - r1 != 4 {
                            continue;
                        }
                        let mut ok = true;
                        for rr in (r1 + 1)..r2 {
                            if !is_river(rr, c) {
                                ok = false;
                                break;
                            }
                        }
                        if !ok {
                            continue;
                        }
                        if own_den(side, nr, nc) {
                            continue;
                        }
                        if jump_blocked(board, r, c, nr, nc) {
                            continue;
                        }
                        match board.get(nr, nc) {
                            None => moves.push(Move {
                                fr: r,
                                fc: c,
                                tr: nr,
                                tc: nc,
                                pt,
                                side,
                                cap: false,
                                jump: true,
                            }),
                            Some((ds, _)) if ds == side => continue,
                            Some(_) => {
                                if can_capture_full(board, r, c, nr, nc) {
                                    moves.push(Move {
                                        fr: r,
                                        fc: c,
                                        tr: nr,
                                        tc: nc,
                                        pt,
                                        side,
                                        cap: true,
                                        jump: true,
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Legal moves sorted numerically by `(src, dst)` — the Arena wire order.
/// `gen_moves` scan order is unchanged (search/corpus depend on it).
pub fn gen_moves_sorted(state: &State) -> Vec<Move> {
    let mut moves = gen_moves(state);
    moves.sort_by_key(|m| m.src_dst());
    moves
}

fn xor_piece(state: &mut State, r: i32, c: i32, piece: Square) {
    if let Some((side, pt)) = piece {
        state.hash ^= crate::hash::piece_key(square_index(r, c) as usize, side, pt.rank() as u8);
    }
}

/// Apply a move, returning any captured piece for undo.
pub fn apply(state: &mut State, m: Move) -> Square {
    let captured = state.board.get(m.tr, m.tc);
    let piece = state.board.get(m.fr, m.fc);
    xor_piece(state, m.fr, m.fc, piece);
    xor_piece(state, m.tr, m.tc, captured);
    xor_piece(state, m.tr, m.tc, piece);
    state.hash ^= crate::hash::SIDE_KEY;
    state.board.set(m.tr, m.tc, piece);
    state.board.set(m.fr, m.fc, None);
    state.side = state.side.opposite();
    captured
}

pub fn undo(state: &mut State, m: Move, captured: Square) {
    let piece = state.board.get(m.tr, m.tc);
    xor_piece(state, m.tr, m.tc, piece);
    xor_piece(state, m.fr, m.fc, piece);
    xor_piece(state, m.tr, m.tc, captured);
    state.hash ^= crate::hash::SIDE_KEY;
    state.board.set(m.fr, m.fc, piece);
    state.board.set(m.tr, m.tc, captured);
    state.side = state.side.opposite();
}

pub fn winner(board: &Board) -> Option<Side> {
    if let Some((s, _)) = board.get(0, 3) {
        if s == Side::Bottom {
            return Some(Side::Bottom);
        }
    }
    if let Some((s, _)) = board.get(8, 3) {
        if s == Side::Top {
            return Some(Side::Top);
        }
    }
    None
}

pub fn perft(state: &mut State, depth: u32) -> u64 {
    if depth == 0 {
        return 1;
    }
    if winner(&state.board).is_some() {
        return 1;
    }
    let moves = gen_moves(state);
    if moves.is_empty() {
        return 1;
    }
    let mut total = 0;
    for m in moves {
        let cap = apply(state, m);
        total += perft(state, depth - 1);
        undo(state, m, cap);
    }
    total
}

// (Spike-era minimal search removed: superseded by eval.rs + search.rs.)
