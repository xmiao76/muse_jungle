"""Board representation, terrain, initial positions, hashing."""

from __future__ import annotations
from enum import Enum
import random
from typing import Optional
from .pieces import Side, PieceType

ROWS = 9
COLS = 7

class Terrain(Enum):
    LAND = 0
    RIVER = 1
    TRAP = 2
    DEN = 3

# Terrain grid 9x7
def build_terrain() -> list[list[Terrain]]:
    grid = [[Terrain.LAND for _ in range(COLS)] for _ in range(ROWS)]
    # Rivers: west (cols1-2 rows3-5), east (cols4-5 rows3-5)
    for r in range(3, 6):
        for c in (1, 2, 4, 5):
            grid[r][c] = Terrain.RIVER
    # Dens
    grid[0][3] = Terrain.DEN  # top den (Side.TOP)
    grid[8][3] = Terrain.DEN  # bottom den
    # Traps around dens
    # Top: (0,2),(0,4),(1,3)
    grid[0][2] = Terrain.TRAP
    grid[0][4] = Terrain.TRAP
    grid[1][3] = Terrain.TRAP
    # Bottom: (8,2),(8,4),(7,3)
    grid[8][2] = Terrain.TRAP
    grid[8][4] = Terrain.TRAP
    grid[7][3] = Terrain.TRAP
    return grid

TERRAIN = build_terrain()

# Helper functions for terrain queries
def is_river(r: int, c: int) -> bool:
    return TERRAIN[r][c] == Terrain.RIVER

def is_trap(r: int, c: int) -> bool:
    return TERRAIN[r][c] == Terrain.TRAP

def is_den(r: int, c: int) -> bool:
    return TERRAIN[r][c] == Terrain.DEN

def den_owner(r: int, c: int) -> Optional[Side]:
    if r == 0 and c == 3:
        return Side.TOP
    if r == 8 and c == 3:
        return Side.BOTTOM
    return None

def trap_owner(r: int, c: int) -> Optional[Side]:
    # traps belong to owner of adjacent den
    if (r, c) in [(0, 2), (0, 4), (1, 3)]:
        return Side.TOP
    if (r, c) in [(8, 2), (8, 4), (7, 3)]:
        return Side.BOTTOM
    return None

# Initial positions - rotationally symmetric plausible set
# Black (TOP) pieces:
# Use dict (r,c) -> (Side, PieceType)
# This set matches typical board: Lion left for Black, etc.
INITIAL_POSITIONS: dict[tuple[int, int], tuple[Side, PieceType]] = {
    # TOP side
    (0, 0): (Side.TOP, PieceType.LION),
    (0, 6): (Side.TOP, PieceType.TIGER),
    (1, 1): (Side.TOP, PieceType.DOG),
    (1, 5): (Side.TOP, PieceType.CAT),
    (2, 0): (Side.TOP, PieceType.RAT),
    (2, 2): (Side.TOP, PieceType.LEOPARD),
    (2, 4): (Side.TOP, PieceType.WOLF),
    (2, 6): (Side.TOP, PieceType.ELEPHANT),
    # BOTTOM side (rotationally symmetric: (8-r,6-c))
    # Compute mirror: TOP (0,0)->(8,6), (0,6)->(8,0), (1,1)->(7,5), (1,5)->(7,1), (2,0)->(6,6), (2,2)->(6,4), (2,4)->(6,2), (2,6)->(6,0)
    (8, 6): (Side.BOTTOM, PieceType.LION),
    (8, 0): (Side.BOTTOM, PieceType.TIGER),
    (7, 5): (Side.BOTTOM, PieceType.DOG),
    (7, 1): (Side.BOTTOM, PieceType.CAT),
    (6, 6): (Side.BOTTOM, PieceType.RAT),
    (6, 4): (Side.BOTTOM, PieceType.LEOPARD),
    (6, 2): (Side.BOTTOM, PieceType.WOLF),
    (6, 0): (Side.BOTTOM, PieceType.ELEPHANT),
}

# Piece representation: tuple (Side, PieceType) or None
BoardGrid = list[list[Optional[tuple[Side, PieceType]]]]

def create_initial_board() -> BoardGrid:
    board: BoardGrid = [[None for _ in range(COLS)] for _ in range(ROWS)]
    for (r, c), (side, pt) in INITIAL_POSITIONS.items():
        board[r][c] = (side, pt)
    return board

def copy_board(board: BoardGrid) -> BoardGrid:
    return [row[:] for row in board]

# Zobrist hashing
_RANDOM = random.Random(12345)
ZOBRIST_TABLE = {}
for r in range(ROWS):
    for c in range(COLS):
        for side in (Side.TOP, Side.BOTTOM):
            for pt in PieceType:
                ZOBRIST_TABLE[(r, c, side, pt)] = _RANDOM.getrandbits(64)
ZOBRIST_SIDE = _RANDOM.getrandbits(64)

def zobrist_hash(board: BoardGrid, side_to_move: Side) -> int:
    h = 0
    for r in range(ROWS):
        for c in range(COLS):
            piece = board[r][c]
            if piece is not None:
                side, pt = piece
                h ^= ZOBRIST_TABLE[(r, c, side, pt)]
    if side_to_move == Side.BOTTOM:
        h ^= ZOBRIST_SIDE
    return h
