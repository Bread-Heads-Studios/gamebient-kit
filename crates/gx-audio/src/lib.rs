//! The Gamebient house chip, shared by every game.
//!
//! * [`chip`]: the sound chip (pulse, triangle, noise voices) and note helpers.
//! * [`tracker`]: songs and SFX programs played on the chip, baked to WAV.
//! * [`house`]: the house SFX programs every game starts from.
//! * [`synth`]: the sample rate, master gain and in-memory WAV builder.
//!
//! Everything here is pure: no systems, no resources. A game keeps its own
//! `audio/mod.rs` (the bus, the SFX and music tables) and re-exports these
//! modules so existing `crate::game::audio::chip` paths keep working.

pub mod chip;
pub mod house;
pub mod synth;
pub mod tracker;
