"""Game configuration and preferences."""

from __future__ import annotations
from dataclasses import dataclass
from enum import Enum

class FirstPlayer(Enum):
    HUMAN = "human"
    AI = "ai"

@dataclass
class GameConfig:
    human_side: int = 0  # 0 = White? Let's define sides: 0 = Blue/Top? Use 0 for player 0 (first mover per rules is Blue). But for UI "human side" we store which logical side human controls.
    # Simpler: side constants in engine: 0 = TOP/Blue, 1 = BOTTOM/Red. Human_side is 0 or 1.
    first_player: FirstPlayer = FirstPlayer.HUMAN
    ai_difficulty: str = "medium"  # easy/medium/hard
    flipped: bool = False
    ai_vs_ai: bool = False

    def human_is_first(self) -> bool:
        return self.first_player == FirstPlayer.HUMAN
