//! Software RGBA rasterizer for the Arena frame contract: exactly
//! 448x576 RGBA8, opaque, top row first. A pure function of the snapshot
//! (plus `flipped`/`progress`), so settled frames are seek-safe and
//! rendering can never affect strategy state. Palette and terrain/piece
//! design are ported from `ui/js/renderer.js` + `ui/js/pieces.js` so the
//! Arena board is recognizably the same game.

use crate::adapter::{WirePhase, WirePiece, WireSide, WireSnapshot};
use crate::font::{glyph_rows, text_width, GLYPH_H};
use jungle_engine::movegen::{den_owner, is_den, is_river, is_trap, Piece, Side};

pub const WIDTH: usize = 448;
pub const HEIGHT: usize = 576;
pub const SQ: i32 = 64;
pub const FRAME_BYTES: usize = WIDTH * HEIGHT * 4;

use crate::theme::*;

const LAST_WASH: Rgb = SELECT;

fn side_colors(owner: WireSide) -> (Rgb, Rgb) {
    match owner {
        WireSide::Blue => (BLUE, BLUE_DARK),
        WireSide::Red => (RED, RED_DARK),
    }
}

pub struct Frame {
    px: Vec<u8>,
}

impl Frame {
    fn new() -> Frame {
        Frame {
            px: vec![0u8; FRAME_BYTES],
        }
    }
    #[inline]
    fn set(&mut self, x: i32, y: i32, c: Rgb) {
        if x >= 0 && y >= 0 && (x as usize) < WIDTH && (y as usize) < HEIGHT {
            let i = (y as usize * WIDTH + x as usize) * 4;
            self.px[i] = c[0];
            self.px[i + 1] = c[1];
            self.px[i + 2] = c[2];
            self.px[i + 3] = 255;
        }
    }
    fn blend(&mut self, x: i32, y: i32, c: Rgb, num: u32, den: u32) {
        if x >= 0 && y >= 0 && (x as usize) < WIDTH && (y as usize) < HEIGHT {
            let i = (y as usize * WIDTH + x as usize) * 4;
            for (k, channel) in c.iter().enumerate() {
                let old = self.px[i + k] as u32;
                self.px[i + k] = ((*channel as u32 * num + old * (den - num)) / den) as u8;
            }
            self.px[i + 3] = 255;
        }
    }
    fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.set(xx, yy, c);
            }
        }
    }
    #[allow(clippy::too_many_arguments)] // primitive rect + blend fraction
    fn blend_rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb, num: u32, den: u32) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.blend(xx, yy, c, num, den);
            }
        }
    }
    fn disc(&mut self, cx: f32, cy: f32, r: f32, c: Rgb) {
        self.ellipse(cx, cy, r, r, c);
    }
    fn ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, c: Rgb) {
        if rx <= 0.0 || ry <= 0.0 {
            return;
        }
        let x0 = (cx - rx).floor() as i32;
        let x1 = (cx + rx).ceil() as i32;
        let y0 = (cy - ry).floor() as i32;
        let y1 = (cy + ry).ceil() as i32;
        for y in y0..=y1 {
            for x in x0..=x1 {
                let dx = (x as f32 + 0.5 - cx) / rx;
                let dy = (y as f32 + 0.5 - cy) / ry;
                if dx * dx + dy * dy <= 1.0 {
                    self.set(x, y, c);
                }
            }
        }
    }
    fn ring(&mut self, cx: f32, cy: f32, r: f32, thick: f32, c: Rgb) {
        let outer = r + thick / 2.0;
        let inner = (r - thick / 2.0).max(0.0);
        let x0 = (cx - outer).floor() as i32;
        let x1 = (cx + outer).ceil() as i32;
        let y0 = (cy - outer).floor() as i32;
        let y1 = (cy + outer).ceil() as i32;
        for y in y0..=y1 {
            for x in x0..=x1 {
                let dx = x as f32 + 0.5 - cx;
                let dy = y as f32 + 0.5 - cy;
                let d = (dx * dx + dy * dy).sqrt();
                if d >= inner && d <= outer {
                    self.set(x, y, c);
                }
            }
        }
    }
    fn line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, thick: f32, c: Rgb) {
        let dx = x1 - x0;
        let dy = y1 - y0;
        let steps = (dx.abs().max(dy.abs()) * 2.0).ceil() as i32;
        let steps = steps.max(1);
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            self.disc(x0 + dx * t, y0 + dy * t, thick / 2.0, c);
        }
    }
    fn triangle(&mut self, a: (f32, f32), b: (f32, f32), d: (f32, f32), c: Rgb) {
        let min_x = a.0.min(b.0).min(d.0).floor() as i32;
        let max_x = a.0.max(b.0).max(d.0).ceil() as i32;
        let min_y = a.1.min(b.1).min(d.1).floor() as i32;
        let max_y = a.1.max(b.1).max(d.1).ceil() as i32;
        let sign = |p: (f32, f32), p1: (f32, f32), p2: (f32, f32)| {
            (p.0 - p2.0) * (p1.1 - p2.1) - (p1.0 - p2.0) * (p.1 - p2.1)
        };
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let p = (x as f32 + 0.5, y as f32 + 0.5);
                let d1 = sign(p, a, b);
                let d2 = sign(p, b, d);
                let d3 = sign(p, d, a);
                let neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
                let pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
                if !(neg && pos) {
                    self.set(x, y, c);
                }
            }
        }
    }
    fn poly(&mut self, pts: &[(f32, f32)], c: Rgb) {
        if pts.len() < 3 {
            return;
        }
        let min_x = pts
            .iter()
            .map(|p| p.0)
            .fold(f32::INFINITY, f32::min)
            .floor() as i32;
        let max_x = pts
            .iter()
            .map(|p| p.0)
            .fold(f32::NEG_INFINITY, f32::max)
            .ceil() as i32;
        let min_y = pts
            .iter()
            .map(|p| p.1)
            .fold(f32::INFINITY, f32::min)
            .floor() as i32;
        let max_y = pts
            .iter()
            .map(|p| p.1)
            .fold(f32::NEG_INFINITY, f32::max)
            .ceil() as i32;
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let mut inside = false;
                let mut j = pts.len() - 1;
                for i in 0..pts.len() {
                    let (xi, yi) = pts[i];
                    let (xj, yj) = pts[j];
                    if (yi > py) != (yj > py) {
                        let xint = xi + (py - yi) * (xj - xi) / (yj - yi);
                        if px < xint {
                            inside = !inside;
                        }
                    }
                    j = i;
                }
                if inside {
                    self.set(x, y, c);
                }
            }
        }
    }
    /// Text with top-left at (x, y), integer scale >= 1.
    fn text(&mut self, s: &str, x: i32, y: i32, scale: i32, c: Rgb) {
        let scale = scale.max(1);
        let mut cx = x;
        for ch in s.chars() {
            let rows = glyph_rows(ch);
            for (ry, row) in rows.iter().enumerate() {
                for (rx, b) in row.bytes().enumerate() {
                    if b == b'#' {
                        self.fill_rect(
                            cx + rx as i32 * scale,
                            y + ry as i32 * scale,
                            scale,
                            scale,
                            c,
                        );
                    }
                }
            }
            cx += 6 * scale;
        }
    }
    fn text_centered(&mut self, s: &str, cx: i32, y: i32, scale: i32, c: Rgb) {
        let w = text_width(s, scale.max(1) as usize) as i32;
        self.text(s, cx - w / 2, y, scale, c);
    }
}

