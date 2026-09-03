"""A/B match: two Rust engine builds against each other (challenger vs base).

Same seeded openings and color alternation as tools/match.py, but both seats
are native `jungle_search` calls from two different .so files, so tuning
candidates (time management, presets, eval terms) get a direct Elo delta.
The Python oracle is only the referee: every native move must be legal in
`gs`, and both native states are kept in sync via `jungle_apply`.

Modes:
  fixed  base.so chal.so games fixed depth  [seed]
      deterministic (clocks off). Identical builds must score exactly ~50%
      (mirror play) — the null test for harness health.
  timed  base.so chal.so games timed depth_cap time_ms  [seed]
      equal clocks. Measures real playing strength including time use.
  diff   base.so chal.so games diff  [seed]
      both sides play their compiled-in Hard preset. Compares preset
      generations (e.g. old Hard vs new Hard) end to end.

Usage: LD_LIBRARY_PATH=<toolchain lib> python tools/ab.py BASE CHAL GAMES MODE ...
"""
import ctypes
import math
import os
import random
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

from jungle.engine.game import new_game
from jungle.engine.pieces import Side

MAX_PLIES = 300
OPENING_PLIES = 4


def load(path):
    lib = ctypes.CDLL(path)
    lib.jungle_state_new.restype = ctypes.c_void_p
    lib.jungle_state_free.argtypes = [ctypes.c_void_p]
    lib.jungle_reset.argtypes = [ctypes.c_void_p, ctypes.c_int]
    lib.jungle_apply.argtypes = [ctypes.c_void_p] + [ctypes.c_int] * 4
    lib.jungle_apply.restype = ctypes.c_int
    lib.jungle_search.argtypes = [ctypes.c_void_p, ctypes.c_int, ctypes.c_int64]
    lib.jungle_search.restype = ctypes.c_uint64
    lib.jungle_search_diff.argtypes = [ctypes.c_void_p, ctypes.c_int, ctypes.c_int64]
    lib.jungle_search_diff.restype = ctypes.c_uint64
    return lib


LIBS = {}


def get_states():
    if "pair" not in LIBS:
        base = load(LIBS["base"])
        chal = load(LIBS["chal"])
        LIBS["pair"] = ((base, base.jungle_state_new()), (chal, chal.jungle_state_new()))
    return LIBS["pair"]


def native_move(lib, p, depth, time_ms, diff_mode=False):
    if diff_mode:
        packed = lib.jungle_search_diff(p, 2, -1)  # Hard preset as compiled
    else:
        packed = lib.jungle_search(p, depth, time_ms)
    assert packed != 0 and packed >> 63 == 1, "native engine found no move"
    return ((packed >> 24) & 0xFF, (packed >> 16) & 0xFF, (packed >> 8) & 0xFF, packed & 0xFF)


def play_game(rng, depth, time_ms, chal_top, diff_mode=False):
    """Returns (chal_score, chal_top)."""
    (base, pb), (chal, pc) = get_states()
    gs = new_game(Side.TOP)
    base.jungle_reset(pb, 0)
    chal.jungle_reset(pc, 0)
    for _ in range(OPENING_PLIES):
        mv = rng.choice(gs.legal_moves())
        gs.apply_move(mv)
        assert base.jungle_apply(pb, mv.from_r, mv.from_c, mv.to_r, mv.to_c) == 1
        assert chal.jungle_apply(pc, mv.from_r, mv.from_c, mv.to_r, mv.to_c) == 1
    for _ in range(MAX_PLIES):
        if gs.is_terminal():
            break
        top_to_move = gs.side_to_move == Side.TOP
        if top_to_move == chal_top:
            lib, p, other, po = chal, pc, base, pb
        else:
            lib, p, other, po = base, pb, chal, pc
        fr, fc, tr, tc = native_move(lib, p, depth, time_ms, diff_mode)
        mv = next(
            m
            for m in gs.legal_moves()
            if (m.from_r, m.from_c, m.to_r, m.to_c) == (fr, fc, tr, tc)
        )
        gs.apply_move(mv)
        assert other.jungle_apply(po, fr, fc, tr, tc) == 1
    else:
        return (0.5, chal_top)
    w = gs.winner()
    if w is None:
        return (0.5, chal_top)
    return (1.0 if (w == Side.TOP) == chal_top else 0.0, chal_top)


def elo(score):
    if score <= 0.0:
        return float("-inf")
    if score >= 1.0:
        return float("inf")
    return -400.0 * math.log10(1.0 / score - 1.0)


def main():
    LIBS["base"] = sys.argv[1]
    LIBS["chal"] = sys.argv[2]
    n_games = int(sys.argv[3])
    mode = sys.argv[4]
    depth = int(sys.argv[5])
    time_ms = int(sys.argv[6]) if mode == "timed" else 0
    seed = int(sys.argv[7], 0) if len(sys.argv) > 7 else 0xAB
    rng = random.Random(seed)
    t0 = time.time()
    score = 0.0
    top = bot = 0.0
    nt = nb = 0
    diff_mode = (mode == "diff")
    for i in range(n_games):
        chal_top = (i % 2 == 0)
        s, _ = play_game(rng, depth, time_ms, chal_top, diff_mode)
        score += s
        if chal_top:
            top += s
            nt += 1
        else:
            bot += s
            nb += 1
        print(f"progress {i + 1}/{n_games} elapsed={time.time() - t0:.0f}s", flush=True)
    p = score / n_games
    e = elo(p)
    se_p = math.sqrt(max(p * (1 - p), 1e-9) / n_games)
    slope = 400.0 / (math.log(10) * max(p * (1 - p), 1e-9))
    ci = 1.96 * slope * se_p
    print(f"RESULT games={n_games} mode={mode} chal={score:.1f}/{n_games} elo={e:+.0f} +- {ci:.0f}")
    print(f"SPLIT chal-as-TOP {top:.1f}/{nt}  chal-as-BOTTOM {bot:.1f}/{nb}")


main()
