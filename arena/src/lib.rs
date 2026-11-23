//! Jungle Arena entrant (`jungle:arena/competitor@1.0.0`).
//!
//! Game logic lives in `jungle-engine` (shared with the standalone game);
//! this crate adds the snapshot adapter, the embedded software renderer
//! and the wit-bindgen guest shim. The shim is wasm-only so the adapter
//! and renderer stay natively testable. Per-instance state is limited to
//! the `init` settings; strategy keeps no state across calls, so
//! `render` can never perturb `choose-move` and instances are isolated.

pub mod adapter;
pub mod font;
pub mod identity;
pub mod render;
pub mod theme;

#[cfg(target_arch = "wasm32")]
mod guest {
    use crate::adapter::{
        choose_index, WireLevel, WireMove, WirePhase, WirePiece, WireSettings, WireSide,
        WireSnapshot,
    };
    use crate::identity;
    use crate::render::draw_frame;
    use jungle_engine::movegen::Piece;
    use std::sync::Mutex;

    mod bindings {
        wit_bindgen::generate!({
            path: "../wit",
            world: "jungle:arena/competitor",
            generate_all,
        });
    }

    use bindings::exports::jungle::arena::game::{
        Animal, Guest, Level, Metadata, Phase, Piece as WitPiece, PlyMove, Settings, Side, Snapshot,
    };

    static SETTINGS: Mutex<Option<WireSettings>> = Mutex::new(None);

    fn current_settings() -> WireSettings {
        let guard = SETTINGS
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        (*guard).unwrap_or_default()
    }

    fn conv_side(s: Side) -> WireSide {
        match s {
            Side::Red => WireSide::Red,
            Side::Blue => WireSide::Blue,
        }
    }
    fn conv_animal(a: Animal) -> Piece {
        match a {
            Animal::Rat => Piece::Rat,
            Animal::Cat => Piece::Cat,
            Animal::Dog => Piece::Dog,
            Animal::Wolf => Piece::Wolf,
            Animal::Leopard => Piece::Leopard,
            Animal::Tiger => Piece::Tiger,
            Animal::Lion => Piece::Lion,
            Animal::Elephant => Piece::Elephant,
        }
    }
    fn conv_level(l: Level) -> WireLevel {
        match l {
            Level::Easy => WireLevel::Easy,
            Level::Medium => WireLevel::Medium,
            Level::Hard => WireLevel::Hard,
        }
    }
    fn conv_phase(p: Phase) -> WirePhase {
        match p {
            Phase::Playing => WirePhase::Playing,
            Phase::Won => WirePhase::Won,
            Phase::Drawn => WirePhase::Drawn,
            Phase::Forfeited => WirePhase::Forfeited,
        }
    }
    fn conv_piece(p: WitPiece) -> WirePiece {
        WirePiece {
            owner: conv_side(p.owner),
            kind: conv_animal(p.kind),
        }
    }
    fn conv_move(m: PlyMove) -> WireMove {
        WireMove {
            src: m.src,
            dst: m.dst,
        }
    }
    fn conv_snapshot(s: Snapshot) -> WireSnapshot {
        WireSnapshot {
            rev: s.rev,
            // Only the first 63 board cells are consumed. History is capped
            // at 4096 before copying; render uses its last move, while the
            // adapter may validate the full replay for search context.
            board: s
                .board
                .into_iter()
                .take(63)
                .map(|c| c.map(conv_piece))
                .collect(),
            first_side: conv_side(s.first_side),
            to_play: conv_side(s.to_play),
            history: {
                let skip = s.history.len().saturating_sub(4096);
                s.history.into_iter().skip(skip).map(conv_move).collect()
            },
            no_capture_plies: s.no_capture_plies,
            status: conv_phase(s.status),
            winner: s.winner.map(conv_side),
            reason: s.reason,
        }
    }

    struct Component;

    impl Guest for Component {
        fn info() -> Metadata {
            Metadata {
                title: identity::title(),
                game_version: identity::GAME_VERSION.to_string(),
                model: identity::MODEL.to_string(),
                code_agent: identity::CODE_AGENT.to_string(),
                model_platform: identity::MODEL_PLATFORM.to_string(),
                github_url: identity::GITHUB_URL.to_string(),
                engine_version: jungle_engine::VERSION.to_string(),
                runtime: identity::RUNTIME.to_string(),
                rules_id: jungle_engine::RULES_ID.to_string(),
                rules_digest: jungle_engine::RULES_DIGEST.to_string(),
            }
        }

        fn init(config: Settings) {
            let ws = WireSettings {
                seat: conv_side(config.seat),
                difficulty: conv_level(config.difficulty),
                seed: config.seed,
            };
            let mut guard = SETTINGS
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            *guard = Some(ws);
        }

        fn choose_move(state: Snapshot, legal: Vec<PlyMove>, node_budget: u32) -> u32 {
            let snapshot = conv_snapshot(state);
            // A real position has far fewer than this many legal moves.
            // Keeping a prefix preserves valid indices into the host list.
            let legal: Vec<WireMove> = legal.into_iter().take(4096).map(conv_move).collect();
            let settings = current_settings();
            choose_index(&snapshot, &legal, node_budget, &settings)
        }

        fn render(state: Snapshot, flipped: bool, progress: u16) {
            let snapshot = conv_snapshot(state);
            let rgba = draw_frame(&snapshot, flipped, progress);
            bindings::jungle::arena::display::present(
                crate::render::WIDTH as u16,
                crate::render::HEIGHT as u16,
                &rgba,
            );
        }
    }

    bindings::export!(Component with_types_in bindings);
}
