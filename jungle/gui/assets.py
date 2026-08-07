"""Asset / sprite drawing — polished pieces, each animal distinct + short English name."""

from __future__ import annotations
from PySide6.QtGui import QPainter, QColor, QPen, QBrush, QFont, QPainterPath
from PySide6.QtCore import Qt, QRect, QPoint
from jungle.engine.pieces import PieceType, Side
from jungle.gui.theme import COLORS

# Short English names (3–5 letters, uppercase for legibility at small scale)
SHORT_NAME = {
    PieceType.RAT: "RAT",
    PieceType.CAT: "CAT",
    PieceType.DOG: "DOG",
    PieceType.WOLF: "WOLF",
    PieceType.LEOPARD: "LEOP",
    PieceType.TIGER: "TIGER",
    PieceType.LION: "LION",
    PieceType.ELEPHANT: "ELEPH",
}

# Per-animal accent tints (subtle, stays within warm jungle palette — no purple)
ANIMAL_TINT = {
    PieceType.RAT: QColor("#b8b8b8"),
    PieceType.CAT: QColor("#f3c775"),
    PieceType.DOG: QColor("#d1a16a"),
    PieceType.WOLF: QColor("#7a8696"),
    PieceType.LEOPARD: QColor("#ea9a28"),
    PieceType.TIGER: QColor("#e86a17"),
    PieceType.LION: QColor("#e6b422"),
    PieceType.ELEPHANT: QColor("#a8a6a3"),
}

def _draw_rat(p, cx, cy, r):
    # compact, big round ears pink inside, long curved tail hint, tiny pink nose
    ear_r = r*0.26
    ear_y = cy - r*0.48
    ear_dx = r*0.42
    p.setBrush(QColor("#7a7a7a"))
    p.setPen(Qt.NoPen)
    p.drawEllipse(int(cx-ear_dx-ear_r), int(ear_y-ear_r), int(ear_r*2), int(ear_r*2))
    p.drawEllipse(int(cx+ear_dx-ear_r), int(ear_y-ear_r), int(ear_r*2), int(ear_r*2))
    p.setBrush(QColor("#f8a8a8"))
    ir = ear_r*0.62
    p.drawEllipse(int(cx-ear_dx-ir), int(ear_y-ir), int(ir*2), int(ir*2))
    p.drawEllipse(int(cx+ear_dx-ir), int(ear_y-ir), int(ir*2), int(ir*2))
    # head
    p.setBrush(QColor("#e8e8e8"))
    p.drawEllipse(int(cx - r*0.38), int(cy - r*0.22), int(r*0.76), int(r*0.72))
    # nose pink
    p.setBrush(QColor("#ff8a8a"))
    p.drawEllipse(int(cx - r*0.09), int(cy + r*0.10), int(r*0.18), int(r*0.14))
    # tail curl hint at side
    p.setPen(QPen(QColor("#9a9a9a"), max(1, int(r*0.07)), Qt.SolidLine, Qt.RoundCap))
    p.setBrush(Qt.NoBrush)
    path = QPainterPath()
    path.moveTo(cx + r*0.32, cy + r*0.18)
    path.cubicTo(cx + r*0.52, cy + r*0.10, cx + r*0.48, cy + r*0.34, cx + r*0.28, cy + r*0.30)
    p.drawPath(path)
    p.setPen(Qt.NoPen)

def _draw_cat(p, cx, cy, r):
    # triangular ears, orange, white muzzle
    p.setBrush(QColor("#e89a3a"))
    p.setPen(Qt.NoPen)
    # left ear
    pts = [ (cx-r*0.38, cy-r*0.22), (cx-r*0.18, cy-r*0.58), (cx-r*0.08, cy-r*0.20) ]
    from PySide6.QtCore import QPoint
    p.drawPolygon([QPoint(int(x), int(y)) for x,y in pts])
    pts = [ (cx+r*0.38, cy-r*0.22), (cx+r*0.18, cy-r*0.58), (cx+r*0.08, cy-r*0.20) ]
    p.drawPolygon([QPoint(int(x), int(y)) for x,y in pts])
    # inner ear pink
    p.setBrush(QColor("#f7b0b0"))
    pts = [ (cx-r*0.28, cy-r*0.24), (cx-r*0.18, cy-r*0.46), (cx-r*0.12, cy-r*0.22) ]
    p.drawPolygon([QPoint(int(x), int(y)) for x,y in pts])
    pts = [ (cx+r*0.28, cy-r*0.24), (cx+r*0.18, cy-r*0.46), (cx+r*0.12, cy-r*0.22) ]
    p.drawPolygon([QPoint(int(x), int(y)) for x,y in pts])
    # face base
    p.setBrush(QColor("#f5c97a"))
    p.drawEllipse(int(cx-r*0.36), int(cy-r*0.14), int(r*0.72), int(r*0.64))
    # white muzzle
    p.setBrush(QColor("#fff6e0"))
    p.drawEllipse(int(cx-r*0.22), int(cy+r*0.02), int(r*0.44), int(r*0.32))
    p.setBrush(QColor("#ff9a9a"))
    p.drawEllipse(int(cx-r*0.07), int(cy+r*0.06), int(r*0.14), int(r*0.10))

