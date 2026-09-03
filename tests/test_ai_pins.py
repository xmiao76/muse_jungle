"""Fixed-depth AI pins: deterministic search behavior on fixed positions.

`find_best_move(..., time_limit=0)` disables all wall-clock checks, so the
iterative-deepening search is fully deterministic. Any change to these moves
means the search, ordering, or evaluation changed.

NOTE (checked, not pinned): `evaluate` is intentionally NOT exactly
antisymmetric — win-threat bonuses differ by side (+240 self adjacent vs -260
opponent adjacent). Do not add a symmetry pin against this oracle; symmetry is
a requirement for the NEW engine (Phase 2), verified there.
"""
from jungle.ai.search import find_best_move
from jungle.engine.game import new_game
from jungle.engine.pieces import Side

# (setup UCI moves from initial, search depth, expected best-move UCI)
PINS = [
    ([], 2, "2,2-2,3"),
    ([], 3, "2,0-3,0"),
    (["2,0-3,0"], 2, "6,2-6,3"),
    (["2,0-3,0"], 3, "6,6-5,6"),
    (["2,0-3,0", "6,0-5,0"], 2, "3,0-3,1"),
    (["2,0-3,0", "6,0-5,0"], 3, "3,0-4,0"),
]


def _setup(moves):
    state = new_game(Side.TOP)
    for uci in moves:
        fr, fc, tr, tc = [int(x) for x in uci.replace("-", ",").split(",")]
        for mv in state.legal_moves():
            if (mv.from_r, mv.from_c, mv.to_r, mv.to_c) == (fr, fc, tr, tc):
                state.apply_move(mv)
                break
        else:
            raise AssertionError(f"setup move illegal: {uci}")
    return state


def test_ai_fixed_depth_pins():
    for setup, depth, expected in PINS:
        state = _setup(setup)
        best = find_best_move(state, max_depth=depth, time_limit=0)
        assert best is not None
        assert best.to_uci() == expected, f"setup={setup} depth={depth}"
