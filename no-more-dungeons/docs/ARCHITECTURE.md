# Architecture Overview

This document is the map of the map: it explains how the pieces documented in the
other `docs/*.md` files fit together, and gives a new contributor the shortest path
to "I understand where to make my change." For the details of any one subsystem,
follow the links below rather than duplicating them here.

## 1. What this project is

`no-more-dungeons` is a turn-based, terminal-styled roguelike written in Rust. It
renders an ASCII-ish glyph grid (via `font8x8` bitmap fonts) rather than using a text
terminal — the "terminal" is a software-rendered grid of colored glyphs blitted to a
pixel framebuffer, so it looks like a terminal but runs like a game engine.

It ships to two targets from the same codebase:

- **Native desktop** (Windows/Linux/macOS) via `winit` (windowing) + `softbuffer`
  (CPU framebuffer presentation) + `rodio` (audio) + `discord-rich-presence`.
- **Web browser** via `wasm-bindgen` + `web-sys`, drawing to an HTML `<canvas>` and
  using the Web Audio API.

Both targets share essentially all game logic (`src/game/*`) and most engine code
(`src/engine/*`); only the platform-facing edges (windowing, audio backend, the
top-level orchestration loop) diverge. See
[`docs/APP_AND_MAIN_LOOP.md`](APP_AND_MAIN_LOOP.md) and
[`docs/ENGINE.md`](ENGINE.md) for exactly where and how.

## 2. Crate shape

`Cargo.toml` declares `crate-type = ["cdylib", "rlib"]`:

- `cdylib` is what `wasm-bindgen` needs to produce a loadable `.wasm` module — this
  is the target used for the web build, entered via `#[wasm_bindgen(start)] fn
  start()` in `src/web.rs`.
- `rlib` is linked into the native binary defined by `src/main.rs`, which calls into
  `src/lib.rs` → the native `run()` orchestration in `src/app.rs`.

`src/lib.rs` is the crate root and is mostly `#[cfg]`-gated `mod` declarations:
platform-agnostic modules (`engine`, `game`, `input`) are always compiled; `app.rs`
compiles only for non-wasm32 targets, `web.rs` only for wasm32. This is the single
place where "which platform am I building for" branches at the module level —
everything below it is either shared or reached only through one of those two entry
files.

Dependencies are also split by target in `Cargo.toml`:
`[target.'cfg(not(target_arch = "wasm32"))'.dependencies]` pulls in `winit`,
`softbuffer`, `image`, `rodio`, `discord-rich-presence`; `[target.'cfg(target_arch =
"wasm32")'.dependencies]` pulls in `wasm-bindgen`, `web-sys`, `js-sys`.

## 3. The three layers

```
┌─────────────────────────────────────────────────────────┐
│  app.rs (native)          web.rs (wasm)                 │  ← orchestration
│  splash→menu→chargen→game  Phase state machine over rAF │     (platform-specific)
└──────────────────────────┬────────────────────────────────┘
                            │ calls into
┌───────────────────────────▼────────────────────────────────┐
│  game/*                                                     │  ← gameplay logic
│  state, entity, combat, ai, item, inventory, map, dungeon,   │     (platform-agnostic,
│  save, chargen, menu, draw, animation, discord, config       │      one exception: discord)
└──────────────────────────┬────────────────────────────────┘
                            │ calls into
┌───────────────────────────▼────────────────────────────────┐
│  engine/* + input/*                                          │  ← rendering/audio/input
│  terminal, renderer, viewport, glyph, color, font,            │     primitives (mostly
│  window / web_window, audio / web_audio                       │      platform-agnostic,
└─────────────────────────────────────────────────────────────┘     window+audio backends diverge
```

- **Orchestration** (`app.rs`, `web.rs`): owns the top-level loop, translates raw
  input events into calls against `GameState`, and decides what to render each
  frame. This is where native and web diverge the most — see the parity table in
  [`docs/APP_AND_MAIN_LOOP.md`](APP_AND_MAIN_LOOP.md#native-vs-wasm-parity).
- **Gameplay logic** (`game/*`): almost entirely platform-agnostic. `GameState`
  (`game/state.rs`) is the single source of truth for a running game — see
  [`docs/GAME_STATE_AND_SAVES.md`](GAME_STATE_AND_SAVES.md). Combat/AI, items,
  maps, and UI screens are documented in their own files (linked in
  [`README.md`](README.md)).
- **Engine primitives** (`engine/*`, `input/*`): the glyph-grid renderer, CRT
  post-processing, the `Terminal` abstraction, and the audio synthesis code are
  shared; `Window`/`web_window` and `AudioEngine`/`web_audio`'s `AudioEngine` are
  parallel platform-specific implementations of the same interface. See
  [`docs/ENGINE.md`](ENGINE.md).

## 4. Data flow in one game turn

1. The orchestration loop (`app.rs`'s `run_game`, or `web.rs`'s `tick_game`) polls
   input events from the `Window`/`web_window`.
2. A key event is dispatched through `handle_game_key` (shared by both platforms,
   defined in `app.rs`), which matches on `GameState::mode` (a `GameMode` enum) and
   the pressed key, and calls into `game/*` functions (`combat.rs`, `action.rs`,
   `inventory.rs`, etc.) that mutate `GameState` directly.
3. Most player actions that consume a turn increment `gs.turn`; the dispatcher
   compares against a snapshotted `old_turn` and — if it changed — calls
   `enemy_turn` (`game/ai.rs`) exactly once, which iterates entities and lets enemies
   act.
4. Projectiles and animations that need multi-frame playback are ticked once per
   frame (`tick_projectile`, `gs.animations.tick()`) *before* normal input handling
   resumes, so combat "pauses" other input until the animation finishes.
5. `render_frame` reads `GameState` (read-only) and the current `Viewport`/`GameLayout`
   and draws the whole screen into a `Terminal` grid, which the `Renderer` then blits
   (with optional CRT post-processing) to the platform's `Window`.

This whole cycle is documented function-by-function in
[`docs/APP_AND_MAIN_LOOP.md`](APP_AND_MAIN_LOOP.md).

## 5. Two things a new contributor should know before writing code

These aren't bugs to fix reflexively — they're structural facts that change how you
should approach related work. Full detail lives in the linked docs.

1. **There are two unrelated dungeon-generation systems.** The one actually used by
   the game is the BSP-style generator in `game/dungeon.rs`. A second, completely
   disconnected system (`game/map/procgen.rs`, `loader.rs`, `definition.rs`) implements
   a hand-authored PNG/JSON map format with zero callers anywhere in the running
   game. If you're touching anything under `game/map/`, you are editing dead code
   unless you first decide to wire it back in. See
   [`docs/MAP_AND_DUNGEON.md`](MAP_AND_DUNGEON.md).
2. **The native and web orchestration loops are hand-duplicated, not shared.**
   `app.rs` and `web.rs` each independently implement the menu→chargen→game phase
   flow, key dispatch glue, and resize handling. They call the same underlying
   `game/*` functions, but the control flow around those calls is written twice and
   can drift (this is exactly how the web build's audio-resume and save-slot bugs
   happened — both are fixed now, but the shape of the risk remains). See the parity
   table in [`docs/APP_AND_MAIN_LOOP.md`](APP_AND_MAIN_LOOP.md#native-vs-wasm-parity).

## 6. Where to go next

- Building and running: [`docs/BUILD_AND_RUN.md`](BUILD_AND_RUN.md)
- Everything not yet fixed from the last audit pass: [`docs/KNOWN_ISSUES.md`](KNOWN_ISSUES.md)
- Subsystem references: see the index in [`docs/README.md`](README.md)