def _draw_dog(p, cx, cy, r):
    # floppy ears, brown, tongue
    ear_w = r*0.24
    ear_h = r*0.42
    p.setBrush(QColor("#8b5a2b"))
    p.setPen(Qt.NoPen)
    p.drawRoundedRect(int(cx-r*0.48), int(cy-r*0.38), int(ear_w), int(ear_h), 6, 6)
    p.drawRoundedRect(int(cx+r*0.48-ear_w), int(cy-r*0.38), int(ear_w), int(ear_h), 6, 6)
    # head
    p.setBrush(QColor("#c49a6c"))
    p.drawEllipse(int(cx-r*0.34), int(cy-r*0.18), int(r*0.68), int(r*0.66))
    # snout
    p.setBrush(QColor("#e8d0a8"))
    p.drawEllipse(int(cx-r*0.20), int(cy+r*0.00), int(r*0.40), int(r*0.34))
    p.setBrush(QColor("#2b1d0e"))
    p.drawEllipse(int(cx-r*0.08), int(cy+r*0.06), int(r*0.16), int(r*0.12))
    # tongue
    p.setBrush(QColor("#ff8a8a"))
    p.drawRoundedRect(int(cx-r*0.04), int(cy+r*0.18), int(r*0.08), int(r*0.14), 3, 3)

def _draw_wolf(p, cx, cy, r):
    # sharp upright ears, gray-blue, scar
    p.setBrush(QColor("#5a6675"))
    p.setPen(Qt.NoPen)
    from PySide6.QtCore import QPoint
    pts = [(cx-r*0.42, cy-r*0.18), (cx-r*0.26, cy-r*0.60), (cx-r*0.10, cy-r*0.20)]
    p.drawPolygon([QPoint(int(x),int(y)) for x,y in pts])
    pts = [(cx+r*0.42, cy-r*0.18), (cx+r*0.26, cy-r*0.60), (cx+r*0.10, cy-r*0.20)]
    p.drawPolygon([QPoint(int(x),int(y)) for x,y in pts])
    # head
    p.setBrush(QColor("#8a96a6"))
    p.drawEllipse(int(cx-r*0.34), int(cy-r*0.16), int(r*0.68), int(r*0.62))
    # muzzle gray
    p.setBrush(QColor("#d1d6db"))
    p.drawEllipse(int(cx-r*0.18), int(cy+r*0.02), int(r*0.36), int(r*0.30))
    p.setBrush(QColor("#1a1a1a"))
    p.drawEllipse(int(cx-r*0.07), int(cy+r*0.06), int(r*0.14), int(r*0.10))
    # scar line
    p.setPen(QPen(QColor("#c0c8d0"), 1))
    p.drawLine(int(cx-r*0.12), int(cy-r*0.08), int(cx-r*0.22), int(cy-r*0.02))
    p.setPen(Qt.NoPen)

def _draw_leopard(p, cx, cy, r):
    # small rounded ears, golden with rosettes
    ear_r = r*0.20
    p.setBrush(QColor("#b47312"))
    p.setPen(Qt.NoPen)
    p.drawEllipse(int(cx-r*0.40-ear_r), int(cy-r*0.42-ear_r), int(ear_r*2), int(ear_r*2))
    p.drawEllipse(int(cx+r*0.40-ear_r), int(cy-r*0.42-ear_r), int(ear_r*2), int(ear_r*2))
    p.setBrush(QColor("#f2b84b"))
    p.drawEllipse(int(cx-r*0.36), int(cy-r*0.14), int(r*0.72), int(r*0.64))
    # rosettes
    p.setBrush(Qt.NoBrush)
    p.setPen(QPen(QColor("#6b3d0a"), max(1,int(r*0.045))))
    for (dx,dy) in [(-r*0.18,-r*0.08),(r*0.14,-r*0.12),(0,r*0.08),(-r*0.08,r*0.16),(r*0.08,r*0.18)]:
        rr = r*0.08
        p.drawEllipse(int(cx+dx-rr), int(cy+dy-rr), int(rr*2), int(rr*2))
    # fill center of rosettes
    p.setPen(Qt.NoPen)
    p.setBrush(QColor("#6b3d0a"))
    for (dx,dy) in [(-r*0.18,-r*0.08),(r*0.14,-r*0.12)]:
        p.drawEllipse(int(cx+dx-r*0.02), int(cy+dy-r*0.02), int(r*0.04), int(r*0.04))
    p.setBrush(QColor("#fff6e0"))
    p.drawEllipse(int(cx-r*0.16), int(cy+r*0.06), int(r*0.32), int(r*0.18))
    p.setBrush(QColor("#2b1d0e"))
    p.drawEllipse(int(cx-r*0.06), int(cy+r*0.06), int(r*0.12), int(r*0.08))

