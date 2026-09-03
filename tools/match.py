"""Elo match: new Rust engine vs the Python oracle at equal fixed depth.

Both engines deterministic (clocks off): Python `find_best_move(depth, 0)`,
Rust `jungle_search(depth, 0)` via ctypes. Openings: seeded 4-ply random
prefixes, colors alternating. 300-ply harness cap adjudicates draws (neither
engine has a shorter draw rule in this harness; the Rust 100-quiet-ply rule
lives in the Game layer, not the raw State used here).

Gate rule (pre-committed): 100 games at depth 2. Rust passes outright at
>= 50 %. Otherwise: diagnose (tools/agree.py) and extend with more games;
close calls are decided by games, not opinions.

Usage:  LD_LIBRARY_PATH=<toolchain lib> python tools/match.py [games] [depth] [seed] [workers]
"""

import ctypes
import math
import os
import random
import sys
import time
from concurrent.futures import ProcessPoolExecutor

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

from jungle.engine.game import new_game
from jungle.engine.pieces import Side
from jungle.ai.search import find_best_move

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
LIB = os.path.join(ROOT, "target", "hand", "libjungle_engine.so")

MAX_PLIES = 300
OPENING_PLIES = 4

_engine = None


def get_engine():
    global _engine
    if _engine is None:
        lib = ctypes.CDLL(LIB)
        lib.jungle_state_new.restype = ctypes.c_void_p
        lib.jungle_state_free.argtypes = [ctypes.c_void_p]
        lib.jungle_reset.argtypes = [ctypes.c_void_p, ctypes.c_int]
        lib.jungle_apply.argtypes = [ctypes.c_void_p] + [ctypes.c_int] * 4
        lib.jungle_apply.restype = ctypes.c_int
        lib.jungle_search.argtypes = [ctypes.c_void_p, ctypes.c_int, ctypes.c_int64]
        lib.jungle_search.restype = ctypes.c_uint64
        _engine = (lib, lib.jungle_state_new())
    return _engine


def play_game(rng: random.Random, depth: int, rust_top: bool):
    """Returns (rust_score, rust_top)."""
    lib, p = get_engine()
    gs = new_game(Side.TOP)
    lib.jungle_reset(p, 0)
    for _ in range(OPENING_PLIES):
        mv = rng.choice(gs.legal_moves())
        gs.apply_move(mv)
        assert lib.jungle_apply(p, mv.from_r, mv.from_c, mv.to_r, mv.to_c) == 1
    for _ in range(MAX_PLIES):
        if gs.is_terminal():
            break
        top_to_move = gs.side_to_move == Side.TOP
        if (top_to_move == rust_top):
            packed = lib.jungle_search(p, depth, 0)
            assert packed != 0 and packed >> 63 == 1, "rust found no move"
            fr, fc, tr, tc = (
                (packed >> 24) & 0xFF,
                (packed >> 16) & 0xFF,
                (packed >> 8) & 0xFF,
                packed & 0xFF,
            )
            mv = next(
                m
                for m in gs.legal_moves()
                if (m.from_r, m.from_c, m.to_r, m.to_c) == (fr, fc, tr, tc)
            )
            gs.apply_move(mv)
        else:
            mv = find_best_move(gs, max_depth=depth, time_limit=0)
            assert mv is not None
            gs.apply_move(mv)
            assert lib.jungle_apply(p, mv.from_r, mv.from_c, mv.to_r, mv.to_c) == 1
    else:
        return (0.5, rust_top)
    w = gs.winner()
    if w is None:
        return (0.5, rust_top)
    return (1.0 if (w == Side.TOP) == rust_top else 0.0, rust_top)


def worker(args):
    seed, depth, indices = args
    rng = random.Random(seed)
    out = []
    for i in indices:
        out.append(play_game(rng, depth, rust_top=(i % 2 == 0)))
    return out


def elo(score: float):
    if score <= 0.0:
        return float("-inf")
    if score >= 1.0:
        return float("inf")
    return -400.0 * math.log10(1.0 / score - 1.0)


def main():
    n_games = int(sys.argv[1]) if len(sys.argv) > 1 else 100
    depth = int(sys.argv[2]) if len(sys.argv) > 2 else 2
    seed = int(sys.argv[3], 0) if len(sys.argv) > 3 else 0xE10
    workers = int(sys.argv[4]) if len(sys.argv) > 4 else 1
    start = int(sys.argv[5]) if len(sys.argv) > 5 else 0
    indices = list(range(start, start + n_games))
    t0 = time.time()
    results = []
    if workers <= 1:
        # Sequential: ProcessPoolExecutor needs sockets, unavailable in some
        # sandboxes. For manual parallelism, run several processes with
        # disjoint [start, start+games) ranges and different seeds.
        results.extend(worker((seed, depth, indices)))
        print(f"progress {len(results)}/{n_games} elapsed={time.time()-t0:.0f}s", flush=True)
    else:
        chunks = [indices[i::workers] for i in range(workers)]
        with ProcessPoolExecutor(max_workers=workers) as ex:
            for done in ex.map(worker, [(seed + w, depth, ch) for w, ch in enumerate(chunks)]):
                results.extend(done)
                print(f"progress {len(results)}/{n_games} elapsed={time.time()-t0:.0f}s", flush=True)
    n = len(results)
    score = sum(r for r, _ in results)
    top = [r for r, t in results if t]
    bot = [r for r, t in results if not t]
    p = score / n
    e = elo(p)
    se_p = math.sqrt(max(p * (1 - p), 1e-9) / n)
    slope = 400.0 / (math.log(10) * max(p * (1 - p), 1e-9))
    ci = 1.96 * slope * se_p
    print(f"RESULT games={n} depth={depth} rust_score={score:.1f}/{n} elo={e:+.0f} +- {ci:.0f} (95%)")
    print(f"SPLIT rust-as-TOP {sum(top):.1f}/{len(top)}  rust-as-BOTTOM {sum(bot):.1f}/{len(bot)}")
    print(f"GATE {'PASS' if score >= n / 2 else 'REVIEW'} (>=50% required outright)")


if __name__ == "__main__":
    main()
