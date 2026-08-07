"""Main window with controls, flip, first-player chooser, AI threading."""

from __future__ import annotations
from PySide6.QtWidgets import (
    QMainWindow, QWidget, QVBoxLayout, QHBoxLayout, QPushButton, QLabel,
    QComboBox, QCheckBox, QFrame, QApplication, QMessageBox, QDialog, QDialogButtonBox,
    QButtonGroup, QRadioButton
)
from PySide6.QtCore import Qt, QThread, Signal, QTimer, QSize
from PySide6.QtGui import QFont

from jungle.engine.game import GameState, new_game
from jungle.engine.pieces import Side, PieceType
from jungle.engine.board import ROWS, COLS
from jungle.config import GameConfig, FirstPlayer
from jungle.gui.board_widget import BoardWidget
from jungle.gui.theme import COLORS
from jungle.ai.ai_player import AIPlayer
from jungle.engine import rules

class AIThinkThread(QThread):
    resultReady = Signal(object)
    def __init__(self, game_state: GameState, difficulty: str):
        super().__init__()
        self.gs_copy = game_state.copy()
        self.difficulty = difficulty
        self._cancel = False

    def run(self):
        if self._cancel:
            return
        player = AIPlayer(self.difficulty)
        mv = player.choose_move(self.gs_copy)
        if not self._cancel:
            self.resultReady.emit(mv)

    def cancel(self):
        self._cancel=True

class NewGameDialog(QDialog):
    def __init__(self, parent=None, config: GameConfig|None=None):
        super().__init__(parent)
        self.setWindowTitle("New Game")
        layout = QVBoxLayout(self)
        title = QLabel("Choose who moves first")
        title.setStyleSheet(f"color: {COLORS['text_dark'].name()}; font-weight:600; font-size:14px;")
        layout.addWidget(title)

        self.human_first = QRadioButton("Human moves first")
        self.ai_first = QRadioButton("AI moves first")
        if config and config.first_player==FirstPlayer.AI:
            self.ai_first.setChecked(True)
        else:
            self.human_first.setChecked(True)
        layout.addWidget(self.human_first)
        layout.addWidget(self.ai_first)

        diff_label = QLabel("AI difficulty")
        diff_label.setStyleSheet(f"color:{COLORS['text_dark'].name()}; margin-top:8px;")
        layout.addWidget(diff_label)
        self.diff_combo = QComboBox()
        self.diff_combo.addItems(["easy","medium","hard"])
        if config:
            self.diff_combo.setCurrentText(config.ai_difficulty)
        layout.addWidget(self.diff_combo)

        # AI vs AI option
        self.ai_vs_ai_check = QCheckBox("AI vs AI (demo mode)")
        if config and config.ai_vs_ai:
            self.ai_vs_ai_check.setChecked(True)
        layout.addWidget(self.ai_vs_ai_check)

        btns = QDialogButtonBox(QDialogButtonBox.Ok | QDialogButtonBox.Cancel)
        btns.accepted.connect(self.accept)
        btns.rejected.connect(self.reject)
        layout.addWidget(btns)
        self.setFixedWidth(320)
        self.setStyleSheet(f"QDialog {{ background:{COLORS['panel_bg'].name()}; }}")

    def get_config(self, base: GameConfig) -> GameConfig:
        first = FirstPlayer.AI if self.ai_first.isChecked() else FirstPlayer.HUMAN
        diff = self.diff_combo.currentText()
        ai_vs_ai = self.ai_vs_ai_check.isChecked()
        return GameConfig(
            human_side=base.human_side,
            first_player=first,
            ai_difficulty=diff,
            flipped=base.flipped,
            ai_vs_ai=ai_vs_ai
        )

