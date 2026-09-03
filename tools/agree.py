"""Move-agreement probe: Rust vs oracle fixed-depth choices on corpus positions.

High agreement => match differences are eval-level noise (benign).
Low agreement  => search implementation bug (dig before more games).

Usage: LD_LIBRARY_PATH=<toolchain lib> python tools/agree.py [stride] [depth]
"""

import ctypes
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

from jungle.engine.board import COLS, ROWS
from jungle.engine.game import GameState
from jungle.engine.pieces import PieceType, Side
from jungle.ai.search import find_best_move

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
LIB = os.path.join(ROOT, "target", "hand", "libjungle_engine.so")

LETTERS = {
    "R": PieceType.RAT,
    "C": PieceType.CAT,
    "D": PieceType.DOG,
    "W": PieceType.WOLF,
    "L": PieceType.LEOPARD,
    "T": PieceType.TIGER,
    "N": PieceType.LION,
    "E": PieceType.ELEPHANT,
}


def decode_board(enc):
    board = [[None] * COLS for _ in range(ROWS)]
    for i, ch in enumerate(enc):
        if ch == ".":
            continue
        side = Side.TOP if ch.isupper() else Side.BOTTOM
        board[i // COLS][i % COLS] = (side, LETTERS[ch.upper()])
    return board


def main():
    stride = int(sys.argv[1]) if len(sys.argv) > 1 else 50
    depth = int(sys.argv[2]) if len(sys.argv) > 2 else 2
    lib = ctypes.CDLL(LIB)
    lib.jungle_state_new.restype = ctypes.c_void_p
    lib.jungle_state_free.argtypes = [ctypes.c_void_p]
    lib.jungle_load.argtypes = [ctypes.c_void_p, ctypes.c_char_p, ctypes.c_int]
    lib.jungle_load.restype = ctypes.c_int
    lib.jungle_search.argtypes = [ctypes.c_void_p, ctypes.c_int, ctypes.c_int64]
    lib.jungle_search.restype = ctypes.c_uint64
    p = lib.jungle_state_new()

    recs = [
        ln
        for ln in open(os.path.join(ROOT, "tests", "golden", "corpus.txt"), encoding="ascii")
        if not ln.startswith("#")
    ][::stride]
    import json

    agree = same = 0
    shown = 0
    try:
        for rec in recs:
            r = json.loads(rec)
            if r["terminal"]:
                continue
            side = Side.TOP if r["side"] == "TOP" else Side.BOTTOM
            assert lib.jungle_load(p, r["board"].encode("ascii"), 0 if side == Side.TOP else 1) == 1
            packed = lib.jungle_search(p, depth, 0)
            if packed == 0:
                continue
            rm = (
                (packed >> 24) & 0xFF,
                (packed >> 16) & 0xFF,
                (packed >> 8) & 0xFF,
                packed & 0xFF,
            )
            gs = GameState(board=decode_board(r["board"]), side_to_move=side)
            om = find_best_move(gs, max_depth=depth, time_limit=0)
            if om is None:
                continue
            ou = (om.from_r, om.from_c, om.to_r, om.to_c)
            same += 1
            if rm == ou:
                agree += 1
            elif shown < 10:
                shown += 1
                print(f"diff board={r['board'][:21]}... side={r['side']} rust={rm} oracle={ou}")
    finally:
        lib.jungle_state_free(p)
    print(f"AGREE {agree}/{same} = {100.0*agree/max(same,1):.1f}% at depth {depth}")


if __name__ == "__main__":
    main()
