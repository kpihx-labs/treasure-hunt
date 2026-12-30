# TODO — High-Craft Treasure Hunt Redesign

**Status: prototype, not installed. Do not install the binary while prototyping.**

## Phase 0 — Visual & Gameplay Research

- [x] Inspect real screenshots and gameplay videos and document the mechanics, presentation, and pacing in [the reference study](research/VISUAL_REFERENCE.md).
- [x] Define comparison criteria for the future frontends.

## Phase 1 — JSON-Driven Adventure Engine

- [x] Validate the v1 JSON schema, catalog references, and the four bundled presets.
- [x] Generate deterministic fields with configurable blockers, traps, monsters, loot, and ordinary and bonus stairs.
- [x] Implement physical movement, free clicks, chording, safe starts, no-guess generation, and configurable objectives and loss rules.
- [x] Implement hearts, shields, rebirth, charged tools, level and run inventory, recurring shops, and upgrades.
- [x] Chain fields and shops, handle timed bonus detours, and restore the parent field on return.
- [x] Persist replays and rankings by exact configuration fingerprint and seed.
- [x] Exercise the four presets, feature toggles, generation, replay, combat, shops, progression, and persistence.

## Next Phase — Dual High-Craft Frontends

- [ ] Connect the terminal to the adventure engine, including keyboard-complete controls, viewport geometry, shop, and save/resume.
- [ ] Build the browser frontend around the shared adventure engine, with responsive graphics, mouse, touch, and keyboard support.
- [ ] Connect theme assets, animation, audio cues, and win/loss presentation to engine state and events.
- [ ] Test both frontends end to end and package a release after prototype validation.

## Deferred Baseline Ideas

- Consider an optional logical hint engine that disqualifies assisted runs from rankings.
