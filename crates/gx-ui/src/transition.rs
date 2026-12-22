//! The fade every state change passes through, and the prompt pulse. Generic
//! over the game's state enum: a game names `ScreenFade<GameState>` once, as a
//! type alias.

use bevy::prelude::*;
use bevy::state::state::FreelyMutableState;

/// Default fade half-duration (fade-out or fade-in) in seconds.
pub const DEFAULT_FADE_SECS: f32 = 0.4;

/// Boot fade-in duration (black → studio logo) in seconds.
pub const BOOT_FADE_SECS: f32 = 0.6;

/// Fade used when a player's input cuts a screen short on the way to first
/// play (a skipped studio logo on the web, the instant-play hop): quick, but
/// still a fade and never a hard cut.
pub const QUICK_FADE_SECS: f32 = 0.2;

/// Full-screen fade driver. Screens request state changes through this so
/// every transition passes through a fade-to-black instead of a hard cut.
#[derive(Resource)]
pub struct ScreenFade<S: States> {
    phase: FadePhase<S>,
    /// Overlay opacity: 0.0 = invisible, 1.0 = fully black.
    alpha: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum FadePhase<S> {
    Idle,
    FadingOut { target: S, duration: f32 },
    FadingIn { duration: f32 },
}

impl<S: States> Default for ScreenFade<S> {
    fn default() -> Self {
        Self {
            phase: FadePhase::Idle,
            alpha: 0.0,
        }
    }
}

impl<S: States + Copy> ScreenFade<S> {
    /// Boot configuration: screen starts fully black and fades in over the
    /// studio logo.
    pub fn boot() -> Self {
        Self {
            phase: FadePhase::FadingIn {
                duration: BOOT_FADE_SECS,
            },
            alpha: 1.0,
        }
    }

    /// Requests a fade-out into `target`. Returns false (and does nothing)
    /// if a fade is already in progress.
    pub fn request(&mut self, target: S) -> bool {
        self.request_with(target, DEFAULT_FADE_SECS)
    }

    /// Like [`Self::request`] with an explicit fade-out/fade-in duration.
    pub fn request_with(&mut self, target: S, duration: f32) -> bool {
        let duration = duration.max(f32::EPSILON);
        if self.phase != FadePhase::Idle {
            return false;
        }
        self.phase = FadePhase::FadingOut { target, duration };
        true
    }

    /// Like [`Self::request`], but also accepted while the current screen is
    /// still fading in: the fade-in is cut short and the fade-out starts from
    /// the overlay's present alpha. Only a fade-out in progress rejects it.
    ///
    /// For the screens on the way to first play (studio logo, title,
    /// how-to-play), so a press made while one of them is still arriving is
    /// acted on instead of dropped. Everything else keeps [`Self::request`].
    pub fn request_eager(&mut self, target: S) -> bool {
        self.request_eager_with(target, DEFAULT_FADE_SECS)
    }

    /// [`Self::request_eager`] with an explicit fade-out/fade-in duration.
    pub fn request_eager_with(&mut self, target: S, duration: f32) -> bool {
        if self.is_fading_out() {
            return false;
        }
        self.phase = FadePhase::FadingOut {
            target,
            duration: duration.max(f32::EPSILON),
        };
        true
    }

    pub fn is_idle(&self) -> bool {
        self.phase == FadePhase::Idle
    }

    /// The current screen is arriving (overlay going from black to clear).
    pub fn is_fading_in(&self) -> bool {
        matches!(self.phase, FadePhase::FadingIn { .. })
    }

    /// The current screen is leaving; the next state is already decided.
    pub fn is_fading_out(&self) -> bool {
        matches!(self.phase, FadePhase::FadingOut { .. })
    }

    pub fn alpha(&self) -> f32 {
        self.alpha
    }

    /// Advances the fade by `dt` seconds. Returns the target state exactly
    /// once, at the moment the fade-out completes (screen fully black).
    pub fn tick(&mut self, dt: f32) -> Option<S> {
        match self.phase {
            FadePhase::Idle => None,
            FadePhase::FadingOut { target, duration } => {
                self.alpha = (self.alpha + dt / duration).min(1.0);
                if self.alpha >= 1.0 {
                    self.phase = FadePhase::FadingIn { duration };
                    Some(target)
                } else {
                    None
                }
            }
            FadePhase::FadingIn { duration } => {
                self.alpha = (self.alpha - dt / duration).max(0.0);
                if self.alpha <= 0.0 {
                    self.phase = FadePhase::Idle;
                }
                None
            }
        }
    }
}

/// Marker for the persistent full-screen fade overlay node.
#[derive(Component)]
pub struct FadeOverlay;

/// Spawns the fade overlay above all other UI. Alpha starts at the boot
/// fade's value so the first frame is already black.
pub fn spawn_fade_overlay<S: States + Copy>(mut commands: Commands, fade: Res<ScreenFade<S>>) {
    commands.spawn((
        FadeOverlay,
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            position_type: PositionType::Absolute,
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, fade.alpha())),
        GlobalZIndex(1000),
    ));
}

/// Ticks the fade, applies the deferred state switch, and syncs the overlay.
pub fn update_fade<S: FreelyMutableState + Copy>(
    time: Res<Time>,
    mut fade: ResMut<ScreenFade<S>>,
    mut next_state: ResMut<NextState<S>>,
    mut overlay: Query<&mut BackgroundColor, With<FadeOverlay>>,
) {
    step_fade(time.delta_secs(), &mut fade, &mut next_state);
    paint_overlay(&fade, &mut overlay);
}

