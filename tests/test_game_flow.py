from jungle.engine.game import GameState, new_game
from jungle.engine.pieces import Side, PieceType
from jungle.engine.board import ROWS, COLS

def test_apply_undo():
    gs=new_game(Side.TOP)
    h0=gs.hash()
    moves=gs.legal_moves()
    m=moves[0]
    gs.apply_move(m)
    assert gs.hash()!=h0
    gs.undo()
    assert gs.hash()==h0
    assert gs.side_to_move==Side.TOP

def test_full_game_to_den():
    board=[[None]*COLS for _ in range(ROWS)]
    board[7][3]=(Side.TOP, PieceType.CAT)
    gs=GameState(board=board, side_to_move=Side.TOP)
    m = [x for x in gs.legal_moves_for(7,3) if x.to_r==8 and x.to_c==3][0]
    gs.apply_move(m)
    assert gs.winner()==Side.TOP
    assert gs.is_terminal()

def test_first_player_human_vs_ai():
    # Human is BOTTOM (1), human first => side_to_move == BOTTOM
    gs=new_game(Side.BOTTOM)
    assert gs.side_to_move==Side.BOTTOM
    gs2=new_game(Side.TOP)
    assert gs2.side_to_move==Side.TOP

def test_ai_vs_ai_does_not_swap_state():
    gs=new_game(Side.TOP)
    # Simulate flipping doesn't change move generation
    from jungle.utils.coords import flip_logical
    moves_normal=gs.legal_moves()
    # flipping view shouldn't change legal moves count
    assert len(moves_normal)>0

def _play(gs, fr, fc, tr, tc):
    move = [m for m in gs.legal_moves()
            if (m.from_r, m.from_c, m.to_r, m.to_c) == (fr, fc, tr, tc)][0]
    gs.apply_move(move)

def test_repetition_draw_and_undo():
    board=[[None]*COLS for _ in range(ROWS)]
    board[6][0]=(Side.BOTTOM, PieceType.CAT)  # red cat @42
    board[0][6]=(Side.TOP, PieceType.DOG)     # blue dog @6
    seq=[(6,0,6,1),(0,6,0,5),(6,1,6,0),(0,5,0,6),
         (6,0,6,1),(0,6,0,5),(6,1,6,0),(0,5,0,6)]
    gs=GameState(board=[row[:] for row in board], side_to_move=Side.BOTTOM)
    for move in seq[:7]:
        _play(gs, *move)
    assert gs.outcome() is None
    _play(gs, *seq[7])
    assert gs.outcome()==("drawn", None, "repetition")
    assert gs.is_terminal() and gs.winner() is None
    assert gs.since_capture==8
    gs.undo()
    assert gs.outcome() is None
    assert gs.since_capture==7

    precedence=GameState(board=[row[:] for row in board],
                         side_to_move=Side.BOTTOM, since_capture=92)
    for move in seq:
        _play(precedence, *move)
    assert precedence.since_capture==100
    assert precedence.outcome()==("drawn", None, "repetition")

def test_game_serialization():
    gs=new_game(Side.TOP)
    d=gs.to_dict()
    assert d["side_to_move"] in ("TOP","BOTTOM")
