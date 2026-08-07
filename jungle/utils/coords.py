"""Coordinate helpers - logical <-> screen mapping, flip transform (view-only)."""

from __future__ import annotations

ROWS = 9
COLS = 7

def flip_logical(r: int, c: int) -> tuple[int, int]:
    """Flip board 180 degrees for display only. Logical -> flipped logical."""
    return (ROWS - 1 - r, COLS - 1 - c)

def to_flipped(r: int, c: int, flipped: bool) -> tuple[int, int]:
    if flipped:
        return flip_logical(r, c)
    return (r, c)

def from_flipped(rf: int, cf: int, flipped: bool) -> tuple[int, int]:
    """Inverse: screen-flipped coord -> logical."""
    if flipped:
        return flip_logical(rf, cf)
    return (rf, cf)

def in_bounds(r: int, c: int) -> bool:
    return 0 <= r < ROWS and 0 <= c < COLS
