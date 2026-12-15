# gamebient-kit

Shared crates for Gamebient Bevy games. Games depend on it by tag, never by
rev or path:

```toml
gx-audio = { git = "https://github.com/Bread-Heads-Studios/gamebient-kit", tag = "v0.1.0" }
```

| Crate | What it holds |
|---|---|
| `gx-audio` | The house chip: `chip`, `tracker`, `house`, `synth`. Pure code, no systems. |

## Rules

- A game pins the kit by tag. Bump deliberately, one game first.
- A game that needs different behaviour gets a hook or config here, not a local copy.
- Anything that can change a game's replay determinism needs that game's selftest
  fixtures run before a tag is cut.

## Roadmap

From the 2026-12-14 fleet review (`docs/plans/2026-12-14-games-polish-review/_architecture.md`):

1. Leaf crates: `gx-audio` (done), the best-score store, `gx-juice`.
2. `gx-ui`: one-press retry and the shared cards.
3. `gx-look` and `gx-display`.
4. `gx-tools`: web loader and build scripts.
5. `gx-sim`, with the editor kits as features (dissolves the Gen A / Gen B split).

## Releasing

`cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
`cargo test --workspace`, then tag `vX.Y.Z` on main.
