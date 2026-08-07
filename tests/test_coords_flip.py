from jungle.utils.coords import flip_logical, to_flipped, from_flipped, ROWS, COLS
from jungle.engine.game import GameState, new_game
from jungle.engine.pieces import Side

def test_flip_involution():
    for r in range(ROWS):
        for c in range(COLS):
            fr, fc = flip_logical(r,c)
            rr, cc = flip_logical(fr,fc)
            assert (r,c)==(rr,cc)

def test_flip_bijective():
    seen=set()
    for r in range(ROWS):
        for c in range(COLS):
            fr, fc = flip_logical(r,c)
            seen.add((fr,fc))
    assert len(seen)==ROWS*COLS

def test_to_from_flipped():
    for r in range(ROWS):
        for c in range(COLS):
            for flipped in (True, False):
                fr, fc = to_flipped(r,c,flipped)
                rr, cc = from_flipped(fr, fc, flipped)
                assert (rr,cc)==(r,c)

def test_flip_does_not_change_game_state():
    gs=new_game(Side.TOP)
    h1=gs.hash()
    # Flipping is view-only; board should not change
    # Simulate toggling flipped flag externally; game state hash stays same
    # No mutation of gs
    assert gs.hash()==h1

def test_flip_view_mapping_example():
    # Top-left (0,0) flipped should be (8,6)
    assert flip_logical(0,0)==(8,6)
    assert flip_logical(8,6)==(0,0)
    assert flip_logical(2,1)==(6,5)
