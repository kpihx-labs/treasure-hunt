# treasure-hunt

A high-craft treasure-hunt adventure prototype inspired by **Microsoft Treasure Hunt** — with traps, tools, level progression, and rich polish, rendered through both a high-craft terminal UI and a high-craft browser graphical UI.

> **Status: prototype.** This is an active redesign, not a released product. The binary is **not installed**; do not install it during prototype work.

## Vision

This is **not** a bare classic Minesweeper clone. The target is the feel of a polished adventure hunt: every level is a crafted treasure field with hidden dangers, blockers, collectible tools, and chained progression that rewards planning and discovery. Presentation matters as much as rules: tile art, palette, animation, audio/cue language, transitions, and feedback should feel deliberate and cohesive.

## Mandatory Research Before Design or Implementation

Every future agent working on visuals, gameplay, or progression must first **inspect real screenshots and gameplay videos of Microsoft Treasure Hunt** to match its visual craft and feel. Study its adventure mode, trap and tool presentation, progression pacing, tile readability, and polish before writing designs or code. Do not substitute assumptions from classic grid games.

## Dual Frontend (Browser-First Portability)

- **Browser graphical UI** — primary frontend for cross-infra portability: runs on any OS or machine with a browser, with full graphics, animation, mouse/touch/keyboard input, and responsive layout.
- **Terminal UI** — first-class high-craft native experience: responsive geometry, keyboard-complete control, mouse support, and clean terminal restoration.

Both frontends share one deterministic, UI-agnostic core engine so rules and progression stay identical everywhere.

## 100% JSON Customization

Everything is data-driven from JSON — no hard-coded adventure content:

- **Rules**: field generation, safe starts, win/loss conditions, reveals, chording, and scoring.
- **Blocking & traps**: obstacle patterns, trap types, densities, placement policies, and effects.
- **Tools**: tool definitions, inventory, costs, charges, and behavior.
- **Progression & chaining**: level sequences, unlocks, difficulty curves, branching/chained levels, and rewards.
- **Themes**: palettes, tile art, fonts, effects, and per-level visual variations.
- **Parameters**: dimensions, seeds, timings, limits, and tuning knobs.

## Adventure engine

The shared Rust library exposes `game::adventure::Configuration` and `Run` for validated JSON, seeded generation, actions, and replay saves. The library builds for native targets and `wasm32-unknown-unknown`. Terminal adventure integration and the browser UI are upcoming. [Configuration and engine API](config/README.md)

Validate the four bundled presets with `cargo run --locked -- --validate-config config/presets/*.json`. The reference study records the gameplay sources and the criteria for both frontends. [Visual reference](research/VISUAL_REFERENCE.md)

## Current Baseline (v1.0.0 engine)

The current terminal commands run the classic prototype.

- Beginner `9x9/10`, intermediate `16x16/40`, and expert `30x16/99` presets.
- Arbitrary custom fields from `5x5` through `100x100`.
- Guaranteed-safe 3x3 first-click zone, iterative flood fill, and chording on revealed numbers.
- Keyboard and mouse input with terminal state restored on every normal exit.
- Responsive cells and automatic panning around the cursor.
- Frozen win/loss board with explicit replay, scores, and quit actions.
- Persistent top-ten times per exact field configuration.
- Deterministic seeds for reproducible boards and debugging.

### Current terminal commands (baseline only)

```bash
treasure-hunt
treasure-hunt --difficulty beginner
treasure-hunt --difficulty expert
treasure-hunt --difficulty custom --width 40 --height 20 --mines 130
treasure-hunt --difficulty expert --seed 42
```

| Action | Keyboard | Mouse |
|---|---|---|
| Move | Arrows or `hjkl` | Move pointer over a cell |
| Reveal / chord | `Space` or `Enter` | Left click |
| Flag / unflag | `F` | Right click |
| Best times | `S` | — |
| Help | `?` | — |
| Restart | `R` | — |
| Quit / close overlay | `Q` or `Esc` | — |

Baseline scores live under the platform data directory at `treasure-hunt/scores.json`, normally `$HOME/.local/share/treasure-hunt/scores.json` on Linux. Only completed fields are ranked.

## Roadmap

See `TODO.md` for the phased implementation plan and `CONTRACT.md` for the target behavior contract.

## Quality gate

```bash
make check
~/.agents/skills/k-agy/scripts/test-guard.sh cargo test
```

This runs formatting, Clippy with warnings denied, all tests, a locked release build, and CLI smoke tests. Push `main` to GitLab first, then GitHub.

## References

The ignored `refs/` workspace contains read-only research clones used for historical behavior and modern engine precedents. No source code from those projects is copied here; this implementation is original.

## License

Business Source License 1.1. Personal, noncommercial, teaching, and academic production use is granted; the project converts to `AGPL-3.0-only` on 2030-11-05.
