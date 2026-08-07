"""Pieces and sides."""

from __future__ import annotations
from enum import IntEnum

class Side(IntEnum):
    TOP = 0    # Black / Blue (moves first per standard, but UI may override)
    BOTTOM = 1 # White / Red
    def opposite(self) -> Side:
        return Side(1 - self)

class PieceType(IntEnum):
    RAT = 1
    CAT = 2
    DOG = 3
    WOLF = 4
    LEOPARD = 5
    TIGER = 6
    LION = 7
    ELEPHANT = 8

# alias for readability
RAT = PieceType.RAT
CAT = PieceType.CAT
DOG = PieceType.DOG
WOLF = PieceType.WOLF
LEOPARD = PieceType.LEOPARD
TIGER = PieceType.TIGER
LION = PieceType.LION
ELEPHANT = PieceType.ELEPHANT

PIECE_NAMES = {
    PieceType.RAT: "Rat",
    PieceType.CAT: "Cat",
    PieceType.DOG: "Dog",
    PieceType.WOLF: "Wolf",
    PieceType.LEOPARD: "Leopard",
    PieceType.TIGER: "Tiger",
    PieceType.LION: "Lion",
    PieceType.ELEPHANT: "Elephant",
}

# For display: single letter (debug fallback)
PIECE_LETTERS = {
    PieceType.RAT: "R",
    PieceType.CAT: "C",
    PieceType.DOG: "D",
    PieceType.WOLF: "W",
    PieceType.LEOPARD: "L",
    PieceType.TIGER: "T",
    PieceType.LION: "N",  # use N for Lion to avoid L duplicate with Leopard
    PieceType.ELEPHANT: "E",
}

PIECE_RANKS = {pt: int(pt) for pt in PieceType}
