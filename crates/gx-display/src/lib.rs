//! A game's shape on screen and the cabinet around it: the pinned size and
//! letterbox (`display`), and the native bezel, marquee and best-score file
//! (`frame`). Presentation only: never add either plugin to `GamePlugin`.
#![allow(clippy::too_many_arguments, clippy::type_complexity)]

pub mod display;
pub mod frame;
#[cfg(not(target_arch = "wasm32"))]
pub mod lint;

pub use display::*;

/// The checks every game runs on its own size and sources. Put it in the
/// game's `src/display.rs`:
///
/// ```ignore
/// gx_display::display_tests!(GAME_WIDTH, GAME_HEIGHT);
/// ```
#[macro_export]
macro_rules! display_tests {
    ($width:expr, $height:expr) => {
        #[cfg(test)]
        mod display_tests {
            use super::*;

            #[test]
            fn game_size_is_a_sanctioned_ratio_with_a_720_short_side() {
                let size = ($width, $height);
                assert!(
                    matches!(size, (960, 720) | (720, 720) | (720, 960)),
                    "GAME_WIDTH x GAME_HEIGHT must be 960x720, 720x720 or 720x960, got {size:?}"
                );
            }

            /// The verifier has no window, so a sim system that reads the
            /// viewport forks on the display the run was played on. A dev
            /// harness or presentation system under `src/game/` that needs
            /// the size carries `allow-display: <reason>` on the line.
            #[test]
            fn game_code_does_not_read_display_state() {
                let hits =
                    $crate::lint::display_reads(std::path::Path::new(env!("CARGO_MANIFEST_DIR")));
                assert!(
                    hits.is_empty(),
                    "display state named in the sim sources (presentation only):\n{}",
                    hits.join("\n")
                );
            }

            #[test]
            fn camera_queries_exclude_the_frame_camera() {
                let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
                let hits = $crate::lint::camera_query_offenders(&src);
                assert!(
                    hits.is_empty(),
                    "camera queries that do not exclude FrameCamera:\n{}",
                    hits.join("\n")
                );
            }
        }
    };
}

/// A game's `src/display.rs`, below its `GAME_WIDTH` and `GAME_HEIGHT`: this
/// crate's `display` at the game's size, and the checks every game runs on it
/// (`display_tests!`).
///
/// ```ignore
/// pub const GAME_WIDTH: u32 = 960;
/// pub const GAME_HEIGHT: u32 = 720;
/// gx_display::display_for!(GAME_WIDTH, GAME_HEIGHT);
/// ```
#[macro_export]
macro_rules! display_for {
    ($width:expr, $height:expr) => {
        pub use $crate::display::*;

        /// The game's pinned size in physical pixels.
        pub const SIZE: ::bevy::math::UVec2 = ::bevy::math::UVec2::new($width, $height);

        /// The primary window, at this game's size.
        pub fn game_window(title: &str) -> ::bevy::window::Window {
            $crate::display::game_window(title, SIZE, cfg!(feature = "capture"))
        }

        /// The shared display plugin, at this game's size.
        pub struct DisplayPlugin;

        impl ::bevy::app::Plugin for DisplayPlugin {
            fn build(&self, app: &mut ::bevy::app::App) {
                app.add_plugins($crate::display::DisplayPlugin { size: SIZE });
            }
        }

        $crate::display_tests!($width, $height);
    };
}

/// The rest of a game's `src/frame.rs`, below its [`frame::FrameGame`]: this
/// crate's `frame`, reading that game.
///
/// ```ignore
/// gx_display::frame_for!(Frame);
/// ```
#[macro_export]
macro_rules! frame_for {
    ($game:ty) => {
        pub use $crate::frame::*;

        /// The cabinet frame around this game. Add it in `main.rs` only,
        /// never in `GamePlugin`.
        pub struct FramePlugin;

        impl ::bevy::app::Plugin for FramePlugin {
            fn build(&self, app: &mut ::bevy::app::App) {
                app.add_plugins($crate::frame::FramePlugin::<$game>::default());
            }
        }

        /// The best-score file, at this game's own path.
        #[cfg(not(target_arch = "wasm32"))]
        pub mod best_score {
            pub use $crate::frame::best_score::*;

            pub fn best_score_path_from_env() -> Option<std::path::PathBuf> {
                $crate::frame::best_score::best_score_path_from_env(env!("CARGO_PKG_NAME"))
            }
        }
    };
}
