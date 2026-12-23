//! Cabinet frame: bezel art behind the letterboxed game and, on portrait
//! displays, a marquee band above it. See docs/conventions.md, "Cabinet
//! frame".
//!
//! Native only. `FramePlugin` exists on every target so `main.rs` needs no
//! `cfg`, but on wasm it does nothing: there the host page draws the frame.
//! The parts compiled everywhere are [`Highlight`], the message games write,
//! and [`FrameGame`], what a game tells the frame.

pub mod highlight;

#[cfg(not(target_arch = "wasm32"))]
pub mod art;
#[cfg(not(target_arch = "wasm32"))]
pub mod best_score;
#[cfg(not(target_arch = "wasm32"))]
pub mod bezel;
pub mod brightness;
#[cfg(not(target_arch = "wasm32"))]
pub mod camera;
#[cfg(not(target_arch = "wasm32"))]
pub mod caption;
#[cfg(not(target_arch = "wasm32"))]
pub mod driver;
#[cfg(not(target_arch = "wasm32"))]
pub mod layout;
#[cfg(not(target_arch = "wasm32"))]
pub mod marquee;

pub use brightness::FramePhase;
pub use highlight::Highlight;

/// The frame camera's marker, re-exported on every target so game code can
/// write `Without<crate::frame::FrameCamera>` in a camera query. Naming the
/// marker is not a read of display state.
pub use crate::display::FrameCamera;

use bevy::prelude::*;

/// Render layer of every frame sprite and of the frame camera, so game
/// cameras never draw the frame and the frame camera never draws the game.
pub const FRAME_LAYER: usize = 31;

/// Whether the frame runs. `GX_FRAME` = `off`, `0`, `false` or `no` (any case)
/// always disables it; `on`, `1`, `true` or `yes` enables it; anything else
/// counts as unset. Under a dev
/// harness (the `capture` feature, which `autopilot` and `record` imply) it
/// is off unless `GX_FRAME=on`, so footage and cover shots keep their framing.
pub fn frame_enabled(gx_frame: Option<&str>, harness: bool) -> bool {
    match gx_frame.map(str::trim) {
        Some(value)
            if ["off", "0", "false", "no"]
                .iter()
                .any(|w| value.eq_ignore_ascii_case(w)) =>
        {
            false
        }
        Some(value)
            if ["on", "1", "true", "yes"]
                .iter()
                .any(|w| value.eq_ignore_ascii_case(w)) =>
        {
            true
        }
        _ => !harness,
    }
}

/// What the frame reads from a game. Read-only: the frame writes nothing the
/// game or the sim owns.
pub trait FrameGame: Send + Sync + 'static {
    type State: States + Copy;
    type Score: Resource;
    type Paused: Resource;
    /// The game's package name, `env!("CARGO_PKG_NAME")`: it names the
    /// best-score file, so it must not change once the game has shipped.
    const PACKAGE: &'static str;
    /// The score order: `game::scoring::HIGHER_SCORE_IS_BETTER`.
    const HIGHER_SCORE_IS_BETTER: bool;
    /// The game's `cfg!(feature = "capture")`: footage keeps its framing.
    const CAPTURE: bool;
    /// The frame's view of a game state. A run ends on entering
    /// `FramePhase::GameOver`; a state that is neither play nor an end card
    /// is `Attract`.
    fn phase(state: Self::State) -> FramePhase;
    /// The run's leaderboard score.
    fn score(score: &Self::Score) -> u32;
    fn is_paused(paused: &Self::Paused) -> bool;
}

/// Draws the cabinet frame. Add it in `main.rs` only, after `DisplayPlugin`.
/// It must never be added by `GamePlugin`: the headless verifier builds
/// `GamePlugin` alone and has to stay free of it.
pub struct FramePlugin<G>(std::marker::PhantomData<G>);

impl<G> Default for FramePlugin<G> {
    fn default() -> Self {
        Self(std::marker::PhantomData)
    }
}

impl<G: FrameGame> Plugin for FramePlugin<G> {
    #[cfg(not(target_arch = "wasm32"))]
    fn build(&self, app: &mut App) {
        use crate::display::FrameInsets;

        // `HostBridgePlugin` registers it too; `add_message` is idempotent.
        // Registered here so the frame does not depend on plugin order.
        app.add_message::<Highlight>();
        app.init_resource::<FrameInsets>();
        let gx_frame = std::env::var("GX_FRAME").ok();
        if !frame_enabled(gx_frame.as_deref(), G::CAPTURE) {
            // Off: the game takes the whole window, as if no frame existed.
            app.insert_resource(FrameInsets::default());
            return;
        }

        app.insert_resource(driver::FrameRuntime::from_env::<G>())
            .insert_resource(driver::FrameGeometry::empty())
            .add_systems(
                Startup,
                (
                    camera::spawn_frame_camera,
                    art::load_frame_art,
                    bezel::spawn_bezel,
                    marquee::spawn_marquee,
                )
                    .chain(),
            )
            .add_systems(
                Update,
                (
                    camera::skip_redundant_writeback,
                    driver::apply_layout,
                    driver::watch_game_over::<G>,
                    driver::finish_pending_run::<G>,
                    driver::step_frame::<G>,
                    bezel::layout_bezel,
                    bezel::paint_bezel,
                    marquee::layout_marquee,
                    marquee::paint_marquee,
                )
                    .chain(),
            );
    }

    #[cfg(target_arch = "wasm32")]
    fn build(&self, _app: &mut App) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn off_disables_the_frame() {
        assert!(!frame_enabled(Some("off"), false));
        assert!(!frame_enabled(Some(" OFF "), false));
        assert!(!frame_enabled(Some("off"), true));
    }

    #[test]
    fn the_usual_off_and_on_words_are_understood() {
        for off in ["0", "false", "FALSE", "no", " No "] {
            assert!(!frame_enabled(Some(off), false), "{off}");
            assert!(!frame_enabled(Some(off), true), "{off}");
        }
        for on in ["1", "true", "True", "yes", "YES"] {
            assert!(frame_enabled(Some(on), false), "{on}");
            assert!(frame_enabled(Some(on), true), "{on}");
        }
    }

    #[test]
    fn the_frame_is_on_by_default() {
        assert!(frame_enabled(None, false));
        assert!(frame_enabled(Some(""), false));
        assert!(frame_enabled(Some("anything"), false));
    }

    #[test]
    fn dev_harnesses_need_to_ask_for_the_frame() {
        assert!(!frame_enabled(None, true));
        assert!(frame_enabled(Some("on"), true));
        assert!(frame_enabled(Some("ON"), true));
    }
}
