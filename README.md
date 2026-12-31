# Treasure Hunt

Explore seeded underground fields, read the clues, gather gold, and trade supplies before descending. The graphical browser game and the terminal adventure run the same deterministic Rust engine.

**Prototype.** Play from a local build. Leave the binary uninstalled during prototype work.

## Play in a browser

Install the Rust WebAssembly target and the matching build tool once.

```sh
rustup target add wasm32-unknown-unknown
cargo install --locked wasm-bindgen-cli --version 0.2.130
make serve
```

Open the URL printed by `make serve`. The launcher tries port 8000 and falls back to a free port. Use `PORT=0` to let the OS choose immediately. For static hosting, run `make web` and serve the contents of `target/web/` over HTTP. The game runs in the browser after the static files load. For a reproducible start, use `?seed=42` and optionally `&preset=sandbox-custom`.

| Action | Mouse or touch | Keyboard with map focus |
|---|---|---|
| Explore | Click or tap. In movement mode, distant targets are reached via explored routes. | Arrows or WASD to move. In free-click mode, aim with arrows and reveal with Enter. |
| Aim without moving | Hover or choose a tool and tap its target | Shift + arrows |
| Use a tool | Select it in the belt and select a target | 1–9, aim, Enter |
| Mark a suspected trap | Right-click, or enable Flag mode and tap | F |
| Chord an open clue | Middle-click | C |
| Cancel targeting | Select the same tool again | Esc |

The HUD tracks hearts, shields, gold, tools and the clock. Sound effects use Web Audio with a persistent mute toggle. The map follows the explorer and supports manual scrolling and reduced motion. With fog enabled, the lantern casts a warm circular pool of light. The configured `tuning.sight_radius` sets its reach, and walls can hide what is behind them. The explorer faces the last movement direction. Hover or aim with the keyboard to preview a route, a diggable tile, or a tool’s area.

### Customizer Live

Choose a preset or edit the rules, hearts, per-floor dimensions and spawn counts, and individual tools. Use the full JSON editor for layouts, transitions, effects, and themes. Rule changes take effect after validation and replay of the current actions with the new configuration. For edits that make a previous action illegal, **Apply & start fresh** starts a new expedition with the candidate settings and seed. The active game is preserved while an edit is invalid.

**Export JSON + seed** keeps the exact config text and a decimal string for the full unsigned 64-bit seed. Import accepts that bundle or a plain config JSON file. The terminal also accepts the exported bundle directly.

## Play in a terminal

```sh
cargo run --locked -- --adventure config/presets/adventure-classic.json --seed 42
cargo run --locked -- --adventure treasure-hunt-config.json
cargo run --locked -- --adventure config/presets/adventure-classic.json --seed 42 --resume
```

The adventure TUI supports viewport scrolling around the target, keyboard and mouse exploration, tools, shop purchases, and timed fields. Arrows move, Shift + arrows aim, Enter activates the target, F marks it, C chords, S saves, and Q quits. Choose shop offers with arrows and Enter, then continue with Esc. Saves are scoped by the exact config fingerprint and seed under the platform data directory. Older fog-enabled runs can fail to resume if they flagged or targeted a tile in the corners of the former square sight area. The classic terminal mode is available via `cargo run --locked -- --difficulty beginner`. Both terminal modes update only changed rows in a synchronized frame. The classic clock updates once per second during play. Terminals that implement synchronized output present those rows together.

## Verify

```sh
make check
```

The gate checks formatting, native and WebAssembly Clippy, tests under the test guard, a locked release build, PTY checks for both terminal modes, and the CLI and preset smoke tests. Publish `main` to GitLab first, then GitHub.

[Configuration and engine API](config/README.md) · [Visual references](research/VISUAL_REFERENCE.md) · [Chromium comparison and reproduction](research/VISUAL_PROOF.md) · [Roadmap](TODO.md)

## License

Business Source License 1.1. Personal, noncommercial, teaching, and academic production use is granted. The project converts to AGPL-3.0-only on 2030-11-05.

The browser **Controls** dialog accepts a local JSON profile for keyboard
shortcuts, gamepad buttons and signed axes, and touch direction buttons.
Use `code:KeyW` for a physical key position or `w` for its character.
The browser reports all attached keyboards as one input source.
