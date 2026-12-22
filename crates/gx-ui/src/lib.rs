//! The menu kit every game shares: cards, fitted text, fades, the studio logo
//! and the short path to first play. Presentation only; no sim system reads
//! any of it.
#![allow(clippy::too_many_arguments, clippy::type_complexity)]

pub mod card;
pub mod first_play;
pub mod fit;
pub mod studio_logo;
pub mod transition;

use bevy::state::state::FreelyMutableState;

#[doc(hidden)]
pub use gamebient_input;

/// What the shared screens need to know of a game's state enum and fonts.
pub trait MenuFlow: FreelyMutableState + Copy {
    /// The title screen.
    const MENU: Self;
    /// Where `?instant=1` lands: how-to-play for a player who has never seen
    /// it, the title otherwise.
    fn instant_entry(seen_how_to_play: bool) -> Self;
    /// The studio card's two faces: `[STUDIO, STUDIO_ITALIC]`.
    fn studio_faces() -> [&'static fit::Face; 2];
}

/// A game's `src/ui/fit.rs`: this crate's `fit`, with the width of the game's
/// own view.
///
/// ```ignore
/// gx_ui::fit_for!(GAME_WIDTH, GAME_HEIGHT);
/// ```
#[macro_export]
macro_rules! fit_for {
    ($width:expr, $height:expr) => {
        pub use $crate::fit::*;

        /// Width of this game's view in UI pixels. Every `Face` the game
        /// declares takes it as `view_w`.
        pub const UI_WIDTH: f32 = $crate::fit::ui_width($width, $height);

        /// [`UI_WIDTH`], as a call.
        pub const fn ui_width() -> f32 {
            UI_WIDTH
        }
    };
}

/// A game's `src/ui/transition.rs`: this crate's `transition`, over the game's
/// state enum.
///
/// ```ignore
/// gx_ui::transition_for!(GameState);
/// ```
///
/// A type the game declares beside it (its own `Pulse`, say) wins over the
/// shared one of the same name.
#[macro_export]
macro_rules! transition_for {
    ($state:ty) => {
        pub use $crate::transition::*;

        pub type ScreenFade = $crate::transition::ScreenFade<$state>;

        pub fn spawn_fade_overlay(
            commands: ::bevy::prelude::Commands,
            fade: ::bevy::prelude::Res<ScreenFade>,
        ) {
            $crate::transition::spawn_fade_overlay(commands, fade);
        }

        pub fn update_fade(
            time: ::bevy::prelude::Res<::bevy::prelude::Time>,
            fade: ::bevy::prelude::ResMut<ScreenFade>,
            next_state: ::bevy::prelude::ResMut<::bevy::prelude::NextState<$state>>,
            overlay: ::bevy::prelude::Query<
                &mut ::bevy::prelude::BackgroundColor,
                ::bevy::prelude::With<FadeOverlay>,
            >,
        ) {
            $crate::transition::update_fade(time, fade, next_state, overlay);
        }
    };
}

/// A game's `src/ui/first_play.rs`: this crate's `first_play`, over the game's
/// state enum and under the game's package name.
///
/// ```ignore
/// gx_ui::first_play_for!(GameState);
/// ```
#[macro_export]
macro_rules! first_play_for {
    ($state:ty) => {
        pub use $crate::first_play::*;

        /// Added by `UiPlugin`.
        pub struct FirstPlayPlugin;

        impl ::bevy::prelude::Plugin for FirstPlayPlugin {
            fn build(&self, app: &mut ::bevy::prelude::App) {
                app.add_plugins($crate::first_play::FirstPlayPlugin::<$state>::new(env!(
                    "CARGO_PKG_NAME"
                )));
            }
        }

        pub fn collect_menu_input(
            input: ::bevy::prelude::Res<$crate::gamebient_input::GameInput>,
            pointer: ::bevy::prelude::Res<PointerConfirm>,
            mouse: Option<
                ::bevy::prelude::Res<::bevy::prelude::ButtonInput<::bevy::prelude::MouseButton>>,
            >,
            touches: Option<::bevy::prelude::Res<::bevy::prelude::Touches>>,
            fade: Option<::bevy::prelude::Res<$crate::transition::ScreenFade<$state>>>,
            menu: ::bevy::prelude::ResMut<MenuInput>,
        ) {
            $crate::first_play::collect_menu_input(input, pointer, mouse, touches, fade, menu);
        }
    };
}

/// A game's `src/ui/studio_logo.rs`: this crate's `studio_logo`, over the
/// game's state enum. The game implements [`MenuFlow`] for that enum.
///
/// ```ignore
/// gx_ui::studio_logo_for!(GameState);
/// ```
#[macro_export]
macro_rules! studio_logo_for {
    ($state:ty) => {
        pub use $crate::studio_logo::*;

        pub fn spawn_studio_logo(
            commands: ::bevy::prelude::Commands,
            asset_server: ::bevy::prelude::Res<::bevy::prelude::AssetServer>,
            instant: ::bevy::prelude::Res<$crate::first_play::InstantPlay>,
        ) {
            $crate::studio_logo::spawn_studio_logo::<$state>(commands, asset_server, instant);
        }

        pub fn advance_studio_logo(
            time: ::bevy::prelude::Res<::bevy::prelude::Time>,
            timer: ::bevy::prelude::ResMut<StudioLogoTimer>,
            menu: ::bevy::prelude::Res<$crate::first_play::MenuInput>,
            instant: ::bevy::prelude::Res<$crate::first_play::InstantPlay>,
            seen: ::bevy::prelude::Res<$crate::first_play::SeenHowToPlay>,
            fade: ::bevy::prelude::ResMut<$crate::transition::ScreenFade<$state>>,
            settle: ::bevy::prelude::Query<
                &mut ::bevy::prelude::UiTransform,
                ::bevy::prelude::With<StudioLogoSettle>,
            >,
        ) {
            $crate::studio_logo::advance_studio_logo::<$state>(
                time, timer, menu, instant, seen, fade, settle,
            );
        }
    };
}