fn display_index(engine_idx: i32, flipped: bool) -> i32 {
    if flipped {
        62 - engine_idx
    } else {
        engine_idx
    }
}

fn cell_center(engine_idx: i32, flipped: bool) -> (f32, f32) {
    let d = display_index(engine_idx, flipped);
    let (vr, vc) = (d / 7, d % 7);
    (
        vc as f32 * SQ as f32 + SQ as f32 / 2.0,
        vr as f32 * SQ as f32 + SQ as f32 / 2.0,
    )
}

fn draw_terrain(f: &mut Frame, engine_idx: i32, flipped: bool) {
    let (r, c) = (engine_idx / 7, engine_idx % 7);
    let d = display_index(engine_idx, flipped);
    let (vr, vc) = (d / 7, d % 7);
    let (x, y) = (vc * SQ, vr * SQ);
    if is_river(r, c) {
        f.fill_rect(x, y, SQ, SQ, RIVER);
        f.fill_rect(x, y + SQ * 3 / 10, SQ, SQ * 4 / 10, RIVER_DEEP);
        for k in 0..3 {
            let wy = y + SQ * (30 + k * 24) / 100;
            // Simple wave: two sloped strokes.
            f.line(
                (x + SQ / 8) as f32,
                wy as f32,
                (x + SQ / 2) as f32,
                (wy - 4) as f32,
                2.0,
                RIVER_LINE,
            );
            f.line(
                (x + SQ / 2) as f32,
                (wy - 4) as f32,
                (x + SQ * 7 / 8) as f32,
                wy as f32,
                2.0,
                RIVER_LINE,
            );
        }
    } else if is_trap(r, c) {
        f.fill_rect(x, y, SQ, SQ, TRAP);
        let m = SQ / 4;
        f.line(
            (x + m) as f32,
            (y + m) as f32,
            (x + SQ - m) as f32,
            (y + SQ - m) as f32,
            4.0,
            TRAP_MARK,
        );
        f.line(
            (x + SQ - m) as f32,
            (y + m) as f32,
            (x + m) as f32,
            (y + SQ - m) as f32,
            4.0,
            TRAP_MARK,
        );
    } else if is_den(r, c) {
        f.fill_rect(x, y, SQ, SQ, DEN);
        let (cx, cy) = ((x + SQ / 2) as f32, (y + SQ / 2) as f32);
        let owner_color = match den_owner(r, c) {
            Some(Side::Top) => BLUE,
            Some(Side::Bottom) => RED,
            None => DEN_LINE,
        };
        f.ring(cx, cy, SQ as f32 * 0.32, 4.0, owner_color);
        f.ring(cx, cy, SQ as f32 * 0.24, 2.0, DEN_LINE);
        let dd = SQ as f32 * 0.10;
        f.poly(
            &[(cx, cy - dd), (cx + dd, cy), (cx, cy + dd), (cx - dd, cy)],
            DEN_LINE,
        );
    } else {
        let col = if (vr + vc) % 2 == 0 { LAND_A } else { LAND_B };
        f.fill_rect(x, y, SQ, SQ, col);
        f.blend_rect(x, y, SQ, 3, [255, 255, 255], 7, 100);
    }
}