class MainWindow(QMainWindow):
    def __init__(self):
        super().__init__()
        self.setWindowTitle("Jungle — Dou Shou Qi")
        self.resize(900, 720)
        self.setMinimumSize(720, 600)

        # High DPI already handled via Qt attributes in app.py
        self.config = GameConfig()
        self.game_state: GameState | None = None
        self.ai_thread: AIThinkThread | None = None
        self.ai_vs_ai_timer = QTimer(self)
        self.ai_vs_ai_timer.setSingleShot(True)
        self.ai_vs_ai_timer.timeout.connect(self._ai_vs_ai_step)

        self._build_ui()
        self._new_game() # start initial game with default config

    def _build_ui(self):
        central = QWidget()
        central.setStyleSheet(f"background:{COLORS['panel_bg'].name()};")
        self.setCentralWidget(central)
        root = QHBoxLayout(central)
        root.setContentsMargins(12,12,12,12)
        root.setSpacing(12)

        # Left: board
        self.board_widget = BoardWidget()
        self.board_widget.moveRequested.connect(self._on_human_move)
        root.addWidget(self.board_widget, stretch=3)

        # Right: controls panel
        panel = QFrame()
        panel.setObjectName("panel")
        panel.setFixedWidth(260)
        panel.setStyleSheet(f"""
            #panel {{ background: white; border: 1px solid {COLORS['panel_border'].name()}; border-radius: 10px; }}
            QLabel {{ color: {COLORS['text_dark'].name()}; }}
            QPushButton {{ background: {COLORS['button_bg'].name()}; color: white; border: none; border-radius: 6px; padding: 9px 14px; font-weight:600; }}
            QPushButton:hover {{ background: {COLORS['button_hover'].name()}; }}
            QPushButton:pressed {{ background: {COLORS['den_bottom'].name()}; }}
            QComboBox {{ background: white; border: 1px solid {COLORS['panel_border'].name()}; border-radius:6px; padding:6px; }}
            QCheckBox {{ spacing:8px; }}
        """)
        pv = QVBoxLayout(panel)
        pv.setContentsMargins(14,16,14,16)
        pv.setSpacing(10)

        title = QLabel("Jungle")
        title.setStyleSheet(f"font-size: 22px; font-weight:800; color:{COLORS['den_bottom'].name()};")
        pv.addWidget(title)
        subtitle = QLabel("Dou Shou Qi — Human vs AI")
        subtitle.setStyleSheet(f"font-size:11px; color:{COLORS['text_dark'].name()}; opacity:0.7;")
        subtitle.setWordWrap(True)
        pv.addWidget(subtitle)

        # Divider
        line = QFrame()
        line.setFrameShape(QFrame.HLine)
        line.setStyleSheet(f"color:{COLORS['panel_border'].name()};")
        pv.addWidget(line)

        # Status
        self.status_label = QLabel("Turn: —")
        self.status_label.setStyleSheet(f"font-weight:600; padding:6px; background:{COLORS['land'].name()}; border-radius:6px;")
        pv.addWidget(self.status_label)

        self.info_label = QLabel("Select a piece to see legal moves.")
        self.info_label.setWordWrap(True)
        self.info_label.setStyleSheet(f"font-size:11px; color:{COLORS['text_dark'].name()}; background:{COLORS['panel_bg'].name()}; padding:8px; border-radius:6px;")
        pv.addWidget(self.info_label)

        # Controls
        self.new_btn = QPushButton("New Game…")
        self.new_btn.clicked.connect(self._on_new_game_clicked)
        pv.addWidget(self.new_btn)

        self.flip_btn = QPushButton("Flip Board  ↕")
        self.flip_btn.setCheckable(False)
        self.flip_btn.clicked.connect(self._on_flip)
        pv.addWidget(self.flip_btn)

        # Diff row
        diff_row = QHBoxLayout()
        diff_row.addWidget(QLabel("AI:"))
        self.diff_combo = QComboBox()
        self.diff_combo.addItems(["easy","medium","hard"])
        self.diff_combo.setCurrentText(self.config.ai_difficulty)
        self.diff_combo.currentTextChanged.connect(self._on_diff_changed)
        diff_row.addWidget(self.diff_combo)
        diff_row.addStretch()
        pv.addLayout(diff_row)

        # AI vs AI toggle display
        self.ai_vs_ai_check = QCheckBox("AI vs AI auto-play")
        self.ai_vs_ai_check.toggled.connect(self._on_ai_vs_ai_toggled)
        pv.addWidget(self.ai_vs_ai_check)

        # thinking indicator
        self.thinking_label = QLabel("")
        self.thinking_label.setStyleSheet(f"font-style:italic; color:{COLORS['river_dark'].name()};")
        pv.addWidget(self.thinking_label)

        pv.addStretch()

        # Captured area (simple)
        self.captured_label = QLabel("Captured: —")
        self.captured_label.setWordWrap(True)
        self.captured_label.setStyleSheet(f"font-size:11px; background:{COLORS['panel_bg'].name()}; padding:8px; border-radius:6px;")
        pv.addWidget(self.captured_label)

        # Help
        help_txt = QLabel("River: only Rat enters. Lion jumps H4 & V3, Tiger V3 only. Rat blocks jumps. Trapped = rank 0. Enter opponent's Den to win.")
        help_txt.setWordWrap(True)
        help_txt.setStyleSheet(f"font-size:10px; color:{COLORS['text_dark'].darker(110).name()};")
        pv.addWidget(help_txt)

        # Footer version
        ver = QLabel("v1.0  •  Human vs AI  •  Local play")
        ver.setStyleSheet("font-size:9px; color:#9ca3af;")
        pv.addWidget(ver)

        root.addWidget(panel)

    def _new_game(self, cfg: GameConfig|None=None):
        if cfg:
            self.config = cfg
        # Determine starting side
        # Human is BOTTOM (1), AI is TOP (0) by convention
        # But to allow Human to move first even though standard says TOP moves first, we override side_to_move
        # If Human first, side_to_move = human_side (BOTTOM), else AI side (TOP)
        self.ai_vs_ai_check.blockSignals(True)
        self.ai_vs_ai_check.setChecked(self.config.ai_vs_ai)
        self.ai_vs_ai_check.blockSignals(False)
        self.diff_combo.blockSignals(True)
        self.diff_combo.setCurrentText(self.config.ai_difficulty)
        self.diff_combo.blockSignals(False)

        # create game state
        # determine side_to_move based on first_player
        if self.config.first_player == FirstPlayer.HUMAN:
            first_side = Side(self.config.human_side)
        else:
            first_side = Side(1 - self.config.human_side)
        self.game_state = new_game(first_side)
        self.board_widget.set_game_state(self.game_state)
        self.board_widget.set_flipped(self.config.flipped)
        self._cancel_ai()
        self._update_status()
        self.thinking_label.setText("")
        # if AI is to move first, trigger AI
        self._maybe_trigger_ai()

    def _on_new_game_clicked(self):
        dlg = NewGameDialog(self, self.config)
        if dlg.exec() == QDialog.Accepted:
            new_cfg = dlg.get_config(self.config)
            self._new_game(new_cfg)

    def _on_flip(self):
        self.config.flipped = not self.config.flipped
        self.board_widget.set_flipped(self.config.flipped)
        self._update_status() # not needed but refresh

    def _on_diff_changed(self, txt):
        self.config.ai_difficulty = txt

    def _on_ai_vs_ai_toggled(self, checked):
        self.config.ai_vs_ai = checked
        if checked:
            # if AI vs AI enabled, ensure game starts and AI moves
            if self.game_state and not self.game_state.is_terminal():
                self._maybe_trigger_ai()
                # also schedule next
                if self.game_state.side_to_move is not None:
                    # will be handled by timer after each AI move
                    pass
        else:
            self.ai_vs_ai_timer.stop()

    def _maybe_trigger_ai(self):
        if self.game_state is None or self.game_state.is_terminal():
            self._check_game_over()
            return
        # Determine if current side is AI
        # Human side is config.human_side, AI is opposite
        # But in AI vs AI mode, both sides are AI
        is_ai_turn = False
        if self.config.ai_vs_ai:
            is_ai_turn = True
        else:
            is_ai_turn = (self.game_state.side_to_move != Side(self.config.human_side))
        if is_ai_turn:
            self._start_ai()

    def _start_ai(self):
        if self.game_state is None:
            return
        self._cancel_ai()
        self.info_label.setText("AI is thinking…")
        self.thinking_label.setText("● AI thinking…")
        self.status_label.setText(f"Turn: {'AI' if not self.config.ai_vs_ai else 'AI ('+self.game_state.side_to_move.name+')'}")
        # disable human input visually: board widget still allows clicks but we ignore? We'll just not process human moves while AI thinking.
        # Use thread
        self.ai_thread = AIThinkThread(self.game_state, self.config.ai_difficulty)
        self.ai_thread.resultReady.connect(self._on_ai_move)
        self.ai_thread.start()

    def _cancel_ai(self):
        if self.ai_thread and self.ai_thread.isRunning():
            self.ai_thread.cancel()
            self.ai_thread.wait(200)
        self.ai_thread=None

    def _on_human_move(self, move):
        if self.game_state is None:
            return
        # ignore if AI thinking or game over
        if self.ai_thread and self.ai_thread.isRunning():
            return
        if not self.config.ai_vs_ai and self.game_state.side_to_move != Side(self.config.human_side):
            self.info_label.setText("Not your turn — wait for AI.")
            return
        if self.game_state.is_terminal():
            return
        # double-check legality via engine
        if move not in self.game_state.legal_moves():
            self.info_label.setText("Illegal move.")
            return
        # apply
        is_cap = move.is_capture
        self.game_state.apply_move(move)
        self.board_widget.set_last_move(move)
        self.board_widget.set_game_state(self.game_state) # refresh selection cleared
        # feedback
        if is_cap:
            self.info_label.setText(f"Capture! {move.piece_type.name} takes on {chr(ord('a')+move.to_c)}{9-move.to_r}")
        else:
            self.info_label.setText(f"Moved {move.piece_type.name} to {chr(ord('a')+move.to_c)}{9-move.to_r}")
        if move.is_jump:
            self.info_label.setText(self.info_label.text() + "  (jump)")

        self._update_status()
        if self._check_game_over():
            return
        # AI reply
        if self.config.ai_vs_ai:
            self.ai_vs_ai_timer.start(450)
        else:
            self._maybe_trigger_ai()

    def _on_ai_move(self, move):
        self.thinking_label.setText("")
        if move is None:
            self.info_label.setText("AI has no moves.")
            self._check_game_over()
            return
        if self.game_state is None:
            return
        # validate
        if move not in self.game_state.legal_moves():
            # fallback: pick first legal
            legal = self.game_state.legal_moves()
            if not legal:
                self._check_game_over()
                return
            move = legal[0]
        self.game_state.apply_move(move)
        self.board_widget.set_last_move(move)
        self.board_widget.set_game_state(self.game_state)
        self.info_label.setText(f"AI moved {move.piece_type.name}  {chr(ord('a')+move.from_c)}{9-move.from_r} → {chr(ord('a')+move.to_c)}{9-move.to_r}" + (" (jump)" if move.is_jump else ""))
        self._update_status()
        if self._check_game_over():
            return
        # if AI vs AI, schedule next
        if self.config.ai_vs_ai:
            self.ai_vs_ai_timer.start(500)
        else:
            # if AI just moved, now human turn -> nothing
            pass

    def _ai_vs_ai_step(self):
        if self.config.ai_vs_ai and self.game_state and not self.game_state.is_terminal():
            self._maybe_trigger_ai()

    def _update_status(self):
        if self.game_state is None:
            return
        side_name = "Top (AI)" if self.game_state.side_to_move==Side.TOP else "Bottom (Human)"
        if self.config.ai_vs_ai:
            side_name = f"AI {self.game_state.side_to_move.name}"
        else:
            human = Side(self.config.human_side)
            side_name = "Human" if self.game_state.side_to_move==human else "AI"
        self.status_label.setText(f"Turn: {side_name}")
        # captured counts
        if self.game_state:
            top_cnt = self.game_state.piece_count(Side.TOP)
            bot_cnt = self.game_state.piece_count(Side.BOTTOM)
            self.captured_label.setText(f"Pieces — Top: {top_cnt}  Bottom: {bot_cnt}  |  Captured: {len(self.game_state.captured)}")
            # win check?
            # update window title with turn
            self.setWindowTitle(f"Jungle — Turn: {side_name}  {'(Flipped)' if self.config.flipped else ''}")

    def _check_game_over(self) -> bool:
        if self.game_state is None:
            return False
        winner = self.game_state.winner()
        if winner is not None:
            self._cancel_ai()
            self.ai_vs_ai_timer.stop()
            # Determine human vs AI win
            if self.config.ai_vs_ai:
                msg = f"Game Over — {winner.name} wins!"
            else:
                human_side = Side(self.config.human_side)
                if winner==human_side:
                    msg = "You win! 🎉"
                else:
                    msg = "AI wins — try again!"
            self.status_label.setText(msg)
            self.info_label.setText(msg + "  Click New Game to play again.")
            # also check den win vs elimination
            # show dialog
            box = QMessageBox(self)
            box.setWindowTitle("Game Over")
            box.setText(msg)
            detail = "A piece entered the opponent's den." if self._is_den_win() else "Opponent has no legal moves."
            box.setInformativeText(detail + "\n\nStart a new game?")
            box.setStandardButtons(QMessageBox.Yes | QMessageBox.No)
            box.setDefaultButton(QMessageBox.Yes)
            ret = box.exec()
            if ret==QMessageBox.Yes:
                self._new_game()
            return True
        return False

    def _is_den_win(self) -> bool:
        if self.game_state is None:
            return False
        # check if den occupied
        from jungle.engine.board import is_den
        # Top den (0,3) occupied by BOTTOM -> bottom win by den
        p = self.game_state.board[0][3]
        if p and p[0]==Side.BOTTOM:
            return True
        p = self.game_state.board[8][3]
        if p and p[0]==Side.TOP:
            return True
        return False

    def closeEvent(self, event):
        self._cancel_ai()
        self.ai_vs_ai_timer.stop()
        super().closeEvent(event)

    def resizeEvent(self, event):
        super().resizeEvent(event)
        # board widget will handle via layout
