"""Theme colors and constants - avoid AI-slop palette."""

from PySide6.QtGui import QColor

# Palette: warm jungle, not purple — refined for polished board
COLORS = {
    "land": QColor("#efe6d3"),          # warm parchment
    "land_alt": QColor("#e7d8bb"),      # slightly deeper for checker, low contrast
    "land_dark": QColor("#d8c4a0"),
    "river": QColor("#3f8aad"),         # teal river, not purple
    "river_wave": QColor("#7cc1db"),
    "river_highlight": QColor("#a9d9ea"),
    "river_dark": QColor("#285a72"),
    "river_text": QColor("#1f3d4d"),
    "trap": QColor("#d96a3b"),          # baked clay trap, stands out from land
    "trap_light": QColor("#f0a07a"),
    "trap_dark": QColor("#8a3d1e"),
    "trap_hatch": QColor("#b85a2f"),
    "den_top": QColor("#2f7a3f"),       # forest den, richer
    "den_bottom": QColor("#245e32"),
    "den_crown": QColor("#f2c75c"),
    "grid": QColor("#9c8c70"),
    "grid_light": QColor("#c2b49a"),
    "grid_outer": QColor("#7a6a4f"),
    "selection": QColor("#f6d56b"),     # warm gold selection, no glow
    "legal_dot": QColor(38, 122, 54, 175),
    "legal_dot_inner": QColor(255,255,255, 210),
    "legal_capture": QColor(180, 38, 38, 175),
    "legal_capture_inner": QColor(255,255,255, 90),
    "last_move": QColor(246, 213, 107, 95),
    "hover": QColor(255, 255, 255, 55),
    "text_dark": QColor("#2b241e"),
    "text_light": QColor("#fdf8f0"),
    "panel_bg": QColor("#faf6ee"),
    "panel_border": QColor("#d8c9a8"),
    "button_bg": QColor("#2f7a3f"),
    "button_hover": QColor("#3a9450"),
    "button_text": QColor("#ffffff"),
    # Piece side colors — charcoal vs ivory, distinct but not pure black/white glare
    "piece_top_bg": QColor("#2f2f2f"),      # charcoal for TOP
    "piece_top_fg": QColor("#f7f1e0"),
    "piece_bottom_bg": QColor("#fdf8f0"),   # ivory for BOTTOM
    "piece_bottom_fg": QColor("#2b241e"),
    "piece_top_border": QColor("#1a1a1a"),
    "piece_bottom_border": QColor("#9c8c70"),
    "piece_top_name": QColor("#f2c75c"),
    "piece_bottom_name": QColor("#4a3f2a"),
    "shadow": QColor(0,0,0,70),
    "shadow_soft": QColor(0,0,0,30),
}

FONTS = {
    "ui": "Segoe UI",
    "board": "Segoe UI",
}

SIZES = {
    "piece_radius_ratio": 0.42,  # of cell size
    "dot_radius_ratio": 0.18,
    "trap_marker_size": 0.5,
}

# Avoid Inter everywhere: use Segoe UI on Windows, fallback sans
# Avoid rounded-2xl everywhere: use 8px for panels, 6px for buttons, round pieces only
BORDER_RADIUS = {
    "panel": 8,
    "button": 6,
    "card": 10,
}