fn draw_animal(f: &mut Frame, kind: Piece, cx: f32, cy: f32, r: f32) {
    let u = r / 10.0;
    match kind {
        Piece::Rat => {
            f.ellipse(cx, cy + u, 4.2 * u, 3.0 * u, INK);
            f.disc(cx - 3.0 * u, cy - 2.4 * u, 1.4 * u, INK);
            f.disc(cx + 3.0 * u, cy - 2.4 * u, 1.4 * u, INK);
            f.line(
                cx + 4.0 * u,
                cy + 2.0 * u,
                cx + 8.0 * u,
                cy + 3.0 * u,
                1.5 * u,
                INK,
            );
            f.line(
                cx + 8.0 * u,
                cy + 3.0 * u,
                cx + 7.0 * u,
                cy + 6.5 * u,
                1.5 * u,
                INK,
            );
        }
        Piece::Cat => {
            f.disc(cx, cy + u, 4.4 * u, INK);
            f.triangle(
                (cx - 4.4 * u, cy - u),
                (cx - 3.0 * u, cy - 5.4 * u),
                (cx - u, cy - 2.0 * u),
                INK,
            );
            f.triangle(
                (cx + 4.4 * u, cy - u),
                (cx + 3.0 * u, cy - 5.4 * u),
                (cx + u, cy - 2.0 * u),
                INK,
            );
            for s in [-1.0f32, 1.0] {
                f.line(
                    cx + s * u,
                    cy + 1.5 * u,
                    cx + s * 6.5 * u,
                    cy + 0.5 * u,
                    0.8 * u,
                    FACE,
                );
                f.line(
                    cx + s * u,
                    cy + 2.5 * u,
                    cx + s * 6.5 * u,
                    cy + 3.5 * u,
                    0.8 * u,
                    FACE,
                );
            }
        }
        Piece::Dog => {
            f.ellipse(cx - 4.6 * u, cy, 1.6 * u, 3.4 * u, INK);
            f.ellipse(cx + 4.6 * u, cy, 1.6 * u, 3.4 * u, INK);
            f.disc(cx, cy, 4.0 * u, INK);
            f.ellipse(cx, cy + 2.6 * u, 2.2 * u, 1.6 * u, FACE);
        }
        Piece::Wolf => {
            f.poly(
                &[
                    (cx - 4.4 * u, cy + 4.0 * u),
                    (cx - 4.8 * u, cy - 4.6 * u),
                    (cx - 1.6 * u, cy - 2.0 * u),
                    (cx, cy - 3.4 * u),
                    (cx + 1.6 * u, cy - 2.0 * u),
                    (cx + 4.8 * u, cy - 4.6 * u),
                    (cx + 4.4 * u, cy + 4.0 * u),
                    (cx, cy + 5.0 * u),
                ],
                INK,
            );
        }
        Piece::Leopard => {
            f.ellipse(cx, cy + u, 4.8 * u, 3.2 * u, INK);
            f.disc(cx - 3.4 * u, cy - 2.6 * u, 1.2 * u, FACE);
            f.disc(cx + 0.4 * u, cy - 0.6 * u, 1.1 * u, FACE);
            f.disc(cx + 3.0 * u, cy + 2.4 * u, 1.2 * u, FACE);
            f.disc(cx - 0.6 * u, cy + 3.0 * u, 1.0 * u, FACE);
        }
        Piece::Tiger => {
            f.disc(cx, cy + u, 4.4 * u, INK);
            f.triangle(
                (cx - 4.4 * u, cy - u),
                (cx - 3.0 * u, cy - 5.2 * u),
                (cx - u, cy - 2.0 * u),
                INK,
            );
            f.triangle(
                (cx + 4.4 * u, cy - u),
                (cx + 3.0 * u, cy - 5.2 * u),
                (cx + u, cy - 2.0 * u),
                INK,
            );
            f.disc(cx, cy + u, 3.2 * u, FACE);
            for dy in [-2.0f32, 0.0, 2.0] {
                f.fill_rect(
                    (cx - 2.6 * u) as i32,
                    (cy + dy * u) as i32,
                    (5.2 * u) as i32,
                    (0.9 * u).max(1.0) as i32,
                    INK,
                );
            }
        }
        Piece::Lion => {
            for i in 0..10 {
                let a = (i as f32 / 10.0) * std::f32::consts::TAU;
                f.disc(cx + a.cos() * 4.2 * u, cy + a.sin() * 4.2 * u, 2.2 * u, INK);
            }
            f.disc(cx, cy, 3.4 * u, FACE);
            f.disc(cx - 1.3 * u, cy - 0.4 * u, 0.55 * u, INK);
            f.disc(cx + 1.3 * u, cy - 0.4 * u, 0.55 * u, INK);
        }
        Piece::Elephant => {
            f.ellipse(cx - u, cy, 4.6 * u, 4.0 * u, INK);
            f.ellipse(cx - 4.6 * u, cy - u, 2.0 * u, 2.8 * u, INK);
            f.disc(cx - 2.0 * u, cy - u, 0.6 * u, FACE);
            f.line(
                cx + 2.4 * u,
                cy + u,
                cx + 3.4 * u,
                cy + 5.0 * u,
                2.2 * u,
                INK,
            );
            f.line(
                cx + 3.4 * u,
                cy + 5.0 * u,
                cx + 0.6 * u,
                cy + 6.4 * u,
                2.2 * u,
                INK,
            );
        }
    }
}

