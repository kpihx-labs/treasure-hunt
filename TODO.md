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

## Phase 2 — Shared Engine Frontends

- [x] Connect the terminal to the adventure engine with keyboard controls, pointer targeting, shop, and save/resume.
- [x] Build the static WebAssembly browser game with responsive Canvas graphics, mouse, touch and keyboard controls.
- [x] Illustrate the terrain, explorer, creatures, gear and trading post. Add tool particles, sound effects and a persistent mute control.
- [x] Apply preset and rule changes from Customizer Live, with editable JSON, validation and portable config/seed bundles.
- [x] Verify the expedition and mobile flag controls in Chromium. Record the comparison in [the visual proof](research/VISUAL_PROOF.md).

## User QA

- [x] Replace periodic terminal clears with synchronized differential rows and verify idle, input, overlays, clock, and resize in a PTY.
- [x] Add circular lantern visibility to the shared engine and warm lighting, facing, and target previews to the browser.
- [x] Refresh the cave terrain, loot, stairs and expedition HUD. Capture the refit, tools, shop and Customizer Live at 2880 × 1880 in Chromium.
- [x] Make the local browser port configurable through `make serve PORT=…`.

## Prototype Follow-up

- [ ] Verify on physical touch devices and across Firefox and Safari.
- [ ] Extend the proof to timed bonus entry, expiry and return, and to independent ambient and effect volume controls.
- [ ] Add browser session save/resume and the rankings screen.
- [ ] Package a release after prototype validation.

## Deferred Baseline Ideas

- Consider an optional logical hint engine that disqualifies assisted runs from rankings.
