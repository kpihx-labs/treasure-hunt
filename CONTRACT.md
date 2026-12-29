# Runtime Contract

> **Status: prototype.** The redesign contract below describes the target high-craft Microsoft Treasure Hunt-inspired experience. The v1.0.0 baseline contract is preserved so existing behavior stays deterministic and testable. Do not install the binary during prototype development.

## Mandatory Visual Reference

Before designing or implementing any visual, mechanical, or progression feature, inspect **real screenshots and gameplay videos of Microsoft Treasure Hunt**. The target is its adventure craft — traps, tools, progression, tile art, feedback, and polish — not a bare classic Minesweeper grid.

## Target Redesign Contract

### Dual Frontend

- A **high-craft browser graphical UI** is the primary frontend, ensuring cross-infra portability on any OS or machine with a browser.
- A **high-craft terminal UI** remains a first-class frontend with complete keyboard control, responsive geometry, and clean terminal restoration.
- Both frontends consume the same deterministic, UI-agnostic core engine; rules, outcomes, and progression must not diverge.
- Mouse and keyboard (and touch in the browser) are fully supported; resize and viewport changes redraw from current geometry without losing state.

### 100% JSON Customization

All game content and tuning are defined in JSON with no hard-coded adventure specifics:

- **Rules**: generation policy, safe starts, reveal/chord semantics, win/loss conditions, scoring.
- **Blocking & traps**: blocker layouts, trap types, placement rules, densities, and effects.
- **Tools**: definitions, charges, acquisition, activation, and constraints.
- **Progression & chaining**: level order, difficulty curve, unlocks, chained/branching levels, and rewards.
- **Themes**: palettes, tile art, fonts, effects, and visual feedback.
- **Parameters**: dimensions, seeds, timings, limits, and balance knobs.

Invalid or incomplete JSON must fail with a clear, actionable error rather than silently falling back to hidden hard-coded content.

### Adventure Experience

- Adventure mode with meaningful traps, tools, and progression across chained levels.
- Polished presentation: cohesive tile visuals, readable number/danger cues, animation, transitions, and explicit feedback for every action.
- Progress and rankings are scoped to exact level/configuration identity; deterministic seeds reproduce identical fields.

## Baseline Engine Contract (v1.0.0, retained)

### Engine

- The first reveal generates exactly the configured mine count.
- The first cell and every in-bounds neighbor within one row and column are mine-free.
- Revealing a zero performs iterative flood fill across connected safe cells.
- Revealing a numbered cell with the matching adjacent flag count chords its remaining neighbors.
- A win occurs only when every non-mine cell is revealed.
- A loss reveals every mine and freezes the completed board.

### Interface

- The complete field is centered whenever it fits.
- When it cannot fit, a cursor-centered viewport exposes the maximum playable area.
- Keyboard support remains complete without a mouse.
- Mouse capture is released and terminal state restored on exit.
- Resize events are handled by redrawing from current terminal geometry.

### Persistence

- Only won games are ranked.
- Rankings are scoped to exact difficulty name, dimensions, and mine count.
- The ten fastest matching results are retained and displayed independently for every exact field configuration.
- Data uses the platform data directory, never a hardcoded home path.
