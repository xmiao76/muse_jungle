//! Compile-time true move distances to each den.
//!
//! Manhattan distance misjudges Jungle routes: walkers must go around the
//! river through files a/d/g, tigers can jump it sideways, lions both ways,
//! and only rats may swim. These tables hold the minimum number of moves on
//! an empty board from every square to the *opponent's* den for each
//! movement class, honouring "own den is forbidden". Blocking pieces are
//! ignored (they change from move to move); the search handles them.

use crate::movegen::{Piece, Side};

const ROWS: usize = 9;
const COLS: usize = 7;
const N: usize = ROWS * COLS;
/// Distance used for squares a class can never stand on (e.g. water for a
/// walker) — never read for a real piece, but kept finite.
pub const UNREACHABLE: u8 = 30;

const fn is_river(r: usize, c: usize) -> bool {
    r >= 3 && r <= 5 && (c == 1 || c == 2 || c == 4 || c == 5)
}

/// Movement classes: 0 rat (swims), 1 walker, 2 tiger (side jumps),
/// 3 lion (side and long jumps).
const fn can_stand(class: usize, r: usize, c: usize) -> bool {
    !is_river(r, c) || class == 0
}

/// Reverse BFS from `den` (row, col) for a piece of `class` whose own den is
/// `own_den` (which it may never enter). Moves are symmetric, so distance
/// from the den outward equals distance from a square to the den.
const fn bfs(class: usize, den_r: usize, own_den_r: usize) -> [u8; N] {
    let mut dist = [UNREACHABLE; N];
    let mut queue = [0usize; N];
    let (mut head, mut tail) = (0usize, 0usize);
    let start = den_r * COLS + 3;
    dist[start] = 0;
    queue[tail] = start;
    tail += 1;
    while head < tail {
        let sq = queue[head];
        head += 1;
        let r = sq / COLS;
        let c = sq % COLS;
        let d = dist[sq];
        // Up to 4 steps + 4 jump targets.
        let mut targets = [usize::MAX; 8];
        if r > 0 { targets[0] = (r - 1) * COLS + c; }
        if r + 1 < ROWS { targets[1] = (r + 1) * COLS + c; }
        if c > 0 { targets[2] = r * COLS + c - 1; }
        if c + 1 < COLS { targets[3] = r * COLS + c + 1; }
        if (class == 2 || class == 3) && r >= 3 && r <= 5 && !is_river(r, c) {
            if c == 0 || c == 3 { targets[4] = r * COLS + c + 3; }
            if c == 3 || c == 6 { targets[5] = r * COLS + c - 3; }
        }
        if class == 3 && (c == 1 || c == 2 || c == 4 || c == 5) {
            if r == 2 { targets[6] = 6 * COLS + c; }
            if r == 6 { targets[7] = 2 * COLS + c; }
        }
        let mut i = 0;
        while i < 8 {
            let t = targets[i];
            i += 1;
            if t == usize::MAX {
                continue;
            }
            let tr = t / COLS;
            let tc = t % COLS;
            if tr == own_den_r && tc == 3 {
                continue;
            }
            if !can_stand(class, tr, tc) || dist[t] != UNREACHABLE {
                continue;
            }
            dist[t] = d + 1;
            queue[tail] = t;
            tail += 1;
        }
    }
    dist
}

const fn build() -> [[[u8; N]; 4]; 2] {
    // index [side][class]: side 0 = Top (attacks den row 8, own den row 0),
    // side 1 = Bottom (attacks den row 0, own den row 8).
    let mut out = [[[0u8; N]; 4]; 2];
    let mut class = 0;
    while class < 4 {
        out[0][class] = bfs(class, 8, 0);
        out[1][class] = bfs(class, 0, 8);
        class += 1;
    }
    out
}

static TABLES: [[[u8; N]; 4]; 2] = build();

fn class_of(piece: Piece) -> usize {
    match piece {
        Piece::Rat => 0,
        Piece::Tiger => 2,
        Piece::Lion => 3,
        _ => 1,
    }
}

/// Minimum moves (empty board) for `piece` of `side` standing on
/// (r, c) to reach the opponent's den.
pub fn to_enemy_den(side: Side, piece: Piece, r: i32, c: i32) -> i32 {
    let s = match side {
        Side::Top => 0,
        Side::Bottom => 1,
    };
    TABLES[s][class_of(piece)][(r * COLS as i32 + c) as usize] as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walkers_go_around_the_river() {
        // Bottom cat on a7-equivalent (row 6, col 1) next to the river: the
        // manhattan distance to the Top den is 8, but it must walk around.
        assert_eq!(to_enemy_den(Side::Bottom, Piece::Cat, 1, 3), 1);
        assert_eq!(to_enemy_den(Side::Bottom, Piece::Cat, 6, 3), 6);
        assert!(to_enemy_den(Side::Bottom, Piece::Cat, 6, 1) > 7);
        // A rat may swim straight up the river.
        assert_eq!(to_enemy_den(Side::Bottom, Piece::Rat, 6, 1), 8);
        // A lion can leap the river lengthwise.
        assert!(to_enemy_den(Side::Bottom, Piece::Lion, 6, 1) < to_enemy_den(Side::Bottom, Piece::Cat, 6, 1));
    }

    #[test]
    fn tables_are_mirror_symmetric() {
        for piece in Piece::all_low_to_high() {
            for r in 0..9 {
                for c in 0..7 {
                    assert_eq!(
                        to_enemy_den(Side::Bottom, piece, r, c),
                        to_enemy_den(Side::Top, piece, 8 - r, 6 - c),
                        "{piece:?} ({r},{c})"
                    );
                }
            }
        }
    }
}
