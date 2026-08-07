import pytest

# These tests are headless and do not require showing a window.
# They verify view-only flip and board widget coordinate logic where possible.
# If PySide6 is not installed or offscreen fails, skip.

pytest.importorskip("PySide6")

from PySide6.QtWidgets import QApplication
from jungle.gui.board_widget import BoardWidget
from jungle.engine.game import new_game
from jungle.engine.pieces import Side
from jungle.utils.coords import flip_logical
from jungle.engine.board import ROWS, COLS

def get_app():
    app = QApplication.instance()
    if app is None:
        app = QApplication([])
    return app

def test_board_widget_flip_does_not_mutate_state():
    app=get_app()
    w=BoardWidget()
    gs=new_game(Side.TOP)
    h0=gs.hash()
    w.set_game_state(gs)
    w.set_flipped(True)
    # Game state unchanged after view flip
    assert gs.hash()==h0
    w.set_flipped(False)
    assert gs.hash()==h0

def test_board_widget_logical_to_display():
    app=get_app()
    w=BoardWidget()
    w.flipped=False
    assert w._logical_to_display(0,0)==(0,0)
    w.flipped=True
    assert w._logical_to_display(0,0)==(8,6)
    assert w._logical_to_display(8,6)==(0,0)

def test_board_widget_selection_and_legal():
    app=get_app()
    w=BoardWidget()
    gs=new_game(Side.TOP)
    w.set_game_state(gs)
    # initially no selection
    assert w.selected is None
    # simulate selecting lion at 0,0: set manually and generate legal
    from jungle.engine import rules
    moves=rules.generate_moves(gs.board, gs.side_to_move)
    # find lion moves
    lion_moves=[m for m in moves if m.from_r==0 and m.from_c==0]
    w.selected=(0,0)
    w.legal_moves=lion_moves
    assert len(w.legal_moves)>=1

def test_board_rect_aspect():
    app=get_app()
    w=BoardWidget()
    w.resize(700,700)
    br=w._board_rect()
    # board rect should preserve 7:9 aspect roughly
    ratio=br.width()/br.height()
    expected=7/9
    assert abs(ratio-expected) < 0.05
