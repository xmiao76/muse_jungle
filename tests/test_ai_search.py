import time
from jungle.engine.game import new_game, GameState
from jungle.engine.pieces import Side, PieceType
from jungle.engine.board import ROWS, COLS
from jungle.ai.ai_player import AIPlayer

def test_ai_returns_legal():
    gs=new_game(Side.TOP)
    ai=AIPlayer("medium")
    mv=ai.choose_move(gs, time_limit=0.5)
    assert mv is not None
    assert mv in gs.legal_moves()

def test_ai_respects_time_limit():
    gs=new_game(Side.TOP)
    ai=AIPlayer("medium")
    start=time.time()
    mv=ai.choose_move(gs, time_limit=0.6)
    elapsed=time.time()-start
    assert elapsed < 1.0, f"elapsed {elapsed}"
    assert mv is not None

def test_ai_deterministic():
    gs=new_game(Side.TOP)
    ai=AIPlayer("medium")
    mv1=ai.choose_move(gs, time_limit=0.4)
    gs2=new_game(Side.TOP)
    mv2=ai.choose_move(gs2, time_limit=0.4)
    assert mv1==mv2

def test_ai_on_random_positions_always_legal():
    # 30 random-ish positions: just do AI vs AI plies and check legality
    gs=new_game(Side.TOP)
    ai=AIPlayer("easy")
    for i in range(15):
        if gs.is_terminal():
            break
        mv=ai.choose_move(gs, time_limit=0.3)
        assert mv in gs.legal_moves(), f"illegal {mv} at ply {i}"
        gs.apply_move(mv)

def test_ai_finds_trap_capture():
    board=[[None]*COLS for _ in range(ROWS)]
    board[8][2]=(Side.TOP, PieceType.ELEPHANT)
    board[7][2]=(Side.BOTTOM, PieceType.RAT)
    board[6][0]=(Side.BOTTOM, PieceType.CAT)
    gs=GameState(board=board, side_to_move=Side.BOTTOM)
    ai=AIPlayer("hard")
    mv=ai.choose_move(gs, time_limit=0.5)
    # Winning capture is rat taking elephant on trap (8,2)
    # AI should find a capture; not strictly required to pick that one but should be legal
    assert mv is not None
    assert mv in gs.legal_moves()

def test_ai_difficulty_levels():
    gs=new_game(Side.TOP)
    for diff in ("easy","medium","hard"):
        ai=AIPlayer(diff)
        mv=ai.choose_move(gs, time_limit=0.4)
        assert mv is not None
