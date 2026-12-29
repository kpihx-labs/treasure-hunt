# TODO — High-Craft Treasure Hunt Redesign

**Status: prototype, not installed. Do not install the binary while prototyping.**

## Mandatory Phase 0 — Visual & Gameplay Research (before any design or code)

- [ ] Inspect **real screenshots and gameplay videos of Microsoft Treasure Hunt** and document its adventure mode, traps, tools, progression, tile art, palette, animations, cue/audio language, and UI polish.
- [ ] Build a reference mood/behavior sheet (visual craft, interaction feel, level pacing) that every subsequent frontend and gameplay decision must match.
- [ ] Do not design from a bare classic Minesweeper mental model; this is an adventure treasure hunt.

## Phase 1 — JSON-Driven Core Configuration

- [ ] Define a versioned JSON schema covering rules, blocking/traps, tools, level progression and chaining, themes, and all tunable parameters.
- [ ] Add strict schema validation with clear diagnostics; remove hard-coded level and theme content.
- [ ] Keep the shared engine deterministic, UI-agnostic, and seed-reproducible.

## Phase 2 — Adventure Rules & Progression

- [ ] Implement configurable blockers and trap types with placement policies and effects.
- [ ] Implement tool definitions, inventory, charges, and activation rules.
- [ ] Implement level progression, unlocks, and chained/branching levels.
- [ ] Preserve safe-first generation, deterministic seeds, and exact win/loss detection across chained levels.

## Phase 3 — Dual High-Craft Frontends

- [ ] **Browser graphical UI (primary, browser-first)** for cross-infra portability across any OS/machine: polished tile art, animations, mouse/touch/keyboard input, responsive layout, and theme support.
- [ ] **High-craft terminal UI**: keep keyboard-complete play, responsive geometry, cursor-centered viewports, mouse support, and terminal restoration while adopting the adventure presentation.
- [ ] Share state/rendering contracts so both frontends stay visually and mechanically consistent.

## Phase 4 — Polish & Persistence

- [ ] Audio/cue feedback, transitions, and win/loss presentation matching the researched feel.
- [ ] Progression save data and rankings scoped to exact level/configuration identity.
- [ ] Full test coverage for JSON configurations, chained progression, and both frontends.
- [ ] Release packaging and installation only after prototype validation; keep the binary uninstalled until then.

## Deferred Baseline Ideas

- Consider a deterministic no-guess generator after real play confirms whether guaranteed first-click safety is sufficient.
- Consider an optional logical hint engine that disqualifies assisted runs from rankings.
