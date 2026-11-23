//! Fixture opponent for the conformance host: implements the same WIT,
//! always returns legal index 0, and draws a deliberately plain,
//! distinguishable board (checkerboard + block-letter pieces). It exists
//! so the release component can be match-tested against *something else*
//! locally. Not an entrant.

#[path = "../../arena/src/font.rs"]
mod font;

pub const WIDTH: usize = 448;
pub const HEIGHT: usize = 576;
pub const FRAME_BYTES: usize = WIDTH * HEIGHT * 4;
const SQ: i32 = 64;
const WATER: [i32; 12] = [22, 23, 25, 26, 29, 30, 32, 33, 36, 37, 39, 40];
const LETTERS: [char; 9] = ['?', 'R', 'C', 'D', 'W', 'L', 'T', 'N', 'E'];

type Rgb = [u8; 3];

/// Minimal framebuffer (rects + bitmap text only).
struct Fb(Vec<u8>);
impl Fb {
    fn set(&mut self, x: i32, y: i32, c: Rgb) {
        if x >= 0 && y >= 0 && (x as usize) < WIDTH && (y as usize) < HEIGHT {
            let i = (y as usize * WIDTH + x as usize) * 4;
            self.0[i..i + 3].copy_from_slice(&c);
            self.0[i + 3] = 255;
        }
    }
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.set(xx, yy, c);
            }
        }
    }
    fn text(&mut self, s: &str, x: i32, y: i32, scale: i32, c: Rgb) {
        let mut cx = x;
        for ch in s.chars() {
            for (ry, row) in font::glyph_rows(ch).iter().enumerate() {
                for (rx, b) in row.bytes().enumerate() {
                    if b == b'#' {
                        self.rect(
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
}

/// Draw the fixture board. `cells`: <=63 entries of (is_red, rank 1..=8).
pub fn draw(cells: &[Option<(bool, u8)>], flipped: bool, terminal: bool) -> Vec<u8> {
    let mut fb = Fb(vec![0u8; FRAME_BYTES]);
    for (i, cell) in (0..63).map(|i| (i, cells.get(i).copied().flatten())) {
        let d = if flipped { 62 - i } else { i };
        let (vr, vc) = ((d / 7) as i32, (d % 7) as i32);
        let (x, y) = (vc * SQ, vr * SQ);
        let base: Rgb = if WATER.contains(&(i as i32)) {
            [0, 200, 255]
        } else if i == 3 || i == 59 {
            [255, 220, 0]
        } else if [2, 4, 10, 52, 58, 60].contains(&i) {
            [255, 140, 0]
        } else if (vr + vc) % 2 == 0 {
            [240, 240, 240]
        } else {
            [30, 30, 30]
        };
        fb.rect(x, y, SQ, SQ, base);
        if let Some((is_red, rank)) = cell {
            let col: Rgb = if is_red { [220, 0, 0] } else { [0, 0, 220] };
            fb.rect(x + 8, y + 8, SQ - 16, SQ - 16, col);
            let letter = LETTERS.get(rank as usize).copied().unwrap_or('?');
            fb.text(&letter.to_string(), x + 22, y + 16, 4, [255, 255, 255]);
            fb.text(&(rank % 10).to_string(), x + 27, y + 48, 1, [255, 255, 255]);
        }
    }
    if terminal {
        fb.rect(0, HEIGHT as i32 / 2 - 24, WIDTH as i32, 48, [0, 0, 0]);
        let w = font::text_width("END", 4) as i32;
        fb.text(
            "END",
            WIDTH as i32 / 2 - w / 2,
            HEIGHT as i32 / 2 - 14,
            4,
            [255, 255, 0],
        );
    }
    fb.0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frame_shape() {
        let cells = vec![Some((true, 8u8))];
        let f = draw(&cells, false, true);
        assert_eq!(f.len(), FRAME_BYTES);
        assert!(f.chunks_exact(4).all(|p| p[3] == 255));
        assert_ne!(f, draw(&cells, true, true));
    }
}

#[cfg(target_arch = "wasm32")]
mod guest {
    use super::{draw, FRAME_BYTES, HEIGHT, WIDTH};

    mod bindings {
        wit_bindgen::generate!({
            path: "../wit",
            world: "jungle:arena/competitor",
            generate_all,
        });
    }

    use bindings::exports::jungle::arena::game::{
        Animal, Guest, Metadata, Phase, PlyMove, Settings, Side, Snapshot,
    };

    fn rank(a: Animal) -> u8 {
        match a {
            Animal::Rat => 1,
            Animal::Cat => 2,
            Animal::Dog => 3,
            Animal::Wolf => 4,
            Animal::Leopard => 5,
            Animal::Tiger => 6,
            Animal::Lion => 7,
            Animal::Elephant => 8,
        }
    }

    struct Component;

    impl Guest for Component {
        fn info() -> Metadata {
            Metadata {
                title: "Fixture Index-0".to_string(),
                game_version: "1.0.0".to_string(),
                model: "meta-muse-wonder-full-1.0-contributor".to_string(),
                code_agent: "Claude Code".to_string(),
                model_platform: "official".to_string(),
                github_url: "https://github.com/xmiao76/muse_jungle".to_string(),
                engine_version: String::new(),
                runtime: "Rust (wasm32-unknown-unknown) + wit-bindgen (fixture)".to_string(),
                rules_id: "desktop-jungle-v2".to_string(),
                rules_digest: "a457bbc009e975a9eafe5ff1f8fa40ca2548f2a689b121c8c4ed99dd0f3fdc57"
                    .to_string(),
            }
        }
        fn init(_config: Settings) {}
        fn choose_move(_state: Snapshot, _legal: Vec<PlyMove>, _node_budget: u32) -> u32 {
            0
        }
        fn render(state: Snapshot, flipped: bool, _progress: u16) {
            let cells: Vec<Option<(bool, u8)>> = state
                .board
                .iter()
                .take(63)
                .map(|c| c.map(|p| (p.owner == Side::Red, rank(p.kind))))
                .collect();
            let rgba = draw(&cells, flipped, state.status != Phase::Playing);
            debug_assert_eq!(rgba.len(), FRAME_BYTES);
            bindings::jungle::arena::display::present(WIDTH as u16, HEIGHT as u16, &rgba);
        }
    }

    bindings::export!(Component with_types_in bindings);
}
