from jungle.engine.board import ROWS, COLS
from jungle.engine.game import GameState, new_game
from jungle.engine.pieces import Side, PieceType

def test_starting_legal_moves():
    gs = new_game(Side.TOP)
    moves = gs.legal_moves()
    # At start, each side has 24? check >0
    assert len(moves) > 10
    # All moves should be from correct side
    for m in moves:
        assert m.side == Side.TOP

def test_own_den_blocked():
    board = [[None]*COLS for _ in range(ROWS)]
    board[0][2]=(Side.TOP, PieceType.LION)
    gs=GameState(board=board, side_to_move=Side.TOP)
    # lion at 0,2 adjacent to own den 0,3 -> should not have move to den
    assert all(not (m.to_r==0 and m.to_c==3) for m in gs.legal_moves_for(0,2))

def test_den_win():
    board=[[None]*COLS for _ in range(ROWS)]
    board[7][3]=(Side.TOP, PieceType.RAT)
    gs=GameState(board=board, side_to_move=Side.TOP)
    # rat at 7,3 can move to 8,3 den
    moves=gs.legal_moves_for(7,3)
    den_moves=[m for m in moves if m.to_r==8 and m.to_c==3]
    assert len(den_moves)==1
    gs.apply_move(den_moves[0])
    assert gs.winner()==Side.TOP

def test_trap_capture():
    board=[[None]*COLS for _ in range(ROWS)]
    # TOP elephant on BOTTOM trap (8,2) trapped, BOTTOM rat nearby can capture
    board[8][2]=(Side.TOP, PieceType.ELEPHANT)
    board[7][2]=(Side.BOTTOM, PieceType.RAT)
    gs=GameState(board=board, side_to_move=Side.BOTTOM)
    caps=[m for m in gs.legal_moves_for(7,2) if m.is_capture and m.to_r==8 and m.to_c==2]
    assert len(caps)==1

def test_elephant_cannot_capture_rat():
    board=[[None]*COLS for _ in range(ROWS)]
    board[2][2]=(Side.TOP, PieceType.ELEPHANT)
    board[2][3]=(Side.BOTTOM, PieceType.RAT)
    gs=GameState(board=board, side_to_move=Side.TOP)
    caps=[m for m in gs.legal_moves_for(2,2) if m.is_capture]
    assert caps==[]

def test_elephant_can_capture_trapped_rat():
    board=[[None]*COLS for _ in range(ROWS)]
    board[0][2]=(Side.BOTTOM, PieceType.RAT) # BOTTOM rat on TOP trap
    board[0][1]=(Side.TOP, PieceType.ELEPHANT)
    gs=GameState(board=board, side_to_move=Side.TOP)
    caps=[m for m in gs.legal_moves_for(0,1) if m.to_r==0 and m.to_c==2]
    assert len(caps)==1 and caps[0].is_capture

def test_rat_captures_elephant_from_land():
    board=[[None]*COLS for _ in range(ROWS)]
    board[2][2]=(Side.TOP, PieceType.RAT)
    board[2][3]=(Side.BOTTOM, PieceType.ELEPHANT)
    gs=GameState(board=board, side_to_move=Side.TOP)
    caps=[m for m in gs.legal_moves_for(2,2) if m.is_capture]
    assert len(caps)==1

def test_rat_in_water_cannot_capture_elephant():
    board=[[None]*COLS for _ in range(ROWS)]
    board[3][1]=(Side.TOP, PieceType.RAT) # in river
    board[2][1]=(Side.BOTTOM, PieceType.ELEPHANT)
    gs=GameState(board=board, side_to_move=Side.TOP)
    # rat water at 3,1 can move to 2,1 but not capture elephant?
    caps=[m for m in gs.legal_moves_for(3,1) if m.is_capture]
    assert caps==[]

def test_rat_water_invulnerable():
    board=[[None]*COLS for _ in range(ROWS)]
    board[3][1]=(Side.TOP, PieceType.RAT) # water
    board[2][1]=(Side.BOTTOM, PieceType.CAT)
    gs=GameState(board=board, side_to_move=Side.BOTTOM)
    # cat on land 2,1 should not be able to capture rat water 3,1
    moves=gs.legal_moves_for(2,1)
    assert all(not (m.to_r==3 and m.to_c==1) or not m.is_capture for m in moves)
    # verify no capture
    caps=[m for m in moves if m.is_capture and m.to_r==3 and m.to_c==1]
    assert caps==[]

def test_rat_water_vs_rat_water_capture():
    board=[[None]*COLS for _ in range(ROWS)]
    board[3][1]=(Side.TOP, PieceType.RAT)
    board[3][2]=(Side.BOTTOM, PieceType.RAT)
    gs=GameState(board=board, side_to_move=Side.TOP)
    caps=[m for m in gs.legal_moves_for(3,1) if m.is_capture]
    assert len(caps)==1 and caps[0].to_c==2

def test_only_rat_enters_river():
    board=[[None]*COLS for _ in range(ROWS)]
    board[2][1]=(Side.TOP, PieceType.CAT)
    gs=GameState(board=board, side_to_move=Side.TOP)
    # cat at 2,1 adjacent to river at 3,1 should not have move into river
    moves=gs.legal_moves_for(2,1)
    assert all(not (m.to_r==3 and m.to_c==1) for m in moves)
    # rat can
    board2=[[None]*COLS for _ in range(ROWS)]
    board2[2][1]=(Side.TOP, PieceType.RAT)
    gs2=GameState(board=board2, side_to_move=Side.TOP)
    assert any(m.to_r==3 and m.to_c==1 for m in gs2.legal_moves_for(2,1))

def test_no_legal_moves_loses():
    # Empty board for TOP, but BOTTOM has pieces -> TOP has no moves -> BOTTOM wins
    board=[[None]*COLS for _ in range(ROWS)]
    board[6][0]=(Side.BOTTOM, PieceType.RAT)
    gs=GameState(board=board, side_to_move=Side.TOP)
    assert gs.is_terminal()
    assert gs.winner()==Side.BOTTOM

def test_rat_in_water_cannot_capture_rat_on_land():
    board=[[None]*COLS for _ in range(ROWS)]
    board[3][1]=(Side.TOP, PieceType.RAT) # water
    board[3][0]=(Side.BOTTOM, PieceType.RAT) # land
    gs=GameState(board=board, side_to_move=Side.TOP)
    caps=[m for m in gs.legal_moves_for(3,1) if m.is_capture]
    assert caps==[]
    # swimming and coming ashore quietly are still legal
    quiet={(m.to_r, m.to_c) for m in gs.legal_moves_for(3,1) if not m.is_capture}
    assert quiet=={(2,1),(4,1),(3,2)}

def test_rat_on_land_cannot_capture_rat_in_water():
    board=[[None]*COLS for _ in range(ROWS)]
    board[3][0]=(Side.BOTTOM, PieceType.RAT) # land
    board[3][1]=(Side.TOP, PieceType.RAT) # water
    gs=GameState(board=board, side_to_move=Side.BOTTOM)
    caps=[m for m in gs.legal_moves_for(3,0) if m.is_capture]
    assert caps==[]
