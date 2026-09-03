"""Golden-corpus generator: the behavioral oracle for the engine rewrite.

Walks legal play with a seeded RNG, recording one deterministic JSON record per
visited position: board encoding, side to move, sorted legal moves, terminal
flag, winner. Regenerating with the same seed must reproduce
``tests/golden/corpus.txt`` byte-for-byte (see ``tests/test_golden.py``) — any
difference means the rules or move ordering changed.

Regenerate:  ``python -m tools.golden``  (from the repo root)
"""

from __future__ import annotations

import json
import random
from pathlib import Path

from jungle.engine import rules
from jungle.engine.board import COLS, ROWS
from jungle.engine.game import new_game
from jungle.engine.pieces import PIECE_LETTERS, Side

SEED = 20260902
COUNT = 10000
CORPUS_PATH = Path(__file__).resolve().parent.parent / "tests" / "golden" / "corpus.txt"
HEADER = f"# jungle golden corpus v1 | seed={SEED} | count={COUNT} | rules=docs/RULES.md"


def encode_board(board) -> str:
    """63-char row-major encoding: '.' empty, upper=TOP, lower=BOTTOM (N=Lion)."""
    out = []
    for r in range(ROWS):
        for c in range(COLS):
            piece = board[r][c]
            if piece is None:
                out.append(".")
            else:
                side, pt = piece
                letter = PIECE_LETTERS[pt]
                out.append(letter if side == Side.TOP else letter.lower())
    return "".join(out)


def encode_move(move) -> str:
    return (
        f"{move.from_r},{move.from_c}-{move.to_r},{move.to_c}:"
        f"{move.piece_type.name}:{int(move.is_capture)}:{int(move.is_jump)}"
    )


def record_position(state) -> str:
    terminal = rules.is_terminal(state.board, state.side_to_move)
    winner = rules.get_winner(state.board)
    if winner is None and terminal:
        # Stalement / elimination: side to move has no moves.
        winner = state.side_to_move.opposite()
    # Always record the raw generatable moves, even at terminal positions —
    # the oracle pins move generation, not just game flow.
    moves = sorted(encode_move(m) for m in state.legal_moves())
    record = {
        "board": encode_board(state.board),
        "moves": moves,
        "side": state.side_to_move.name,
        "terminal": int(terminal),
        "winner": winner.name if winner is not None else None,
    }
    return json.dumps(record, sort_keys=True, separators=(",", ":"))


def walk_corpus(seed: int = SEED, count: int = COUNT) -> str:
    rng = random.Random(seed)
    state = new_game(Side.TOP)
    lines = [HEADER]
    for _ in range(count):
        lines.append(record_position(state))
        if rules.is_terminal(state.board, state.side_to_move):
            state = new_game(Side.TOP)
        else:
            state.apply_move(rng.choice(state.legal_moves()))
    return "\n".join(lines) + "\n"


def main() -> None:
    CORPUS_PATH.parent.mkdir(parents=True, exist_ok=True)
    CORPUS_PATH.write_text(walk_corpus(), encoding="ascii", newline="\n")
    print(f"wrote {CORPUS_PATH} ({COUNT} positions, seed {SEED})")


if __name__ == "__main__":
    main()