/// The half of [`update_fade`] the sim depends on: it leaves `Playing` when a
/// fade requested at the end of a run completes. For a game whose headless
/// build has no overlay; pair it with [`sync_fade_overlay`].
pub fn tick_fade<S: FreelyMutableState + Copy>(
    time: Res<Time>,
    mut fade: ResMut<ScreenFade<S>>,
    mut next_state: ResMut<NextState<S>>,
) {
    step_fade(time.delta_secs(), &mut fade, &mut next_state);
}

/// The render half of [`update_fade`]: the overlay's alpha follows the fade.
pub fn sync_fade_overlay<S: States + Copy>(
    fade: Res<ScreenFade<S>>,
    mut overlay: Query<&mut BackgroundColor, With<FadeOverlay>>,
) {
    paint_overlay(&fade, &mut overlay);
}

fn step_fade<S: FreelyMutableState + Copy>(
    dt: f32,
    fade: &mut ScreenFade<S>,
    next_state: &mut NextState<S>,
) {
    if let Some(target) = fade.tick(dt) {
        next_state.set(target);
    }
}

fn paint_overlay<S: States + Copy>(
    fade: &ScreenFade<S>,
    overlay: &mut Query<&mut BackgroundColor, With<FadeOverlay>>,
) {
    if let Ok(mut bg) = overlay.single_mut()
        && bg.0.alpha() != fade.alpha()
    {
        *bg = BackgroundColor(Color::srgba(0.0, 0.0, 0.0, fade.alpha()));
    }
}

/// Sinusoidal alpha pulse for prompt text ("PRESS ENTER TO START" etc.).
#[derive(Component)]
pub struct Pulse {
    pub speed: f32,
    pub min: f32,
    pub max: f32,
}

/// Animates the alpha of any `Text` tagged with `Pulse`.
pub fn pulse_text(time: Res<Time>, mut query: Query<(&Pulse, &mut TextColor)>) {
    let t = time.elapsed_secs();
    for (pulse, mut color) in &mut query {
        let a = pulse.min + (pulse.max - pulse.min) * (0.5 + 0.5 * (t * pulse.speed).sin());
        color.0.set_alpha(a);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    enum GameState {
        #[default]
        Menu,
        Playing,
    }
    type ScreenFade = super::ScreenFade<GameState>;

    #[test]
    fn boot_fade_in_reaches_idle() {
        let mut fade = ScreenFade::boot();
        assert!(!fade.is_idle());
        assert_eq!(fade.tick(0.3), None);
        assert!(fade.alpha() > 0.0 && fade.alpha() < 1.0);
        assert_eq!(fade.tick(0.4), None);
        assert!(fade.is_idle());
        assert_eq!(fade.alpha(), 0.0);
    }

    #[test]
    fn request_fades_out_emits_target_once_then_fades_in() {
        let mut fade = ScreenFade::default();
        assert!(fade.request(GameState::Playing));
        assert_eq!(fade.tick(0.2), None);
        // Fade-out completes: target emitted exactly once, screen fully black.
        assert_eq!(fade.tick(0.3), Some(GameState::Playing));
        assert_eq!(fade.alpha(), 1.0);
        assert_eq!(fade.tick(0.2), None);
        assert_eq!(fade.tick(0.3), None);
        assert!(fade.is_idle());
    }

    #[test]
    fn request_while_busy_is_rejected() {
        let mut fade = ScreenFade::default();
        assert!(fade.request(GameState::Playing));
        assert!(!fade.request(GameState::Menu));
        fade.tick(0.5); // completes the fade-out
        assert!(!fade.request(GameState::Menu)); // still fading in
    }

    #[test]
    fn eager_request_cuts_a_fade_in_short_from_its_present_alpha() {
        let mut fade = ScreenFade::boot();
        fade.tick(0.3); // half way through the 0.6 s boot fade-in
        let alpha = fade.alpha();
        assert!(fade.is_fading_in() && alpha > 0.4 && alpha < 0.6);
        // The plain request still drops it; the eager one takes it.
        assert!(!fade.request(GameState::Menu));
        assert!(fade.request_eager(GameState::Menu));
        assert!(fade.is_fading_out());
        assert_eq!(fade.alpha(), alpha, "no jump in the overlay");
        // Only the rest of the way to black is left: well under a full fade.
        assert_eq!(fade.tick(0.1), None);
        assert_eq!(fade.tick(0.15), Some(GameState::Menu));
    }

    #[test]
    fn eager_request_is_rejected_only_while_fading_out() {
        let mut fade = ScreenFade::default();
        assert!(fade.request_eager(GameState::Playing), "idle accepts");
        assert!(!fade.request_eager(GameState::Menu), "already leaving");
        assert_eq!(fade.tick(0.5), Some(GameState::Playing));
        assert!(fade.request_eager(GameState::Menu), "fading in accepts");
    }

    #[test]
    fn non_positive_duration_is_clamped_not_soft_locked() {
        let mut fade = ScreenFade::default();
        assert!(fade.request_with(GameState::Menu, 0.0));
        // One tick at any dt must complete the fade-out (no NaN, no lock).
        assert_eq!(fade.tick(0.016), Some(GameState::Menu));
        fade.tick(1.0);
        assert!(fade.is_idle());
    }
}
