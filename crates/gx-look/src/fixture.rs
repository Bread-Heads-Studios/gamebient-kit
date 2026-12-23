//! A stand-in game's contract for the tests that need a whole one: a few
//! roles, every end-card role, a string, a slot, and two built-in packs.

use bevy::color::Color;

use crate::{Contract, Packs, ParamKind, ParamSpec, RecipeSpec, ShapeSpec, SlotSpec, StringSpec};

static PACKS: Packs = Packs {
    embedded: &[
        (
            "night-shift",
            &[(
                "look.json",
                include_bytes!("../tests/fixtures/night-shift/look.json"),
            )],
        ),
        (
            "sample-sponsor",
            &[
                (
                    "logo.png",
                    include_bytes!("../tests/fixtures/sample-sponsor/logo.png"),
                ),
                (
                    "look.json",
                    include_bytes!("../tests/fixtures/sample-sponsor/look.json"),
                ),
            ],
        ),
    ],
    fetchable: &[],
};

pub static LOOK: Contract = Contract {
    palette: &[
        ("ink", Color::srgb(0.02, 0.03, 0.06)),
        ("night", Color::srgb(0.05, 0.05, 0.15)),
        ("dusk", Color::srgb(0.20, 0.13, 0.36)),
        ("signal", Color::srgb(0.30, 0.86, 0.93)),
        ("coral", Color::srgb(1.0, 0.48, 0.36)),
        ("paper", Color::srgb(0.96, 0.95, 0.92)),
        ("muted", Color::srgb(0.62, 0.66, 0.78)),
        ("player", Color::srgb(0.2, 0.8, 1.0)),
        ("card", Color::srgba(0.06, 0.07, 0.15, 0.9)),
        ("endcard", Color::srgba(0.035, 0.043, 0.094, 0.0)),
        ("endcardhead", Color::srgb(0.96, 0.95, 0.92)),
        ("endcardbody", Color::srgb(0.62, 0.66, 0.78)),
        ("endcardurl", Color::srgb(0.30, 0.86, 0.93)),
    ],
    strings: &[
        StringSpec {
            key: "title",
            default: "GAMEBIENT GAME",
            max_chars: 20,
        },
        StringSpec {
            key: "pause",
            default: "TAKE FIVE",
            max_chars: 12,
        },
        StringSpec {
            key: "pause.resume",
            default: "ESC: RESUME",
            max_chars: 24,
        },
        StringSpec {
            key: "pause.quit",
            default: "ENTER: QUIT TO TITLE",
            max_chars: 24,
        },
    ],
    slots: &[SlotSpec {
        name: "player",
        image: false,
        recipes: &[RecipeSpec {
            name: "cuboid",
            params: &[ParamSpec {
                name: "size",
                kind: ParamKind::Number {
                    min: 0.25,
                    max: 3.0,
                },
            }],
        }],
        shape: Some(ShapeSpec::cube(12, 3000, 1.5)),
    }],
    audio: &["sfx.confirm", "music.menu"],
    fonts: &["Inter SemiBold"],
    glow: &[],
    packs: &PACKS,
};
