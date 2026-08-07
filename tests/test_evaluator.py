from jungle.engine.board import create_initial_board, ROWS, COLS
from jungle.engine.game import GameState
from jungle.engine.pieces import Side
from jungle.ai.evaluator import evaluate

def test_evaluator_symmetric_start():
    board=create_initial_board()
    # Initial position should be balanced
    val = evaluate(board, Side.TOP)
    # Balanced around 0, allow small positional differences? Our evaluation includes mobility which may be symmetric
    assert abs(val) < 50, f"imbalanced {val}"

def test_evaluator_trapped_penalty():
    board=[[None]*COLS for _ in range(ROWS)]
    from jungle.engine.pieces import PieceType
    # TOP elephant alone vs BOTTOM elephant alone: balanced
    board[2][2]=(Side.TOP, PieceType.ELEPHANT)
    board[6][2]=(Side.BOTTOM, PieceType.ELEPHANT)
    val = evaluate(board, Side.TOP)
    assert abs(val) < 20
    # Move TOP elephant onto BOTTOM trap (8,2) -> should be worse for TOP
    board2=[[None]*COLS for _ in range(ROWS)]
    board2[8][2]=(Side.TOP, PieceType.ELEPHANT) # trapped
    board2[6][2]=(Side.BOTTOM, PieceType.ELEPHANT)
    val2 = evaluate(board2, Side.TOP)
    assert val2 < val, f"trapped should be worse: {val2} vs {val}"

def test_evaluator_win():
    from jungle.engine.pieces import PieceType
    board=[[None]*COLS for _ in range(ROWS)]
    board[0][3]=(Side.BOTTOM, PieceType.RAT) # BOTTOM in TOP den => BOTTOM win
    val_top = evaluate(board, Side.TOP)
    assert val_top == -100000
    val_bottom = evaluate(board, Side.BOTTOM)
    assert val_bottom == 100000
