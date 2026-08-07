"""GameState management: board, side to move, history, apply/undo, win."""

from __future__ import annotations
from dataclasses import dataclass, field
from typing import Optional, List
from .board import BoardGrid, create_initial_board, copy_board, zobrist_hash, ROWS, COLS
from .pieces import Side, PieceType
from .move import Move
from . import rules

@dataclass
class GameState:
    board: BoardGrid = field(default_factory=create_initial_board)
    side_to_move: Side = Side.TOP  # TOP moves first per standard, but UI may set to BOTTOM if human first and human is BOTTOM
    move_stack: List[Move] = field(default_factory=list)
    history: List[BoardGrid] = field(default_factory=list)  # for undo
    captured: List[tuple[Side, PieceType]] = field(default_factory=list) # captured pieces

    def copy(self) -> "GameState":
        # deep copy board and side
        return GameState(
            board=copy_board(self.board),
            side_to_move=self.side_to_move,
            move_stack=list(self.move_stack),
            history=[copy_board(h) for h in self.history],
            captured=list(self.captured)
        )

    def legal_moves(self) -> List[Move]:
        return rules.generate_moves(self.board, self.side_to_move)

    def legal_moves_for(self, r:int,c:int) -> List[Move]:
        return rules.generate_moves_for_square(self.board, self.side_to_move, r,c)

    def is_terminal(self) -> bool:
        return rules.is_terminal(self.board, self.side_to_move)

    def winner(self) -> Optional[Side]:
        w = rules.get_winner(self.board)
        if w is not None:
            return w
        # no legal moves -> other side wins (player to move loses)
        if not self.legal_moves():
            # determine which side has no moves: side_to_move loses, so winner is opposite
            # but if both have no pieces? Still opposite
            return self.side_to_move.opposite()
        return None

    def is_win(self) -> bool:
        return self.winner() is not None

    def apply_move(self, move: Move) -> None:
        # validate move is legal for current side
        if move.side != self.side_to_move:
            raise ValueError(f"Move side {move.side} != side to move {self.side_to_move}")
        # optional legality check
        # if not rules.is_legal_move(self.board, self.side_to_move, move):
        #    raise ValueError(f"Illegal move {move}")
        # save history
        self.history.append(copy_board(self.board))
        # handle capture
        dest = self.board[move.to_r][move.to_c]
        if dest is not None:
            self.captured.append(dest)
        # move piece
        piece = self.board[move.from_r][move.from_c]
        if piece is None:
            raise ValueError("No piece at from square")
        self.board[move.to_r][move.to_c] = piece
        self.board[move.from_r][move.from_c] = None
        self.move_stack.append(move)
        # swap side
        self.side_to_move = self.side_to_move.opposite()

    def undo(self) -> Optional[Move]:
        if not self.move_stack:
            return None
        move = self.move_stack.pop()
        # restore board
        prev = self.history.pop()
        # copy back
        for r in range(ROWS):
            for c in range(COLS):
                self.board[r][c] = prev[r][c]
        # restore captured if it was capture
        if move.is_capture and self.captured:
            self.captured.pop()
        self.side_to_move = self.side_to_move.opposite()
        return move

    def piece_count(self, side: Side) -> int:
        cnt=0
        for r in range(ROWS):
            for c in range(COLS):
                p=self.board[r][c]
                if p and p[0]==side:
                    cnt+=1
        return cnt

    def hash(self) -> int:
        return zobrist_hash(self.board, self.side_to_move)

    def to_dict(self) -> dict:
        # simple serialization for debugging
        return {
            "side_to_move": self.side_to_move.name,
            "board": [[ (p[0].name, p[1].name) if p else None for p in row] for row in self.board]
        }

def new_game(first_side: Side = Side.TOP) -> GameState:
    gs = GameState()
    gs.side_to_move = first_side
    return gs
