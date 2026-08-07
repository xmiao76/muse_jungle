"""Application entry point."""

from __future__ import annotations
import sys
import argparse
from PySide6.QtWidgets import QApplication
from PySide6.QtCore import Qt
from PySide6.QtGui import QIcon

from jungle.gui.main_window import MainWindow

def create_app(argv=None):
    # High DPI flags - must be set before QApplication creation
    # Qt6 enables high DPI by default, but set rounding policy explicitly
    QApplication.setHighDpiScaleFactorRoundingPolicy(Qt.HighDpiScaleFactorRoundingPolicy.PassThrough)
    app = QApplication(argv if argv is not None else sys.argv)
    app.setApplicationName("Jungle Dou Shou Qi")
    app.setApplicationVersion("1.0.0")
    app.setOrganizationName("JungleGame")
    # app icon if exists
    return app

def main(argv=None):
    parser = argparse.ArgumentParser(description="Jungle Dou Shou Qi")
    parser.add_argument("--smoke", action="store_true", help="headless smoke test: AI vs AI 20 plies then exit 0")
    parser.add_argument("--version", action="store_true", help="print version")
    args = parser.parse_args(argv if argv is not None else sys.argv[1:])

    if args.version:
        from jungle import __version__
        print(__version__)
        return 0

    if args.smoke:
        # headless AI vs AI without GUI
        from jungle.engine.game import new_game
        from jungle.engine.pieces import Side
        from jungle.ai.ai_player import AIPlayer
        gs = new_game(Side.TOP)
        ai = AIPlayer("medium")
        print("Smoke: AI vs AI 20 plies")
        for i in range(20):
            if gs.is_terminal():
                print(f"Terminal at ply {i}, winner {gs.winner()}")
                break
            mv = ai.choose_move(gs, time_limit=0.5)
            if mv is None:
                print(f"No moves at ply {i}")
                break
            print(f"Ply {i}: {mv}")
            gs.apply_move(mv)
        else:
            print("Smoke completed 20 plies without terminal")
        print("SMOKE OK")
        return 0

    app = create_app(sys.argv)
    win = MainWindow()
    win.show()
    return app.exec()

if __name__ == "__main__":
    sys.exit(main())
