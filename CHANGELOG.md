# Changelog

## Unreleased — prototype

- Rename the project from `mines` to `treasure-hunt` and retire the installed binary.
- Begin the high-craft Microsoft Treasure Hunt-inspired redesign: adventure mode with traps, tools, progression, and rich polish.
- Target a dual frontend (high-craft terminal UI + browser-first graphical UI) with 100% JSON-driven customization.
- Add mandatory visual/gameplay reference research of Microsoft Treasure Hunt before design and implementation.

## 1.0.0 - 2026-11-05

- Ship an original Rust Minesweeper engine with safe-first generation, flood reveal, flags, chording, and exact win/loss detection.
- Add responsive rendering, cursor-centered viewports, keyboard navigation, and mouse control.
- Add beginner, intermediate, expert, custom, and seeded board modes.
- Freeze completed boards under explicit win/loss overlays.
- Persist top-ten completion times per exact field configuration.
- Isolate modal input and retain rankings per field so shorter presets cannot evict expert records.
- Add strict local quality, dual-remote release, and Cargo installation targets.
