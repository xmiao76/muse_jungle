"""Move representation."""

from __future__ import annotations
from dataclasses import dataclass
from typing import Optional
from .pieces import Side, PieceType

@dataclass(frozen=True)
class Move:
    from_r: int
    from_c: int
    to_r: int
    to_c: int
    piece_type: PieceType
    side: Side
    is_capture: bool = False
    is_jump: bool = False

    def __repr__(self) -> str:
        cap = "x" if self.is_capture else "-"
        jump = "j" if self.is_jump else ""
        return f"{self.side.name[0]}{self.piece_type.name[:2]}({self.from_r},{self.from_c}){cap}({self.to_r},{self.to_c}){jump}"

    def to_uci(self) -> str:
        return f"{self.from_r},{self.from_c}-{self.to_r},{self.to_c}"
