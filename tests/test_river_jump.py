from jungle.engine.board import ROWS, COLS
from jungle.engine.game import GameState
from jungle.engine.pieces import Side, PieceType

def test_lion_horizontal_jump():
    # Lion north-south 4 rows
    board=[[None]*COLS for _ in range(ROWS)]
    board[2][1]=(Side.TOP, PieceType.LION)
    gs=GameState(board=board, side_to_move=Side.TOP)
    jumps=[m for m in gs.legal_moves_for(2,1) if m.is_jump]
    assert any(m.to_r==6 and m.to_c==1 for m in jumps)

def test_lion_vertical_jump():
    # Lion east-west 3 cols
    board=[[None]*COLS for _ in range(ROWS)]
    board[3][0]=(Side.TOP, PieceType.LION)
    gs=GameState(board=board, side_to_move=Side.TOP)
    jumps=[m for m in gs.legal_moves_for(3,0) if m.is_jump]
    assert any(m.to_r==3 and m.to_c==3 for m in jumps)

def test_tiger_vertical_jump():
    board=[[None]*COLS for _ in range(ROWS)]
    board[3][0]=(Side.TOP, PieceType.TIGER)
    gs=GameState(board=board, side_to_move=Side.TOP)
    jumps=[m for m in gs.legal_moves_for(3,0) if m.is_jump]
    assert any(m.to_r==3 and m.to_c==3 for m in jumps)

def test_tiger_no_horizontal_jump():
    board=[[None]*COLS for _ in range(ROWS)]
    board[2][1]=(Side.TOP, PieceType.TIGER)
    gs=GameState(board=board, side_to_move=Side.TOP)
    jumps=[m for m in gs.legal_moves_for(2,1) if m.is_jump]
    # Tiger at 2,1 should have no jump 2,1->6,1 (north-south)
    assert not any(m.to_r==6 and m.to_c==1 for m in jumps)

def test_rat_blocks_lion_horizontal():
    board=[[None]*COLS for _ in range(ROWS)]
    board[2][1]=(Side.TOP, PieceType.LION)
    board[4][1]=(Side.BOTTOM, PieceType.RAT) # rat in middle of river blocks
    gs=GameState(board=board, side_to_move=Side.TOP)
    jumps=[m for m in gs.legal_moves_for(2,1) if m.is_jump and m.to_r==6]
    assert jumps==[]

def test_rat_blocks_tiger_vertical():
    board=[[None]*COLS for _ in range(ROWS)]
    board[3][0]=(Side.TOP, PieceType.TIGER)
    board[3][1]=(Side.BOTTOM, PieceType.RAT) # river
    gs=GameState(board=board, side_to_move=Side.TOP)
    jumps=[m for m in gs.legal_moves_for(3,0) if m.is_jump]
    assert jumps==[]

def test_rat_blocks_lion_vertical():
    board=[[None]*COLS for _ in range(ROWS)]
    board[3][0]=(Side.TOP, PieceType.LION)
    board[3][1]=(Side.TOP, PieceType.RAT)
    gs=GameState(board=board, side_to_move=Side.TOP)
    jumps=[m for m in gs.legal_moves_for(3,0) if m.is_jump]
    assert jumps==[]

def test_jump_capture_respects_rank():
    board=[[None]*COLS for _ in range(ROWS)]
    board[3][0]=(Side.TOP, PieceType.LION)
    board[3][3]=(Side.BOTTOM, PieceType.ELEPHANT) # lion 7 vs elephant 8 -> cannot capture
    gs=GameState(board=board, side_to_move=Side.TOP)
    caps=[m for m in gs.legal_moves_for(3,0) if m.is_capture and m.is_jump]
    assert caps==[]
    # but vs rat can
    board[3][3]=(Side.BOTTOM, PieceType.RAT)
    gs2=GameState(board=board, side_to_move=Side.TOP)
    caps2=[m for m in gs2.legal_moves_for(3,0) if m.is_capture and m.is_jump]
    assert len(caps2)==1

def test_jump_not_blocked_by_non_rat():
    board=[[None]*COLS for _ in range(ROWS)]
    board[2][1]=(Side.TOP, PieceType.LION)
    # Place non-rat in river? But only rat can be in river per rules, so board invalid but test that lion jump blocked only by rat, not other piece which can't be there.
    # Still, if some piece could be in river (e.g., via bug), only rat should block per spec, but our code blocks only rat.
    # So place cat in river via manual board (illegal but for test)
    board[4][1]=(Side.BOTTOM, PieceType.CAT)
    gs=GameState(board=board, side_to_move=Side.TOP)
    jumps=[m for m in gs.legal_moves_for(2,1) if m.is_jump and m.to_r==6]
    # Should still be blocked? No, only rat blocks, so cat should NOT block
    assert any(m.to_r==6 for m in jumps)
