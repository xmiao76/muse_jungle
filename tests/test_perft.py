"""Frozen perft counts: pins move generation exhaustively.

Counts use apply/undo traversal from the initial position. A position with a
decided game (den occupied) is a leaf and is not expanded further.
Any change to these numbers means the rules or move ordering changed.
"""
from jungle.engine import rules
from jungle.engine.game import new_game
from jungle.engine.pieces import Side

# Frozen on the legacy Python oracle (Phase 0). New engine must reproduce these.
FROZEN = {
    1: 24,
    2: 576,
    3: 12240,
    4: 260099,
}


def perft(state, depth: int) -> int:
    if depth == 0:
        return 1
    if rules.get_winner(state.board) is not None:
        return 1
    moves = state.legal_moves()
    if not moves:
        return 1
    total = 0
    for mv in moves:
        state.apply_move(mv)
        total += perft(state, depth - 1)
        state.undo()
    return total


def test_perft_frozen():
    state = new_game(Side.TOP)
    for depth, expected in FROZEN.items():
        assert perft(state, depth) == expected, f"perft({depth}) changed"
