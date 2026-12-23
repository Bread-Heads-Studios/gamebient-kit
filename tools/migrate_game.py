#!/usr/bin/env python3
"""Moves one game from its own copies of the shared code onto gamebient-kit.

    python3 tools/migrate_game.py <game repo> <kit tag>

Deletes the game's `src/look/`, `src/frame/`, `src/display.rs` body, shared
`src/ui/` files and house chip, and puts the kit's versions in their place
behind the same module paths, so the rest of the game compiles unchanged. A
file that differs from the version the kit was extracted from is left alone
and named: move its difference into the kit first, or keep it on purpose.

Docs and comments are not rewritten. Review the diff, then run the game's
full CI list and its replay fixtures.
"""

import hashlib
import re
import subprocess
import sys
from pathlib import Path

KIT = "https://github.com/Bread-Heads-Studios/gamebient-kit"

# The file each kit module was extracted from (sha256, first 16 digits).
KNOWN = {
    "src/ui/card.rs": {"5466ea531dbe7252"},
    "src/ui/fit.rs": {"cff8d6067eee8b02", "8211d6cf3636ed16"},
    "src/ui/first_play.rs": {"6ad66257150e311a", "0518f5565ff11267"},
    "src/ui/transition.rs": {"866067c9e9eebf70"},
    "src/ui/studio_logo.rs": {"e22c01a75e0ecfb7"},
    "src/game/audio/chip.rs": {"4a3b71c2a65d9ba5"},
    "src/game/audio/tracker.rs": {"336a7704904a89a4"},
    "src/game/audio/house.rs": {"982d8f9ad33a2391"},
    "src/game/audio/synth.rs": {"0032a73b9e00cd1d", "deb9ed9c5adc00df"},
}

UI = {
    "card": "//! The shared cards (gamebient-kit `gx-ui`).\n\npub use gx_ui::card::*;\n",
    "fit": "//! Fitted text at this game's width (gamebient-kit `gx-ui`).\n\n"
    "use crate::display::{GAME_HEIGHT, GAME_WIDTH};\n\n"
    "gx_ui::fit_for!(GAME_WIDTH, GAME_HEIGHT);\n",
    "first_play": "//! The short path to first play (gamebient-kit `gx-ui`).\n\n"
    "gx_ui::first_play_for!(crate::game::states::GameState);\n",
    "transition": "//! Screen fades and the prompt pulse (gamebient-kit `gx-ui`).\n\n"
    "gx_ui::transition_for!(crate::game::states::GameState);\n",
    "studio_logo": "//! The Bread Heads studio card (gamebient-kit `gx-ui`).\n\n"
    "use crate::game::states::GameState;\n"
    "use crate::ui::fit::Face;\n"
    "use crate::ui::{fonts, how_to_play};\n\n"
    "gx_ui::studio_logo_for!(GameState);\n\n"
    "impl gx_ui::MenuFlow for GameState {\n"
    "    const MENU: Self = GameState::Menu;\n\n"
    "    fn instant_entry(seen_how_to_play: bool) -> Self {\n"
    "        how_to_play::instant_entry(seen_how_to_play)\n"
    "    }\n\n"
    "    fn studio_faces() -> [&'static Face; 2] {\n"
    "        [&fonts::STUDIO, &fonts::STUDIO_ITALIC]\n"
    "    }\n"
    "}\n",
}

LOOK = """//! Look Packs (gamebient-kit `gx-look`), and the packs built into this game.
//! This game's own look surface is `src/ui/theme.rs` (`LOOK`).

pub use gx_look::*;

gx_look::builtin_packs!();
"""

FRAME = """//! What the cabinet frame (gamebient-kit `gx-display`) reads from this game.

use crate::game::scoring::{@SCORE@, HIGHER_SCORE_IS_BETTER, LeaderboardScore};
use crate::game::states::{GameState, Paused};

gx_display::frame_for!(ThisGame);

pub struct ThisGame;

impl FrameGame for ThisGame {
    type State = GameState;
    type Score = @SCORE@;
    type Paused = Paused;
    const PACKAGE: &'static str = env!("CARGO_PKG_NAME");
    const HIGHER_SCORE_IS_BETTER: bool = HIGHER_SCORE_IS_BETTER;
    const CAPTURE: bool = cfg!(feature = "capture");

@PHASE@
    fn score(score: &@SCORE@) -> u32 {
        score.leaderboard_score()
    }

    fn is_paused(paused: &Paused) -> bool {
        paused.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::input::InputPlugin;
    use bevy::prelude::*;
    use bevy::state::app::StatesPlugin;

    #[test]
    fn both_end_cards_end_the_run() {
        assert_eq!(ThisGame::phase(GameState::Menu), FramePhase::Attract);
        assert_eq!(ThisGame::phase(GameState::Playing), FramePhase::Playing);
        assert_eq!(ThisGame::phase(GameState::GameOver), FramePhase::GameOver);
        assert_eq!(ThisGame::phase(GameState::DemoEnd), FramePhase::GameOver);
    }

    /// The verifier's app. Nothing of the frame may be in it.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn the_headless_build_has_no_frame() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(StatesPlugin)
            .add_plugins(InputPlugin)
            .add_plugins(crate::game::GamePlugin { headless: true });
        app.update();
        let world = app.world_mut();
        assert!(!world.contains_resource::<driver::FrameRuntime>());
        assert!(!world.contains_resource::<driver::FrameGeometry>());
        assert!(!world.contains_resource::<art::FrameArt>());
        let mut cameras = world.query_filtered::<Entity, With<FrameCamera>>();
        assert_eq!(cameras.iter(world).count(), 0);
    }
}
"""

