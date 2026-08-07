"""Board widget - custom painted, handles selection, DPI, flip (view-only), resize."""

from __future__ import annotations
from PySide6.QtWidgets import QWidget, QSizePolicy
from PySide6.QtCore import Qt, Signal, QRect, QPoint, QSize
from PySide6.QtGui import QPainter, QColor, QPen, QBrush, QFont, QFontMetrics, QPolygon

from jungle.engine.board import ROWS, COLS, TERRAIN, Terrain, is_river, is_trap, is_den, den_owner, trap_owner
from jungle.engine.pieces import Side, PieceType
from jungle.engine.game import GameState
from jungle.engine.move import Move
from jungle.gui.theme import COLORS
from jungle.gui.assets import draw_piece
from jungle.utils.coords import flip_logical

class BoardWidget(QWidget):
    squareClicked = Signal(int, int) # logical r,c
    moveRequested = Signal(object) # Move

    def __init__(self, parent=None):
        super().__init__(parent)
        self.game_state: GameState | None = None
        self.flipped: bool = False
        self.selected: tuple[int,int] | None = None
        self.legal_moves: list[Move] = []
        self.last_move: Move | None = None
        self.hover_pos: tuple[int,int] | None = None
        self.setMouseTracking(True)
        self.setMinimumSize(360, 460)
        self.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Expanding)
        # For HiDPI smooth
        self.setAttribute(Qt.WidgetAttribute.WA_OpaquePaintEvent, False)

    def sizeHint(self):
        return QSize(460, 590)

    def minimumSizeHint(self):
        return QSize(320, 420)

    def heightForWidth(self, w):
        # keep 7:9 aspect + padding
        return int(w * 9 / 7 + 20)

    def set_game_state(self, gs: GameState):
        self.game_state = gs
        self.selected = None
        self.legal_moves = []
        self.last_move = gs.move_stack[-1] if gs.move_stack else None
        self.update()

    def set_flipped(self, flipped: bool):
        self.flipped = flipped
        self.update()

    def set_last_move(self, mv: Move | None):
        self.last_move = mv
        self.update()

    def _logical_to_display(self, r,c):
        if self.flipped:
            return (ROWS-1-r, COLS-1-c)
        return (r,c)

    def _display_to_logical(self, dr, dc):
        if self.flipped:
            return (ROWS-1-dr, COLS-1-dc)
        return (dr, dc)

    def _board_rect(self) -> QRect:
        # centered, keep aspect, with extra margin for outside coordinate labels
        w = self.width()
        h = self.height()
        pad_left = 18
        pad_right = 10
        pad_top = 10
        pad_bottom = 18
        avail_w = w - pad_left - pad_right
        avail_h = h - pad_top - pad_bottom
        # aspect 7 cols : 9 rows (width : height)
        cell_w = avail_w / COLS
        cell_h = avail_h / ROWS
        cell = min(cell_w, cell_h)
        board_w = cell * COLS
        board_h = cell * ROWS
        x = pad_left + (avail_w - board_w)/2
        y = pad_top + (avail_h - board_h)/2
        return QRect(int(x), int(y), int(board_w), int(board_h))

    def _cell_rect(self, display_r, display_c, board_rect: QRect):
        cell_w = board_rect.width() / COLS
        cell_h = board_rect.height() / ROWS
        x = board_rect.x() + display_c * cell_w
        y = board_rect.y() + display_r * cell_h
        return QRect(int(x), int(y), int(cell_w), int(cell_h))

    def _pos_to_cell(self, pos: QPoint):
        br = self._board_rect()
        if not br.contains(pos):
            return None
        cell_w = br.width() / COLS
        cell_h = br.height() / ROWS
        dc = int((pos.x() - br.x()) // cell_w)
        dr = int((pos.y() - br.y()) // cell_h)
        if 0<=dr<ROWS and 0<=dc<COLS:
            lr, lc = self._display_to_logical(dr, dc)
            return (lr, lc, dr, dc)
        return None

    def paintEvent(self, event):
        painter = QPainter(self)
        painter.setRenderHint(QPainter.Antialiasing, True)
        # warm page background — not cream #faf8f4 (AI tell), use panel_bg which is faint warm
        painter.fillRect(self.rect(), COLORS["panel_bg"])
        br = self._board_rect()
        # outer wood frame + soft shadow — more polished than flat shadow
        painter.setPen(Qt.NoPen)
        # shadow
        painter.setBrush(COLORS["shadow_soft"])
        painter.drawRoundedRect(br.adjusted(3,3,3,3), 8, 8)
        # wood frame
        frame = br.adjusted(-4,-4,4,4)
        painter.setBrush(QColor("#5b4630"))
        painter.setPen(QPen(COLORS["grid_outer"], 2))
        painter.drawRoundedRect(frame, 9, 9)
        # inner bevel
        painter.setBrush(Qt.NoBrush)
        painter.setPen(QPen(QColor(255,255,255, 55), 1.2))
        painter.drawRoundedRect(frame.adjusted(1,1,-1,-1), 8, 8)
        # board base
        painter.setBrush(COLORS["land"])
        painter.setPen(QPen(COLORS["grid"], 1.6))
        painter.drawRoundedRect(br, 7, 7)

        # draw cells — polished terrain
        for r in range(ROWS):
            for c in range(COLS):
                dr, dc = self._logical_to_display(r,c)
                cell = self._cell_rect(dr, dc, br)
                terr = TERRAIN[r][c]
                if terr == Terrain.RIVER:
                    # river: deeper teal with highlight band and layered waves
                    painter.fillRect(cell, COLORS["river"])
                    # subtle inner highlight at top edge of each river cell (water sheen)
                    painter.fillRect(QRect(cell.x(), cell.y(), cell.width(), max(2, cell.height()//9)), COLORS["river_highlight"])
                    # darker bottom edge
                    painter.fillRect(QRect(cell.x(), cell.bottom()- max(2, cell.height()//10), cell.width(), max(2, cell.height()//10)), COLORS["river_dark"])
                    # two wavy lines + a middle faint ripple
                    painter.setPen(QPen(COLORS["river_wave"], 1.35, Qt.SolidLine, Qt.RoundCap))
                    # tune wave count by cell size
                    for frac in (0.28, 0.52, 0.74):
                        yy = cell.y() + cell.height()*frac
                        # draw a 3-segment wave
                        x0, x1 = cell.x()+ cell.width()*0.08, cell.x()+ cell.width()*0.92
                        xm = (x0+x1)/2
                        painter.drawLine(QPoint(int(x0), int(yy)), QPoint(int(xm - cell.width()*0.14), int(yy - cell.height()*0.08)))
                        painter.drawLine(QPoint(int(xm - cell.width()*0.14), int(yy - cell.height()*0.08)), QPoint(int(xm + cell.width()*0.14), int(yy + cell.height()*0.08)))
                        painter.drawLine(QPoint(int(xm + cell.width()*0.14), int(yy + cell.height()*0.08)), QPoint(int(x1), int(yy)))
                    # faint river label watermark — Chinese 河, very low alpha, to signal water without placeholder text
                    painter.setPen(QColor(255,255,255, 28))
                    painter.setFont(QFont("Segoe UI", max(9, int(cell.height()*0.32)), QFont.DemiBold))
                    painter.drawText(cell, Qt.AlignCenter, "≋")
                    painter.setPen(Qt.NoPen)
                elif terr == Terrain.DEN:
                    owner = den_owner(r,c)
                    # den: rich forest with gold crown, not flat green
                    base = COLORS["den_top"] if owner==Side.TOP else COLORS["den_bottom"]
                    painter.fillRect(cell, base)
                    # inner darker inset
                    painter.setPen(QPen(COLORS["grid_outer"], 1.0))
                    painter.setBrush(QColor(0,0,0,18))
                    painter.drawRect(cell.adjusted(1,1,-1,-1))
                    # crown / lair icon — simple but polished: circle with jewels
                    cx = cell.center().x()
                    cy = cell.center().y()
                    # crown base ellipse
                    painter.setBrush(COLORS["den_crown"])
                    painter.setPen(QPen(QColor("#8a6a12"), 1.1))
                    cr = min(cell.width(), cell.height())*0.28
                    painter.drawEllipse(int(cx - cr), int(cy - cr*0.72), int(cr*2), int(cr*1.35))
                    # jewels
                    painter.setBrush(QColor("#fff8d6"))
                    painter.setPen(Qt.NoPen)
                    jr = cr*0.18
                    for dx in (-cr*0.55, 0, cr*0.55):
                        painter.drawEllipse(int(cx+dx - jr), int(cy - jr*0.55), int(jr*2), int(jr*2))
                    # small DEN label below crown — 6pt, letter-spaced, not a placeholder X
                    painter.setPen(QColor(255,255,255, 190))
                    f = QFont("Segoe UI", max(6, int(cell.height()*0.14)), QFont.DemiBold)
                    f.setLetterSpacing(QFont.AbsoluteSpacing, 0.7)
                    painter.setFont(f)
                    painter.drawText(QRect(cell.x(), int(cy+cr*0.72), cell.width(), int(cell.height()*0.22)), Qt.AlignHCenter|Qt.AlignTop, "DEN")
                    painter.setPen(Qt.NoPen)
                    painter.setBrush(Qt.NoBrush)
                elif terr == Terrain.TRAP:
                    # trap: terracotta pit with hatch lines and spiked border, clearly different from land
                    painter.fillRect(cell, COLORS["land"])
                    # inset pit
                    pit = cell.adjusted(3,3,-3,-3)
                    painter.setBrush(COLORS["trap"])
                    painter.setPen(QPen(COLORS["trap_dark"], 1.4))
                    painter.drawRoundedRect(pit, 4, 4)
                    # hatch lines (diagonal)
                    painter.setPen(QPen(COLORS["trap_hatch"], 1.0, Qt.SolidLine, Qt.RoundCap))
                    # two diagonal lines inside pit
                    painter.drawLine(pit.topLeft(), pit.bottomRight())
                    painter.drawLine(QPoint(pit.right(), pit.top()), QPoint(pit.left(), pit.bottom()))
                    # inner dark X for teeth
                    painter.setPen(QPen(QColor("#5a1e0a"), 1.3))
                    m = pit.width()*0.22
                    cx, cy = pit.center().x(), pit.center().y()
                    painter.drawLine(int(cx - m), int(cy - m), int(cx + m), int(cy + m))
                    painter.drawLine(int(cx - m), int(cy + m), int(cx + m), int(cy - m))
                    # outer spiked border dots
                    painter.setBrush(COLORS["trap_dark"])
                    painter.setPen(Qt.NoPen)
                    drad = max(2, int(cell.width()*0.045))
                    for (x,y) in [(pit.left()+drad, pit.top()+drad), (pit.right()-drad, pit.top()+drad), (pit.left()+drad, pit.bottom()-drad), (pit.right()-drad, pit.bottom()-drad)]:
                        painter.drawEllipse(int(x-drad), int(y-drad), int(drad*2), int(drad*2))
                    painter.setPen(Qt.NoPen)
                    painter.setBrush(Qt.NoBrush)
                else:
                    # land — subtle checker with very low contrast + faint dot texture, not stark
                    is_alt = (r+c)%2==0
                    col = COLORS["land"] if not is_alt else COLORS["land_alt"]
                    painter.fillRect(cell, col)
                    # faint dot texture on alt cells for polish
                    if is_alt:
                        painter.setPen(QColor(0,0,0, 10))
                        # one tiny dot at center of alt land
                        painter.drawPoint(cell.center())
                        painter.setPen(Qt.NoPen)

        # grid lines (thin inner)
        painter.setPen(QPen(COLORS["grid_light"], 1))
        for r in range(ROWS+1):
            y = br.y() + br.height()* r/ROWS
            painter.drawLine(int(br.x()), int(y), int(br.right()), int(y))
        for c in range(COLS+1):
            x = br.x() + br.width()* c/COLS
            painter.drawLine(int(x), int(br.y()), int(x), int(br.bottom()))

        # highlight last move — soft gold wash + dashed border
        if self.last_move:
            for (rr,cc) in [(self.last_move.from_r, self.last_move.from_c), (self.last_move.to_r, self.last_move.to_c)]:
                dr, dc = self._logical_to_display(rr,cc)
                cell = self._cell_rect(dr, dc, br)
                painter.fillRect(cell, COLORS["last_move"])
                painter.setPen(QPen(QColor("#d8a60a"), 1.6, Qt.DashLine))
                painter.setBrush(Qt.NoBrush)
                painter.drawRoundedRect(cell.adjusted(1,1,-1,-1), 4, 4)
                painter.setPen(Qt.NoPen)
                painter.setBrush(Qt.NoBrush)

        # hover — very subtle, only on empty/own pieces
        if self.hover_pos and self.game_state:
            hr, hc = self.hover_pos
            dr, dc = self._logical_to_display(hr,hc)
            cell = self._cell_rect(dr, dc, br)
            painter.fillRect(cell, COLORS["hover"])
            # thin inner stroke for hover
            painter.setPen(QPen(QColor(255,255,255, 90), 1))
            painter.setBrush(Qt.NoBrush)
            painter.drawRoundedRect(cell.adjusted(1,1,-1,-1), 4, 4)
            painter.setPen(Qt.NoPen)

        # selection highlight — gold border + corner brackets, not just a flat rect
        if self.selected:
            sr, sc = self.selected
            dr, dc = self._logical_to_display(sr, sc)
            cell = self._cell_rect(dr, dc, br)
            # outer gold
            painter.setBrush(Qt.NoBrush)
            painter.setPen(QPen(COLORS["selection"], 2.8))
            painter.drawRoundedRect(cell.adjusted(1,1,-1,-1), 5, 5)
            # inner white thin
            painter.setPen(QPen(QColor(255,255,255, 180), 1))
            painter.drawRoundedRect(cell.adjusted(3,3,-3,-3), 4, 4)
            # corner brackets — 4 L shapes
            bw = max(6, int(cell.width()*0.18))
            bh = max(6, int(cell.height()*0.18))
            painter.setPen(QPen(COLORS["selection"], 2.2))
            # top-left
            painter.drawLine(cell.left()+2, cell.top()+2, cell.left()+2+bw, cell.top()+2)
            painter.drawLine(cell.left()+2, cell.top()+2, cell.left()+2, cell.top()+2+bh)
            # top-right
            painter.drawLine(cell.right()-2, cell.top()+2, cell.right()-2-bw, cell.top()+2)
            painter.drawLine(cell.right()-2, cell.top()+2, cell.right()-2, cell.top()+2+bh)
            # bottom-left
            painter.drawLine(cell.left()+2, cell.bottom()-2, cell.left()+2+bw, cell.bottom()-2)
            painter.drawLine(cell.left()+2, cell.bottom()-2, cell.left()+2, cell.bottom()-2-bh)
            # bottom-right
            painter.drawLine(cell.right()-2, cell.bottom()-2, cell.right()-2-bw, cell.bottom()-2)
            painter.drawLine(cell.right()-2, cell.bottom()-2, cell.right()-2, cell.bottom()-2-bh)
            painter.setPen(Qt.NoPen)

        # legal move indicators — polished, not flat dots
        for mv in self.legal_moves:
            dr, dc = self._logical_to_display(mv.to_r, mv.to_c)
            cell = self._cell_rect(dr, dc, br)
            cx = cell.center().x()
            cy = cell.center().y()
            is_cap = mv.is_capture
            if is_cap:
                # capture: outer ring + inner soft fill + subtle X
                rad_outer = min(cell.width(), cell.height())*0.32
                rad_inner = rad_outer*0.58
                painter.setBrush(COLORS["legal_capture_inner"])
                painter.setPen(Qt.NoPen)
                painter.drawEllipse(int(cx - rad_inner), int(cy - rad_inner), int(rad_inner*2), int(rad_inner*2))
                painter.setBrush(Qt.NoBrush)
                painter.setPen(QPen(COLORS["legal_capture"], 2.6))
                painter.drawEllipse(int(cx - rad_outer), int(cy - rad_outer), int(rad_outer*2), int(rad_outer*2))
                # tiny inner X for capture cue
                painter.setPen(QPen(COLORS["legal_capture"], 1.4))
                m = rad_inner*0.45
                painter.drawLine(int(cx - m), int(cy - m), int(cx + m), int(cy + m))
                painter.drawLine(int(cx - m), int(cy + m), int(cx + m), int(cy - m))
            else:
                # quiet move: dark green outer + white inner dot — more legible
                rad_outer = min(cell.width(), cell.height())*0.145
                rad_inner = rad_outer*0.55
                painter.setBrush(COLORS["legal_dot"])
                painter.setPen(Qt.NoPen)
                painter.drawEllipse(int(cx - rad_outer), int(cy - rad_outer), int(rad_outer*2), int(rad_outer*2))
                painter.setBrush(COLORS["legal_dot_inner"])
                painter.drawEllipse(int(cx - rad_inner), int(cy - rad_inner), int(rad_inner*2), int(rad_inner*2))
            if mv.is_jump:
                # jump cue — small navy chevron at cell edge toward jump direction, not at center
                painter.setPen(QPen(QColor("#173a5a"), 1.8, Qt.SolidLine, Qt.RoundCap, Qt.RoundJoin))
                # direction vector
                dr_delta = mv.to_r - mv.from_r
                dc_delta = mv.to_c - mv.from_c
                # normalize to unit step for arrow offset
                # use cell center plus 30% toward destination
                off = min(cell.width(), cell.height())*0.16
                ax = cx + (1 if dc_delta>0 else -1 if dc_delta<0 else 0) * off*0.6
                ay = cy + (1 if dr_delta>0 else -1 if dr_delta<0 else 0) * off*0.6
                # chevron pointing in jump direction
                sz = 5
                if abs(dc_delta) > abs(dr_delta):
                    # horizontal jump
                    dir_sign = 1 if dc_delta>0 else -1
                    painter.drawLine(int(ax), int(ay), int(ax - dir_sign*sz), int(ay - sz))
                    painter.drawLine(int(ax), int(ay), int(ax - dir_sign*sz), int(ay + sz))
                else:
                    dir_sign = 1 if dr_delta>0 else -1
                    painter.drawLine(int(ax), int(ay), int(ax - sz), int(ay - dir_sign*sz))
                    painter.drawLine(int(ax), int(ay), int(ax + sz), int(ay - dir_sign*sz))
                painter.setPen(Qt.NoPen)

        # pieces
        if self.game_state:
            for r in range(ROWS):
                for c in range(COLS):
                    piece = self.game_state.board[r][c]
                    if piece is None:
                        continue
                    side, pt = piece
                    dr, dc = self._logical_to_display(r,c)
                    cell = self._cell_rect(dr, dc, br)
                    sel = (self.selected == (r,c))
                    # shrink rect a bit for piece
                    draw_piece(painter, cell, pt, side, selected=sel)

        # coordinates labels — outside board frame, subtle, not overlapping pieces
        painter.setPen(QColor("#6b5a3d"))
        # letters below board, numbers to the left — drawn in margin, not inside cells
        br2 = self._board_rect()
        cell_w = br2.width() / COLS
        cell_h = br2.height() / ROWS
        font_coord = QFont("Segoe UI", max(7, int(min(cell_w, cell_h)*0.18)), QFont.DemiBold)
        painter.setFont(font_coord)
        # file letters a-g centred under each column
        for c in range(COLS):
            disp_c = c if not self.flipped else COLS-1-c
            label = chr(ord('a') + disp_c)
            cx = br2.x() + (disp_c + 0.5) * cell_w
            y = br2.bottom() + 7
            painter.drawText(QRect(int(cx-12), int(y), 24, 12), Qt.AlignHCenter|Qt.AlignTop, label)
        # rank numbers 1-9 to the left of each row
        for r in range(ROWS):
            disp_r = r if not self.flipped else ROWS-1-r
            label = str(ROWS - disp_r)
            cy = br2.y() + (disp_r + 0.5) * cell_h
            x = br2.left() - 14
            painter.drawText(QRect(int(x), int(cy-6), 12, 12), Qt.AlignRight|Qt.AlignVCenter, label)

        painter.end()

    def mousePressEvent(self, event):
        if self.game_state is None:
            return
        if event.button() != Qt.LeftButton:
            return
        hit = self._pos_to_cell(event.pos())
        if hit is None:
            return
        lr, lc, dr, dc = hit
        # If no piece selected, try to select own piece
        if self.selected is None:
            piece = self.game_state.board[lr][lc]
            if piece and piece[0]==self.game_state.side_to_move:
                self.selected=(lr,lc)
                # compute legal moves for that square
                from jungle.engine import rules
                all_moves = rules.generate_moves(self.game_state.board, self.game_state.side_to_move)
                self.legal_moves=[m for m in all_moves if m.from_r==lr and m.from_c==lc]
                self.update()
            else:
                # click empty or opponent piece -> ignore
                pass
        else:
            sr, sc = self.selected
            # if clicking same square -> deselect
            if (lr,lc)==(sr,sc):
                self.selected=None
                self.legal_moves=[]
                self.update()
                return
            # check if clicked square is a legal destination for selected piece
            target_move = None
            for m in self.legal_moves:
                if m.to_r==lr and m.to_c==lc:
                    target_move=m
                    break
            if target_move:
                # emit move
                self.moveRequested.emit(target_move)
                self.selected=None
                self.legal_moves=[]
                self.update()
            else:
                # check if clicking own piece -> re-select
                piece = self.game_state.board[lr][lc]
                if piece and piece[0]==self.game_state.side_to_move:
                    self.selected=(lr,lc)
                    from jungle.engine import rules
                    all_moves = rules.generate_moves(self.game_state.board, self.game_state.side_to_move)
                    self.legal_moves=[m for m in all_moves if m.from_r==lr and m.from_c==lc]
                    self.update()
                else:
                    # invalid destination -> deselect? Keep selection but maybe clear?
                    # keep selection, just ignore
                    pass

    def mouseMoveEvent(self, event):
        hit = self._pos_to_cell(event.pos())
        if hit:
            lr, lc, _, _ = hit
            if self.hover_pos != (lr,lc):
                self.hover_pos=(lr,lc)
                self.update()
        else:
            if self.hover_pos is not None:
                self.hover_pos=None
                self.update()

    def leaveEvent(self, event):
        if self.hover_pos is not None:
            self.hover_pos=None
            self.update()

