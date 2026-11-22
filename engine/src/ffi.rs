//! C ABI for test/match harnesses (ctypes, CLI runners).
//!
//! Game consumers (desktop backend, web worker) use the `bridge` crate, not
//! this module. All entry points are null-safe; search traps panics into a
//! "no move" result so a harness never crashes.

use crate::movegen::{gen_moves, Side, State};
use crate::search::{find_best_move, Difficulty};
use std::panic::{catch_unwind, AssertUnwindSafe};

fn with_state<T>(p: *mut State, default: T, f: impl FnOnce(&mut State) -> T) -> T {
    if p.is_null() {
        return default;
    }
    // SAFETY: handles come only from jungle_state_new and are freed once.
    f(unsafe { &mut *p })
}

/// Packed move: bit 63 = found, then fr/fc/tr/tc bytes. 0 = no move.
fn pack(fr: i32, fc: i32, tr: i32, tc: i32) -> u64 {
    (1u64 << 63) | ((fr as u64) << 24) | ((fc as u64) << 16) | ((tr as u64) << 8) | (tc as u64)
}

#[no_mangle]
pub extern "C" fn jungle_state_new() -> *mut State {
    Box::into_raw(Box::new(State::new()))
}

#[no_mangle]
pub extern "C" fn jungle_state_free(p: *mut State) {
    if !p.is_null() {
        // SAFETY: inverse of jungle_state_new.
        unsafe {
            drop(Box::from_raw(p));
        }
    }
}

#[no_mangle]
pub extern "C" fn jungle_reset(p: *mut State, first: i32) {
    with_state(p, (), |s| {
        *s = State::new();
        s.set_side(if first == 1 { Side::Bottom } else { Side::Top });
    });
}

/// Apply the legal move matching these coordinates. Returns 1 if applied.
#[no_mangle]
pub extern "C" fn jungle_apply(p: *mut State, fr: i32, fc: i32, tr: i32, tc: i32) -> i32 {
    with_state(p, 0, |s| {
        let hit = gen_moves(s)
            .into_iter()
            .find(|m| m.fr == fr && m.fc == fc && m.tr == tr && m.tc == tc);
        match hit {
            Some(m) => {
                crate::movegen::apply(s, m);
                1
            }
            None => 0,
        }
    })
}

/// Search and apply the best move. `time_ms <= 0` = full depth, deterministic.
/// Returns the packed move (0 if none).
#[no_mangle]
pub extern "C" fn jungle_search(p: *mut State, max_depth: i32, time_ms: i64) -> u64 {
    if p.is_null() || max_depth < 1 {
        return 0;
    }
    let r = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: null checked above; single-owner handle by contract.
        let s = unsafe { &mut *p };
        find_best_move(s, max_depth as u32, time_ms).map(|m| {
            crate::movegen::apply(s, m);
            pack(m.fr, m.fc, m.tr, m.tc)
        })
    }));
    r.unwrap_or(None).unwrap_or(0)
}

/// Search with a difficulty preset (0=easy, 1=medium, 2=hard) and optional
/// time override in ms (`time_ms < 0` keeps the preset). Applies + packs.
#[no_mangle]
pub extern "C" fn jungle_search_diff(p: *mut State, diff: i32, time_ms: i64) -> u64 {
    let d = match diff {
        0 => Difficulty::Easy,
        2 => Difficulty::Hard,
        _ => Difficulty::Medium,
    };
    let (depth, t) = d.budget();
    jungle_search(p, depth as i32, if time_ms < 0 { t } else { time_ms })
}

/// Load an arbitrary position from a 63-char board encoding (same alphabet
/// as the golden corpus: '.' empty, upper = Top, lower = Bottom,
/// R/C/D/W/L/T/N/E) plus side (0 = Top, else Bottom). Returns 1 on success.
#[no_mangle]
pub extern "C" fn jungle_load(p: *mut State, board_ascii: *const u8, side: i32) -> i32 {
    use crate::movegen::{Board, Piece};
    if p.is_null() || board_ascii.is_null() {
        return 0;
    }
    // SAFETY: caller passes 63 valid bytes by contract.
    let bytes = unsafe { std::slice::from_raw_parts(board_ascii, 63) };
    let mut sq = [None; 63];
    for (i, &b) in bytes.iter().enumerate() {
        if b == b'.' {
            continue;
        }
        let side = if b.is_ascii_uppercase() {
            Side::Top
        } else {
            Side::Bottom
        };
        let pt = match b.to_ascii_uppercase() {
            b'R' => Piece::Rat,
            b'C' => Piece::Cat,
            b'D' => Piece::Dog,
            b'W' => Piece::Wolf,
            b'L' => Piece::Leopard,
            b'T' => Piece::Tiger,
            b'N' => Piece::Lion,
            b'E' => Piece::Elephant,
            _ => return 0,
        };
        sq[i] = Some((side, pt));
    }
    with_state(p, 0, |s| {
        *s = State::from_board(
            Board { sq },
            if side == 1 { Side::Bottom } else { Side::Top },
        );
        1
    })
}

/// 0 = Top to move, 1 = Bottom to move, -1 on null.
#[no_mangle]
pub extern "C" fn jungle_side(p: *mut State) -> i32 {
    with_state(p, -1, |s| match s.side {
        Side::Top => 0,
        Side::Bottom => 1,
    })
}