def _draw_tiger(p, cx, cy, r):
    # rounded ears with white spots, orange with bold stripes, white muzzle
    ear_r = r*0.22
    p.setBrush(QColor("#c45a0a"))
    p.setPen(Qt.NoPen)
    p.drawEllipse(int(cx-r*0.42-ear_r), int(cy-r*0.44-ear_r), int(ear_r*2), int(ear_r*2))
    p.drawEllipse(int(cx+r*0.42-ear_r), int(cy-r*0.44-ear_r), int(ear_r*2), int(ear_r*2))
    # white ear spots
    p.setBrush(QColor("#fff6e0"))
    p.drawEllipse(int(cx-r*0.42- r*0.07), int(cy-r*0.44- r*0.04), int(r*0.14), int(r*0.10))
    p.drawEllipse(int(cx+r*0.42- r*0.07), int(cy-r*0.44- r*0.04), int(r*0.14), int(r*0.10))
    # head orange
    p.setBrush(QColor("#f07a18"))
    p.drawEllipse(int(cx-r*0.38), int(cy-r*0.16), int(r*0.76), int(r*0.66))
    # white cheeks
    p.setBrush(QColor("#fff6e0"))
    p.drawEllipse(int(cx-r*0.28), int(cy+r*0.04), int(r*0.56), int(r*0.34))
    # stripes
    p.setPen(QPen(QColor("#1a0f0a"), max(1,int(r*0.065)), Qt.SolidLine, Qt.RoundCap))
    for y, w in [(cy-r*0.06, r*0.42),(cy+r*0.06, r*0.48),(cy+r*0.16, r*0.38)]:
        p.drawLine(int(cx-w), int(y), int(cx+w), int(y))
    # shorter forehead stripes
    p.drawLine(int(cx-r*0.18), int(cy-r*0.14), int(cx+r*0.18), int(cy-r*0.14))
    p.setPen(Qt.NoPen)
    p.setBrush(QColor("#1a0f0a"))
    p.drawEllipse(int(cx-r*0.06), int(cy+r*0.08), int(r*0.12), int(r*0.08))

def _draw_lion(p, cx, cy, r):
    # majestic mane ring, golden face
    # mane outer (darker brown ring)
    p.setBrush(QColor("#8a5a12"))
    p.setPen(Qt.NoPen)
    p.drawEllipse(int(cx - r*0.52), int(cy - r*0.38), int(r*1.04), int(r*0.96))
    # mane inner highlight
    p.setBrush(QColor("#b87a1a"))
    p.drawEllipse(int(cx - r*0.46), int(cy - r*0.32), int(r*0.92), int(r*0.84))
    # face golden
    p.setBrush(QColor("#f2c14e"))
    p.drawEllipse(int(cx - r*0.32), int(cy - r*0.14), int(r*0.64), int(r*0.58))
    # white muzzle
    p.setBrush(QColor("#fff6e0"))
    p.drawEllipse(int(cx - r*0.18), int(cy + r*0.04), int(r*0.36), int(r*0.28))
    p.setBrush(QColor("#5a3a0a"))
    p.drawEllipse(int(cx - r*0.07), int(cy + r*0.06), int(r*0.14), int(r*0.10))
    # tiny crown tuft
    p.setBrush(QColor("#7a4a0a"))
    p.drawEllipse(int(cx - r*0.06), int(cy - r*0.30), int(r*0.12), int(r*0.10))