DISPLAY = """//! The game's shape on screen: one pinned size, a letterboxed viewport on
//! native displays, and a UI scale that follows the viewport's short side
//! (gamebient-kit `gx-display`). The sanctioned sizes are 960x720 (4:3),
//! 720x720 (1:1) and 720x960 (3:4). `tools/game-size.sh` reads the two
//! constants. Presentation only: nothing that runs in `SimSet` may read it.

/// Pinned backbuffer width in physical pixels. Per game.
pub const GAME_WIDTH: u32 = @W@;
/// Pinned backbuffer height in physical pixels. Per game.
pub const GAME_HEIGHT: u32 = @H@;

gx_display::display_for!(GAME_WIDTH, GAME_HEIGHT);
"""


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()[:16]


def sub(text, pattern, new, what, count=1, flags=re.S | re.M):
    out, n = re.subn(pattern, lambda _: new, text, count=count, flags=flags)
    if not n:
        sys.exit(f"cannot find {what}")
    return out


def main():
    root, tag = Path(sys.argv[1]).resolve(), sys.argv[2]
    src = root / "src"
    kept = []

    def known(rel):
        return digest(root / rel) in KNOWN[rel]

    def git_rm(rel):
        subprocess.run(["git", "rm", "-rq", rel], cwd=root, check=True)

    # Look Packs.
    if (src / "look").is_dir():
        git_rm("src/look")
    (src / "look.rs").write_text(LOOK)
    theme = src / "ui/theme.rs"
    theme.write_text(
        sub(
            theme.read_text(),
            r"^pub const LOOK: Contract = Contract \{\n",
            "pub const LOOK: Contract = Contract {\n    packs: &crate::look::PACKS,\n",
            "LOOK in src/ui/theme.rs",
        )
    )

    # Frame.
    driver = (src / "frame/driver.rs").read_text()
    score = re.search(r"scoring::\{(\w+), HIGHER_SCORE_IS_BETTER", driver)[1]
    phase = re.search(r"pub fn phase_for\((.*?)\n}\n", driver, re.S)[0]
    phase = phase.replace("pub fn phase_for(", "fn phase(")
    phase = "".join(f"    {l}\n" if l else "\n" for l in phase.splitlines())
    git_rm("src/frame")
    (src / "frame.rs").write_text(FRAME.replace("@SCORE@", score).replace("@PHASE@", phase))

    # Display.
    display = (src / "display.rs").read_text()
    w = re.search(r"^pub const GAME_WIDTH: u32 = (\d+);", display, re.M)[1]
    h = re.search(r"^pub const GAME_HEIGHT: u32 = (\d+);", display, re.M)[1]
    (src / "display.rs").write_text(DISPLAY.replace("@W@", w).replace("@H@", h))

    # Menu kit.
    for name, shim in UI.items():
        rel = f"src/ui/{name}.rs"
        if known(rel):
            (root / rel).write_text(shim)
        else:
            kept.append(rel)
    fonts = src / "ui/fonts.rs"
    text = fonts.read_text()
    faces = len(re.findall(r"^pub const \w+: Face = Face \{$", text, re.M))
    text, n = re.subn(
        r"(^pub const \w+: Face = Face \{\n.*?)(^\};)",
        lambda m: f"{m[1]}    view_w: UI_WIDTH,\n{m[2]}",
        text,
        flags=re.S | re.M,
    )
    assert n == faces > 0, "faces in src/ui/fonts.rs"
    text = sub(text, r"^pub use crate::ui::fit::Face;$",
               "pub use crate::ui::fit::Face;\nuse crate::ui::fit::UI_WIDTH;", "Face import")
    fonts.write_text(text)

    # House chip.
    audio = src / "game/audio/mod.rs"
    text = audio.read_text()
    moved = [m for m in ("chip", "house", "synth", "tracker") if known(f"src/game/audio/{m}.rs")]
    for m in ("chip", "house", "synth", "tracker"):
        if m not in moved:
            kept.append(f"src/game/audio/{m}.rs")
            continue
        git_rm(f"src/game/audio/{m}.rs")
        text = sub(text, rf"^(pub )?mod {m};\n", "", f"mod {m} in src/game/audio/mod.rs")
    use = f"pub use gx_audio::{{{', '.join(moved)}}};\n"
    at = re.search(r"^(?:pub )?use |^(?:pub )?mod \w+;\n(?!(?:pub )?mod )\n", text, re.M)
    at = at.end() if at[0].endswith("\n") else at.start()
    audio.write_text(text[:at] + use + text[at:])

    # Cargo.toml.
    used = "\n".join(p.read_text() for d in ("src", "tests", "examples", "benches")
                     for p in (root / d).rglob("*.rs"))
    cargo = root / "Cargo.toml"
    text = cargo.read_text()
    pbr = bool(re.search(r'^\s*"bevy_pbr",', text, re.M))
    dep = lambda name, extra="": f'{name} = {{ git = "{KIT}", tag = "{tag}"{extra} }}\n'
    block = (
        "# The shared code every Gamebient game runs on: audio, screen shape and\n"
        "# cabinet frame, Look Packs, menus. One tag for all of them; bump deliberately.\n"
        + dep("gx-audio") + dep("gx-display")
        + dep("gx-look", ', features = ["pbr"]' if pbr else "") + dep("gx-ui")
    )
    text = sub(text, r"^(gamebient-input = .*\n)", re.search(r"^gamebient-input = .*\n", text, re.M)[0] + block,
               "gamebient-input in Cargo.toml", flags=re.M)

    def drop(name, text):
        """Removes the dependency line; its comment goes when it was alone."""
        lines = text.split("\n")
        i = next((i for i, l in enumerate(lines) if re.match(rf"{re.escape(name)} = ", l)), None)
        if i is None:
            return text
        del lines[i]
        lone = i >= len(lines) or not re.match(r"[\w-]+ = ", lines[i])
        while lone and i > 0 and lines[i - 1].startswith("#"):
            i -= 1
            del lines[i]
        return "\n".join(lines)

    head, build = text.split("[build-dependencies]\n", 1)
    build = drop("blake3", "\n" + build)[1:]
    head = re.sub(r"(?:^#.*\n)+\Z", "", head, flags=re.M)
    text = (head + "# Embeds the built-in Look Packs (build.rs).\n[build-dependencies]\n"
            + dep("gx-look-build") + build)
    for dep_line in ("serde", "serde_json", "blake3", "js-sys"):
        # A comment about the look module's needs goes with the module.
        text = re.sub(rf"(?:^#.*\n)*^#.*Look Pack.*\n(?:^#.*\n)*(?={dep_line} = )", "", text, flags=re.M)
    for name, ident in (("serde_json", "serde_json"), ("serde", r"serde"), ("blake3", "blake3"),
                        ("js-sys", "js_sys"), ("wasm-bindgen-futures", "wasm_bindgen_futures")):
        if not re.search(rf"\b{ident}\b", used):
            text = drop(name, text)
    if not re.search(r"\bweb_sys::Response\b|\bResponse\b", used):
        text = text.replace('"Response", ', "")
        text = re.sub(r"^# Response: .*\n", "", text, flags=re.M)
    text = re.sub(r"^editor = \[\]$", 'editor = ["gx-look/editor"]', text, flags=re.M)
    cargo.write_text(text)

    # build.rs.
    build_rs = root / "build.rs"
    text = build_rs.read_text().replace("look_embed::embed_looks()", "gx_look_build::embed_looks()")
    text = sub(text, r"\n(?://[^\n]*\n)*#\[path = \"src/look/embed.rs\"\]\nmod look_embed;\n", "",
               "the embed.rs include in build.rs")
    build_rs.write_text(text)

    # The `gx_look_no_pbr` cfg is the kit's `pbr` feature now.
    text = re.sub(r"^ *// 2D game without bevy_pbr[^\n]*\n(?= *println!\(\"cargo::rustc-cfg)", "", build_rs.read_text(), flags=re.M)
    text = re.sub(r"^ *println!\(\"cargo::rustc-cfg=gx_look_no_pbr\"\);\n", "", text, flags=re.M)
    build_rs.write_text(text)
    for test in sorted((root / "tests").glob("*.rs")):
        text = test.read_text()
        if "#[cfg(not(gx_look_no_pbr))]" not in text:
            continue
        text = sub(text, r"(?:^    // `StandardMaterial` needs bevy_pbr[^\n]*\n(?:    //[^\n]*\n)*)?"
                   r"^    #\[cfg\(not\(gx_look_no_pbr\)\)\]\n    app\.init_asset::<StandardMaterial>\(\);\n",
                   "    app.init_asset::<StandardMaterial>();\n" if pbr else "",
                   f"the StandardMaterial store in {test.name}")
        text = re.sub(r"has, and compiles with or without `bevy_pbr`.*?that way\)\.", "has.", text, flags=re.S)
        test.write_text(text)

    # The kit's own CI checks gx-look without bevy_pbr.
    if (root / "tools/test_look_2d.sh").exists():
        git_rm("tools/test_look_2d.sh")
    ci = root / ".github/workflows/ci.yml"
    text = ci.read_text()
    if not re.search(r"^\s+look_2d_check:", text, re.M):
        text = text.rstrip("\n") + "\n      # gamebient-kit's CI checks gx-look without bevy_pbr.\n      look_2d_check: false\n"
        ci.write_text(text)

    for rel in kept:
        print(f"kept (differs from the kit): {rel}")


if __name__ == "__main__":
    main()
