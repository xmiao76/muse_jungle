"""AI player wrapper."""

from __future__ import annotations
from typing import Optional
from jungle.engine.game import GameState
from jungle.engine.move import Move
from .search import find_best_move_with_time

class AIPlayer:
    def __init__(self, difficulty: str = "medium"):
        if difficulty not in ("easy","medium","hard"):
            difficulty="medium"
        self.difficulty=difficulty

    def choose_move(self, state: GameState, time_limit: Optional[float]=None) -> Optional[Move]:
        # copy to avoid mutating original during search (search uses apply/undo but safe)
        # Ensure we search from correct side
        return find_best_move_with_time(state, self.difficulty, time_limit=time_limit)

    def set_difficulty(self, diff: str):
        if diff in ("easy","medium","hard"):
            self.difficulty=diff
