# gamebient-kit

Shared crates for Gamebient Bevy games. Games depend on it by tag, never by
rev or path:

```toml
gx-audio = { git = "https://github.com/Bread-Heads-Studios/gamebient-kit", tag = "v0.2.0" }
```

| Crate | What it holds |
|---|---|
| `gx-audio` | The house chip: `chip`, `tracker`, `house`, `synth`. Pure code, no systems. |
| `gx-display` | The pinned game size and letterbox (`display`); the native bezel, marquee and best-score file (`frame`). |
| `gx-look` | Look Packs: validation, the live look, hosted looks. Feature `pbr` for games with `bevy_pbr`, `editor` for the editor preview. |
| `gx-look-build` | The build-time half of `gx-look`: a game's `build.rs` calls `embed_looks()`. |
| `gx-ui` | Cards, fitted text, fades, the studio logo, the short path to first play. |

## Using it in a game

Each crate has a macro that writes the game's side of it, so the shared code
sits behind the module paths every game already uses. A game's whole copy is:

| Game file | Contents |
|---|---|
| `src/look.rs` | `pub use gx_look::*; gx_look::builtin_packs!();` |
| `src/display.rs` | `GAME_WIDTH`, `GAME_HEIGHT`, `gx_display::display_for!(..)` |
| `src/frame.rs` | `impl FrameGame`, `gx_display::frame_for!(..)` |
| `src/ui/fit.rs`, `first_play.rs`, `transition.rs` | `gx_ui::fit_for!`, `first_play_for!`, `transition_for!` |
| `src/ui/studio_logo.rs` | `impl MenuFlow`, `gx_ui::studio_logo_for!` |

`tools/migrate_game.py <game repo> <tag>` moves a game off its own copies.

## Rules

- A game pins the kit by tag, the same tag for every `gx-*` crate. Bump deliberately, one game first.
- A game that needs different behaviour gets a hook or config here, not a local copy.
- The kit pins the same `gamebient-input` tag as the games. Two tags are two
  crates, and the host messages of one never reach the other: bump them together.
- Never read `env!("CARGO_PKG_NAME")` or `cfg!(feature = ..)` outside a macro.
  In the kit they are the kit's. The package name is part of the key a
  player's best score is saved under, so a wrong one loses it.
- Anything that can change a game's replay determinism needs that game's selftest
  fixtures run before a tag is cut.

## Roadmap

From the 2026-12-14 fleet review (`docs/plans/2026-12-14-games-polish-review/_architecture.md`):

1. Leaf crates: `gx-audio` (done), the best-score store, `gx-juice`.
2. `gx-ui`: menu kit (done); the shared pause and game-over cards.
3. `gx-look` and `gx-display` (done).
4. `gx-tools`: web loader and build scripts.
5. `gx-sim`, with the editor kits as features (dissolves the Gen A / Gen B split).

## Releasing

Set `version` in `Cargo.toml`, merge with CI green, then tag `vX.Y.Z` on main.
