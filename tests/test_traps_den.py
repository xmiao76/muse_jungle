from jungle.engine.board import ROWS, COLS, TERRAIN, Terrain
from jungle.engine.game import GameState
from jungle.engine.pieces import Side, PieceType

def test_traps_locations():
    traps=[(r,c) for r in range(ROWS) for c in range(COLS) if TERRAIN[r][c]==Terrain.TRAP]
    assert set(traps)=={(0,2),(0,4),(1,3),(8,2),(8,4),(7,3)}

def test_den_locations():
    assert TERRAIN[0][3]==Terrain.DEN
    assert TERRAIN[8][3]==Terrain.DEN

def test_trap_rank_reduction():
    board=[[None]*COLS for _ in range(ROWS)]
    board[8][2]=(Side.TOP, PieceType.ELEPHANT) # TOP on BOTTOM trap
    board[7][1]=(Side.BOTTOM, PieceType.RAT)
    board[7][3]=(Side.BOTTOM, PieceType.CAT) # also nearby?
    gs=GameState(board=board, side_to_move=Side.BOTTOM)
    # rat at 7,1 can go to 8,1 then 8,2 capture
    # but directly rat at 7,2 can capture elephant at 8,2 (adjacent)
    board2=[[None]*COLS for _ in range(ROWS)]
    board2[8][2]=(Side.TOP, PieceType.ELEPHANT)
    board2[7][2]=(Side.BOTTOM, PieceType.RAT)
    gs2=GameState(board=board2, side_to_move=Side.BOTTOM)
    assert any(m.is_capture and m.to_r==8 and m.to_c==2 for m in gs2.legal_moves_for(7,2))

def test_own_trap_no_penalty():
    board=[[None]*COLS for _ in range(ROWS)]
    board[0][2]=(Side.TOP, PieceType.RAT) # TOP on own trap (0,2 belongs to TOP)
    board[0][1]=(Side.BOTTOM, PieceType.ELEPHANT) # elephant adjacent on land
    # Actually need to test that TOP rat on own trap still captures elephant?
    # Rat vs elephant: rat can capture elephant from land (own trap is land-like, still land)
    board3=[[None]*COLS for _ in range(ROWS)]
    board3[0][2]=(Side.TOP, PieceType.RAT) # on own trap
    board3[0][1]=(Side.BOTTOM, PieceType.ELEPHANT)
    gs=GameState(board=board3, side_to_move=Side.TOP)
    # rat at 0,2 (own trap) should still be able to capture elephant at 0,1
    moves=gs.legal_moves_for(0,2)
    assert any(m.is_capture and m.to_r==0 and m.to_c==1 for m in moves)

def test_den_block_own():
    board=[[None]*COLS for _ in range(ROWS)]
    board[0][2]=(Side.TOP, PieceType.RAT)
    gs=GameState(board=board, side_to_move=Side.TOP)
    assert not any(m.to_r==0 and m.to_c==3 for m in gs.legal_moves_for(0,2))