def _draw_elephant(p, cx, cy, r):
    # huge floppy ears, trunk, tusks
    ear_w = r*0.52
    ear_h = r*0.62
    p.setBrush(QColor("#9aa0a6"))
    p.setPen(Qt.NoPen)
    # left ear
    p.drawEllipse(int(cx - r*0.62 - ear_w*0.45), int(cy - r*0.38 - ear_h*0.45), int(ear_w), int(ear_h))
    # right ear
    p.drawEllipse(int(cx + r*0.62 - ear_w*0.55), int(cy - r*0.38 - ear_h*0.45), int(ear_w), int(ear_h))
    # head
    p.setBrush(QColor("#b8bcc0"))
    p.drawEllipse(int(cx - r*0.30), int(cy - r*0.14), int(r*0.60), int(r*0.58))
    # trunk
    p.setBrush(QColor("#9aa0a6"))
    p.drawRoundedRect(int(cx - r*0.10), int(cy + r*0.12), int(r*0.20), int(r*0.32), 4, 4)
    p.setBrush(QColor("#7f8488"))
    p.drawEllipse(int(cx - r*0.14), int(cy + r*0.32), int(r*0.28), int(r*0.16))
    # tusks
    p.setBrush(QColor("#fff6e0"))
    p.setPen(QPen(QColor("#d8c9a8"), 1))
    p.drawEllipse(int(cx - r*0.18), int(cy + r*0.10), int(r*0.08), int(r*0.18))
    p.drawEllipse(int(cx + r*0.10), int(cy + r*0.10), int(r*0.08), int(r*0.18))
    p.setPen(Qt.NoPen)

_DRAW = {
    PieceType.RAT: _draw_rat,
    PieceType.CAT: _draw_cat,
    PieceType.DOG: _draw_dog,
    PieceType.WOLF: _draw_wolf,
    PieceType.LEOPARD: _draw_leopard,
    PieceType.TIGER: _draw_tiger,
    PieceType.LION: _draw_lion,
    PieceType.ELEPHANT: _draw_elephant,
}

def _draw_eyes(p, cx, cy, r, eye_white=False):
    eye_r = r * 0.11
    eye_y = cy - r*0.08
    eye_dx = r * 0.18
    p.setBrush(QColor("#0f172a"))
    p.setPen(Qt.NoPen)
    p.drawEllipse(int(cx - eye_dx - eye_r), int(eye_y - eye_r), int(eye_r*2), int(eye_r*2))
    p.drawEllipse(int(cx + eye_dx - eye_r), int(eye_y - eye_r), int(eye_r*2), int(eye_r*2))
    # highlight
    p.setBrush(QColor("#ffffff"))
    hr = eye_r*0.42
    p.drawEllipse(int(cx - eye_dx - hr*0.2), int(eye_y - hr*0.35), int(hr*1.0), int(hr*1.0))
    p.drawEllipse(int(cx + eye_dx - hr*0.2), int(eye_y - hr*0.35), int(hr*1.0), int(hr*1.0))
    # subtle white outer for cat/wolf etc is handled per animal already

