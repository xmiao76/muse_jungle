from jungle.engine.board import TERRAIN, Terrain, ROWS, COLS, INITIAL_POSITIONS
from jungle.engine.pieces import Side, PieceType

def test_dimensions():
    assert ROWS == 9
    assert COLS == 7
    assert len(TERRAIN) == 9
    assert len(TERRAIN[0]) == 7

def test_river_positions():
    # Rivers at 2 blocks 2x3
    rivers = [(r,c) for r in range(ROWS) for c in range(COLS) if TERRAIN[r][c]==Terrain.RIVER]
    assert len(rivers)==12
    assert (3,1) in rivers and (5,2) in rivers
    assert (3,4) in rivers and (5,5) in rivers

def test_den_traps():
    assert TERRAIN[0][3]==Terrain.DEN
    assert TERRAIN[8][3]==Terrain.DEN
    traps = [(r,c) for r in range(ROWS) for c in range(COLS) if TERRAIN[r][c]==Terrain.TRAP]
    assert len(traps)==6
    assert (0,2) in traps and (1,3) in traps
    assert (8,2) in traps and (7,3) in traps

def test_initial_positions_count():
    assert len(INITIAL_POSITIONS)==16

def test_initial_board_no_overlap_with_special():
    # No piece starts on river, den, or trap? Actually traps are at den surroundings, should be empty
    for (r,c), _ in INITIAL_POSITIONS.items():
        assert TERRAIN[r][c]==Terrain.LAND, f"piece at {(r,c)} on {TERRAIN[r][c]}"

def test_rotational_symmetry():
    # For each TOP piece, there is a BOTTOM piece rotated 180
    for (r,c),(side,pt) in INITIAL_POSITIONS.items():
        if side==Side.TOP:
            rr, cc = 8-r, 6-c
            assert (rr,cc) in INITIAL_POSITIONS
            s2, pt2 = INITIAL_POSITIONS[(rr,cc)]
            assert s2==Side.BOTTOM
            assert pt2==pt