fn draw_piece(f: &mut Frame, p: &WirePiece, cx: f32, cy: f32) {
    let r = SQ as f32 * 0.44;
    let (base, dark) = side_colors(p.owner);
    // Shadow, rim, face.
    f.ellipse(
        cx + r * 0.09,
        cy + r * 0.13,
        r * 0.95,
        r * 0.88,
        [12, 22, 13],
    );
    f.disc(cx, cy, r, dark);
    f.disc(cx, cy, r * 0.93, base);
    f.disc(cx, cy, r * 0.74, FACE);
    draw_animal(f, p.kind, cx, cy - r * 0.12, r * 0.56);
    // Cream-cutout facial details (ink on ink would be invisible).
    {
        let gy = cy - r * 0.12;
        let u = r * 0.56 / 10.0;
        match p.kind {
            Piece::Rat => f.disc(cx - 1.6 * u, gy - 0.2 * u, 0.55 * u, FACE),
            Piece::Cat | Piece::Dog | Piece::Wolf => {
                let dy = if p.kind == Piece::Cat { 0.2 } else { -0.5 };
                f.disc(cx - 1.5 * u, gy + dy * u, 0.55 * u, FACE);
                f.disc(cx + 1.5 * u, gy + dy * u, 0.55 * u, FACE);
                if p.kind == Piece::Dog {
                    f.ellipse(cx, gy + 1.9 * u, 0.8 * u, 0.55 * u, INK);
                }
            }
            Piece::Tiger => {
                f.disc(cx - 1.5 * u, gy + 1.2 * u, 0.5 * u, INK);
                f.disc(cx + 1.5 * u, gy + 1.2 * u, 0.5 * u, INK);
            }
            _ => {}
        }
    }
    // Name plate (readable on both colors), at the bottom of the disc.
    let name = p.kind.name();
    let tw = text_width(name, 1) as i32;
    let plate_w = tw + 6;
    let plate_h = GLYPH_H as i32 + 4;
    let px = cx as i32 - plate_w / 2;
    let py = (cy + r * 0.52) as i32 - 2;
    f.fill_rect(px - 1, py - 1, plate_w + 2, plate_h + 2, INK);
    f.fill_rect(px, py, plate_w, plate_h, FACE);
    f.text(name, px + 3, py + 2, 1, INK);
    // Rank badge on the rim.
    let bx = cx + r * 0.64;
    let by = cy - r * 0.64;
    let br = (r * 0.30).max(4.5);
    f.disc(bx, by, br, dark);
    f.disc(bx, by, br * 0.76, base);
    let digit = (b'0' + p.kind.rank() as u8) as char;
    let ds = digit.to_string();
    let dw = text_width(&ds, 1) as i32;
    f.text(&ds, bx as i32 - dw / 2, by as i32 - 3, 1, BADGE_TEXT);
}