def draw_piece(painter: QPainter, rect: QRect, pt: PieceType, side: Side, selected: bool=False):
    """Draw polished piece with animal art + short English name + rank."""
    painter.setRenderHint(QPainter.Antialiasing, True)
    cx = rect.center().x()
    cy = rect.center().y()
    # Slightly larger for better presence, but keep padding for shadow
    radius = min(rect.width(), rect.height()) * 0.44

    # soft shadow (offset, blurred feel)
    painter.setBrush(COLORS["shadow"])
    painter.setPen(Qt.NoPen)
    painter.drawEllipse(int(cx - radius + 1.5), int(cy - radius + 3), int(radius*2), int(radius*2))
    # softer outer
    painter.setBrush(COLORS["shadow_soft"])
    painter.drawEllipse(int(cx - radius + 0.5), int(cy - radius + 1.5), int(radius*2+1), int(radius*2+1))

    # base fill — side determines ivory vs charcoal
    if side == Side.TOP:
        bg = COLORS["piece_top_bg"]
        border = COLORS["piece_top_border"]
        name_col = COLORS["piece_top_name"]
        rank_col = COLORS["piece_top_fg"]
    else:
        bg = COLORS["piece_bottom_bg"]
        border = COLORS["piece_bottom_border"]
        name_col = COLORS["piece_bottom_name"]
        rank_col = COLORS["piece_bottom_fg"]

    if selected:
        # selected has warm gold border and slightly lighter bg
        bg = QColor("#fff8d6") if side == Side.BOTTOM else QColor("#3a3a2e")
        border = COLORS["selection"]
        # add inner glow
        glow = QColor(COLORS["selection"])
        glow.setAlpha(50)
        painter.setBrush(glow)
        painter.setPen(Qt.NoPen)
        painter.drawEllipse(int(cx - radius - 3), int(cy - radius - 3), int(radius*2 + 6), int(radius*2 + 6))

    # main disc
    painter.setBrush(bg)
    painter.setPen(QPen(border, 2.2))
    painter.drawEllipse(int(cx - radius), int(cy - radius), int(radius*2), int(radius*2))

    # inner thin ring highlight
    painter.setBrush(Qt.NoBrush)
    painter.setPen(QPen(QColor(255,255,255, 85 if side==Side.BOTTOM else 35), 1.1))
    painter.drawEllipse(int(cx - radius*0.84), int(cy - radius*0.84), int(radius*1.68), int(radius*1.68))

    # subtle animal tint ring at very edge (helps distinguish at glance)
    tint = ANIMAL_TINT[pt]
    tint_pen = QColor(tint)
    tint_pen.setAlpha(90)
    painter.setPen(QPen(tint_pen, 3.5))
    painter.drawEllipse(int(cx - radius + 1), int(cy - radius + 1), int(radius*2 -2), int(radius*2 -2))
    painter.setPen(Qt.NoPen)

    # animal art
    draw_fn = _DRAW.get(pt)
    if draw_fn:
        draw_fn(painter, cx, cy, radius)

    # generic eyes for animals that don't have them yet (most draw fns handle eyes, but add fallback)
    if pt not in (PieceType.ELEPHANT,):  # elephant has small eyes less visible, skip
        # ensure eyes are on top of face (if animal didn't draw them, draw now)
        # we draw again lightly only if not already covered? Simpler: always draw eyes for all except elephant
        # But to avoid double, we check if draw fn already drew eyes — they all should; we add a second pass only for those missing
        pass
    # For all, ensure eyes are crisp on top
    _draw_eyes(painter, cx, cy, radius)

    # rank badge at top-right — small circle with number, high contrast
    badge_r = radius * 0.20
    bx = cx + radius*0.62
    by = cy - radius*0.62
    painter.setBrush(QColor("#ffffff") if side==Side.BOTTOM else QColor("#2f2f2f"))
    painter.setPen(QPen(border, 1.2))
    painter.drawEllipse(int(bx - badge_r), int(by - badge_r), int(badge_r*2), int(badge_r*2))
    painter.setPen(rank_col if side==Side.TOP else QColor("#1a1a1a"))
    # rank text inside badge
    font_rank = QFont("Segoe UI", max(7, int(badge_r*1.15)), QFont.Bold)
    painter.setFont(font_rank)
    painter.drawText(QRect(int(bx - badge_r), int(by - badge_r), int(badge_r*2), int(badge_r*2)), Qt.AlignCenter, str(int(pt)))

    # side dot at top edge (red vs blue) — subtle but clear
    dot_r = radius * 0.10
    dot_y = cy - radius + dot_r*0.9
    painter.setBrush(QColor("#e03b3b") if side==Side.TOP else QColor("#2e7bd6"))
    painter.setPen(Qt.NoPen)
    painter.drawEllipse(int(cx - dot_r), int(dot_y - dot_r), int(dot_r*2), int(dot_r*2))
    # inner white dot
    painter.setBrush(QColor(255,255,255, 220))
    painter.drawEllipse(int(cx - dot_r*0.5), int(dot_y - dot_r*0.5), int(dot_r*1.0), int(dot_r*1.0))

    # Short English name — pill with high-contrast text for legibility at small size
    name = SHORT_NAME[pt]
    pill_w = radius * 1.18
    pill_h = radius * 0.32
    pill_y = cy + radius*0.54
    pill_rect = QRect(int(cx - pill_w/2), int(pill_y - pill_h/2), int(pill_w), int(pill_h))
    # pill fill + text need strong contrast: light piece → dark pill + light text, dark piece → light pill + dark text
    if side == Side.BOTTOM:
        pill_bg = QColor(0,0,0, 72)
        text_col = QColor("#fff2b2")  # warm light gold, legible on dark translucent
    else:
        pill_bg = QColor(255,255,255, 88)
        text_col = QColor("#2b1d0e")  # deep brown, legible on light translucent
    painter.setBrush(pill_bg)
    painter.setPen(Qt.NoPen)
    painter.drawRoundedRect(pill_rect, 5, 5)
    # text
    painter.setPen(text_col)
    # scale font to fit pill
    # Use 7–9 pt, extra cond for WOLF/TIGER
    fsize = 8 if len(name) <= 3 else 7 if len(name)==4 else 6
    # adjust for radius
    fsize = max(fsize, int(radius*0.22))
    font_name = QFont("Segoe UI", fsize, QFont.DemiBold)
    # Slight letter spacing for readability
    font_name.setLetterSpacing(QFont.AbsoluteSpacing, 0.4)
    painter.setFont(font_name)
    painter.drawText(pill_rect, Qt.AlignCenter, name)