/// Draw one complete frame from a snapshot alone. `progress` 1000 (or any
/// history-less snapshot) draws the settled board; smaller values
/// interpolate the last committed move.
pub fn draw_frame(snapshot: &WireSnapshot, flipped: bool, progress: u16) -> Vec<u8> {
    let mut f = Frame::new();
    let progress = progress.min(1000);
    // Terrain.
    for idx in 0..63i32 {
        draw_terrain(&mut f, idx, flipped);
    }
    // Last-move highlight.
    let last = snapshot.history.last().filter(|m| m.src < 63 && m.dst < 63);
    if let Some(mv) = last {
        for sq in [mv.src as i32, mv.dst as i32] {
            let d = display_index(sq, flipped);
            f.blend_rect((d % 7) * SQ, (d / 7) * SQ, SQ, SQ, LAST_WASH, 32, 100);
        }
    }
    // Grid.
    for i in 0..=7i32 {
        f.fill_rect(i * SQ, 0, 1, HEIGHT as i32, GRID);
    }
    for i in 0..=9i32 {
        f.fill_rect(0, i * SQ, WIDTH as i32, 1, GRID);
    }
    // Pieces, with the moved piece interpolated when mid-animation.
    let anim = if progress < 1000 { last } else { None };
    let anim_dst = anim.map(|m| m.dst as usize);
    for (i, cell) in snapshot.board.iter().take(63).enumerate() {
        if let Some(p) = cell {
            if anim_dst == Some(i) {
                continue;
            }
            let (cx, cy) = cell_center(i as i32, flipped);
            draw_piece(&mut f, p, cx, cy);
        }
    }
    if let Some(mv) = anim {
        if let Some(Some(p)) = snapshot.board.get(mv.dst as usize) {
            let (ax, ay) = cell_center(mv.src as i32, flipped);
            let (bx, by) = cell_center(mv.dst as i32, flipped);
            let t = progress as f32 / 1000.0;
            // River jumps (span > 1 square) arc; steps glide. Pure
            // function of (src, dst, progress): seek-safe.
            let span = ((mv.dst as i32 / 7) - (mv.src as i32 / 7)).abs()
                + ((mv.dst as i32 % 7) - (mv.src as i32 % 7)).abs();
            let arc_h = if span > 1 {
                SQ as f32 * 0.85
            } else {
                SQ as f32 * 0.1
            };
            let lift = (std::f32::consts::PI * t).sin();
            draw_piece(
                &mut f,
                p,
                ax + (bx - ax) * t,
                ay + (by - ay) * t - arc_h * lift,
            );
        }
    }
    // Terminal banner.
    if snapshot.status != WirePhase::Playing {
        let (headline, sub) = terminal_text(snapshot);
        let (bw, bh) = (WIDTH as i32, 104);
        let by = (HEIGHT as i32 - bh) / 2;
        f.fill_rect(0, by, bw, bh, BAND);
        f.fill_rect(0, by, bw, 3, GOLD);
        f.fill_rect(0, by + bh - 3, bw, 3, GOLD);
        f.text_centered(&headline, WIDTH as i32 / 2, by + 18, 4, FACE);
        if !sub.is_empty() {
            f.text_centered(&sub, WIDTH as i32 / 2, by + 66, 2, GOLD);
        }
    }
    debug_assert_eq!(f.px.len(), FRAME_BYTES);
    f.px
}

fn terminal_text(snapshot: &WireSnapshot) -> (String, String) {
    let sub: String = snapshot
        .reason
        .chars()
        .map(|c| c.to_ascii_uppercase())
        .take(30)
        .collect();
    let headline = match snapshot.status {
        WirePhase::Drawn => "DRAW".to_string(),
        WirePhase::Won | WirePhase::Forfeited => match snapshot.winner {
            Some(w) => format!("{} WINS", w.name()),
            None => "GAME OVER".to_string(),
        },
        WirePhase::Playing => String::new(),
    };
    (headline, sub)
}
