# Application Orchestration & Main Loop

This document covers the top-level orchestration layer of *No More Dungeons*: the code that owns the window/canvas, drives the frame loop, switches between splash/menu/chargen/game phases, and dispatches keyboard input into game-state mutations. It does **not** cover the game rules themselves (combat math, dungeon generation, AI) except where needed to explain control flow.

The two files under discussion:

- `src/app.rs` (~1360 lines) — native orchestration (Windows/Linux/macOS via `winit` + `softbuffer`).
- `src/web.rs` (~335 lines) — WASM orchestration (browser `<canvas>` via `wasm-bindgen`, driven by `requestAnimationFrame`).

Both sit on top of the same `crate::game` and `crate::engine` modules, so nearly all game logic is shared; only the "how do we get a frame on screen and events off the OS/browser" plumbing differs.

---

## 1. Purpose & scope

`app.rs` and `web.rs` are the glue layer between:

- **`crate::engine`** — the platform abstraction for windowing, rendering, audio, and the terminal-style glyph grid (`Window`, `Renderer`, `Terminal`, `Viewport`, `AudioEngine`, `Color`, `Glyph`). This module is itself `cfg`-gated internally (see §6) so that `app.rs`/`web.rs` can call the same types on both targets.
- **`crate::input`** — platform-independent `Event`/`Key`/`KeyEvent` types, populated by winit key events natively and by browser `KeyboardEvent`s on web.
- **`crate::game`** — all game rules: `GameState`, combat, AI, dungeon generation, inventory, chargen, menu, save/load, Discord Rich Presence.

The orchestration layer's job, concretely:

1. Own the top-level phase/state machine: splash (native only) → main menu → character creation → in-game loop → back to menu (on quit-to-menu or permadeath acknowledgement).
2. Each frame: poll input events, feed them to whichever sub-state-machine is active (`MenuState`, `ChargenState`, or the game's `GameMode`), advance animations, recompute field-of-view and camera, and render.
3. Provide the single largest function in the codebase, `handle_game_key` (`src/app.rs:479-1125`), which is the dispatch table for every keypress during actual gameplay.
4. Provide `render_frame` (`src/app.rs:1169-1366`), the single function that draws one frame of the game screen (map, entities, overlays, HUD, panels) shared verbatim by both platforms.

Everything in `app.rs` that is native-only is behind `#[cfg(not(target_arch = "wasm32"))]`; `web.rs` only exists at all under `#[cfg(target_arch = "wasm32")]` (see `src/lib.rs:6-7`). Functions in `app.rs` that are *not* cfg-gated (`handle_game_key`, `render_frame`, `render_present`, `handle_resize`, `handle_special_attack_q`, `npc_shop_option_count`, `clamp_cursor`, `tick_projectile` re-export) are the shared surface that `web.rs` calls into.

### The four `engine` primitives orchestration code passes around everywhere

Both loops thread the same four handles through nearly every function call. Knowing what each one actually is makes the rest of this document easier to follow:

- **`Window`** (`src/engine/window.rs` native / `src/engine/web_window.rs` wasm) — owns the actual OS window or `<canvas>`, the input event queue, and `present()` (blit pixels to screen). `is_running()`/`grid_size()`/`poll_events(timeout_ms)`/`present(&Renderer)` are the whole public surface, identical on both platforms. Native's version wraps a `winit::EventLoop` pumped non-blockingly (`pump_app_events` with a timeout) plus a `softbuffer::Surface`; web's version wraps an `HtmlCanvasElement` + `CanvasRenderingContext2d`, with a `keydown` listener on `document` pushing into a shared `Rc<RefCell<Vec<Event>>>` queue that `poll_events` drains.
- **`Terminal`** (`src/engine/terminal.rs`) — a flat `Vec<Glyph>` grid (`width * height` cells), the actual drawing surface. `clear()`, `set(x, y, Glyph)`, `get_mut(x, y)`, `print`/`print_centered`, and `blit(...)` (used to stamp the precomputed map glyph buffer onto the terminal, offset by camera position) are its core API. This is what `render_frame` mutates layer-by-layer before handing off to the renderer.
- **`Renderer`** (`src/engine/renderer.rs`) — rasterizes a `Terminal`'s glyph grid into an actual pixel buffer using the bitmap font (`CELL_W`/`CELL_H` per-cell pixel dimensions), and optionally applies the CRT post-process shader (`apply_crt`, driven by `CrtParams`). `render_present` (`src/app.rs:1149-1167`) is the only place that calls `renderer.render(terminal)` + conditional `apply_crt()` + `window.present(renderer)`.
- **`Viewport`** (`src/engine/viewport.rs`) — a camera rectangle in world (map) coordinates: `camera_x`/`camera_y` (top-left) plus `width`/`height`. `center_on_clamped(x, y, map_w, map_h)` is called once per game-loop iteration to follow the player without scrolling past map edges; `world_to_screen(wx, wy) -> Option<(u32, u32)>` is what every entity/overlay draw call in `render_frame` uses to convert a world position into a `Terminal` cell (returning `None`, and thus skipping the draw, when the position is off-screen).

`GameLayout` (`src/game/state.rs:546-556`, re-exported as `crate::app::GameLayout` for `web.rs`'s convenience) is a fifth, closely related value: a pure computed struct (`map_w`/`map_h`/`stats_x`/`stats_w`/`log_y`/`log_h`/`grid_w`) derived once from the window's grid size, giving fixed pixel/cell boundaries for the map viewport vs. the side stats panel vs. the bottom log panel. It has no behavior beyond `from_grid(w, h)`; `handle_resize` (`src/app.rs:1131-1142`, shared by both platforms) recomputes it whenever the grid size changes and immediately resizes the `Viewport` to match the new `map_w`/`map_h`.

---

## 2. Program entry points

### Native: `main.rs` → `lib.rs::app::run_native`

`src/main.rs` is minimal:

```rust
#![windows_subsystem = "windows"]  // suppress console window on Windows release builds

fn main() -> Result<(), Box<dyn std::error::Error>> {
    no_more_dungeons::app::run_native()
}
```

All it does is call `run_native()` (`src/app.rs:86-130`), which:

1. Creates the `Window` (winit event loop + softbuffer surface), a `Terminal` (glyph grid), a `Renderer`, loads `Config` from disk, initializes `AudioEngine` (rodio-backed, `Option<AudioEngine>` so audio-init failure is non-fatal), and connects to Discord Rich Presence (`GameDiscord::new()`, itself best-effort/non-fatal — see `src/game/discord.rs`).
2. Runs the splash screen once (`run_splash`, blocking until a key is pressed or ~140 frames elapse).
3. Enters the **outer loop**: while the window is open, start menu music, run the menu (`run_menu`), and based on the result either run chargen then a new game (`MenuResult::Play`), load a save and run the game (`MenuResult::LoadGame(slot)`), or break out and quit (`MenuResult::Quit`).
4. On exit, calls `discord.close()`.

This outer `while window.is_running()` loop is why, after finishing or quitting a game (returning from `run_game`), control returns to the menu rather than exiting the process — the splash screen only ever runs once per process launch.

### WASM: `lib.rs` conditional module → `web.rs::start()`

`src/lib.rs` declares:

```rust
pub mod app;
pub mod engine;
pub mod game;
pub mod input;

#[cfg(target_arch = "wasm32")]
pub mod web;
```

`web.rs` is compiled in only for the `wasm32` target. Its entry point is the `#[wasm_bindgen(start)]`-annotated `start()` function (`src/web.rs:295-334`), which JS runs automatically once the wasm module is instantiated. It:

1. Installs a panic hook that forwards Rust panics to the browser console (`console.error`) — without this, a panic on wasm would otherwise fail silently or print an opaque trap.
2. Constructs an `App` (`App::new()`, `src/web.rs:50-69`) — analogous to the local variables `run_native` sets up (window/terminal/renderer/config/audio/discord), but bundled into a struct because there is no long-lived native call stack to hold them; `web.rs` is event-driven, not loop-driven.
3. Registers a one-shot `click` listener on `window` that resumes the `AudioContext` — browsers block audio autoplay until a user gesture, so audio literally cannot start until the player clicks once.
4. Kicks off a `requestAnimationFrame` (rAF) loop: a `Closure` that calls `app.tick()` and immediately re-schedules itself via `request_animation_frame`. This is the entire "main loop" on web — there is no blocking loop; each `tick()` call is one browser paint frame (see §4).

### Key structural difference

Native has a real OS thread with a blocking loop that owns `window`, `terminal`, etc. as stack locals and passes them by `&mut` through nested function calls (`run_native` → `run_menu`/`run_chargen`/`run_game` → `render_frame`). Web cannot block the JS thread, so `web.rs` wraps the same fields in a persistent `App` struct held in `Rc<RefCell<App>>`, and `tick()` is called once per animation frame instead of looping internally. `Phase` (an enum: `Menu`, `Chargen`, `Game { .. }`) replaces the native call stack's implicit state (which loop you're inside) with an explicit field on `App`.

---

## 3. The native loop (`app.rs`)

### Phase diagram (prose)

```
run_native()
  └─ run_splash()                          (once, blocking, ~140 frames or until keypress)
  └─ loop while window.is_running():
        play menu theme, discord.set_menu()
        run_menu()  ──MenuResult::Play──────► run_chargen() ──Some(character)──► run_game(..., loaded=None)
                    ──MenuResult::LoadGame(slot)──► save::load_game(slot) ──Ok(Some)──► run_game(..., loaded=Some((slot, save)))
                    ──MenuResult::Quit──────► break outer loop
        (run_game returns when the player quits-to-menu or dies-and-acknowledges)
```

`run_chargen` returning `None` (i.e. `ChargenResult::Cancel`, ESC from chargen) drops back to the top of the outer loop without starting a game — the player sees the menu again.

### `run_splash` (`src/app.rs:137-197`)

Native-only, purely decorative. Runs for up to 140 frames (~4.6s at the 30ms poll interval used), drawing an ASCII-art box with staged fade-in timings (`frame >= 10`, `>= 35`, `>= 70` thresholds control when the engine box, author credit, and "press any key" hint appear/blink). Exits early on the first `Event::Key`. Handles `Event::Resize` by resizing `terminal`/`renderer` so the splash doesn't look broken if the user resizes mid-splash. There is no web equivalent — `web.rs` starts directly in `Phase::Menu`.

### `run_menu` (`src/app.rs:204-239`)

Owns a `MenuState` (`src/game/menu/state.rs`) and loops: draw → present → poll events (50ms timeout) → feed each event to `menu.handle_event(&event, config)`. `MenuState` internally has a `Screen` enum (`Main` / `Settings`) not exposed to `app.rs`; `handle_event` returns `Option<MenuResult>`, where `MenuResult` is `Play`, `LoadGame(usize)`, or `Quit` (`src/game/menu/state.rs:8-15`). When a result comes back, `config.save()` is called (so any settings changes made in the Settings screen persist) and the result is returned to the caller. Volume settings (`music_volume`/`sfx_volume`/`ambient_volume`) are re-applied to the live `AudioEngine` every iteration, not just on change, so live-adjusting a slider in the Settings screen is heard immediately.

### `run_chargen` (`src/app.rs:246-277`)

Same shape as `run_menu` but drives `ChargenState` (`src/game/chargen/state.rs`), a multi-`Step` wizard (`Name → Age → Class → Subclass → Stats → Talent → Confirm`, per `Step` enum). Returns `Ok(Some(Character))` on `ChargenResult::Done`, `Ok(None)` on `ChargenResult::Cancel` or window close.

### `run_game` (`src/app.rs:287-383`)

This is the actual gameplay loop, native-only in signature (it takes `&mut Window`/`Terminal`/`Renderer` by reference and an `Option<(usize, SaveData)>` for "was this a load") but delegates per-frame work to the same helpers `web.rs` uses.

Setup:
1. Compute `GameLayout::from_grid(gw, gh)` (fixed-size stats/log panel math, `src/game/state.rs:546-556`) and a `Viewport` sized to the map area.
2. Build `GameState`: either `GameState::from_save(save)` with `gs.active_slot = slot` set explicitly (loading), or `GameState::new(&character, Rng::from_time())` (fresh game, time-seeded RNG — `Rng::from_time()` is cfg-gated per platform in `src/game/rng.rs:16-29`, using `SystemTime` natively and `js_sys::Math::random()` on wasm).
3. Push a zone-transition animation, set Discord presence to "in game", and start the zone's background music track (`audio.play_zone_music(gs.zone_music_id())`).

Main loop body, each iteration:

- **If `gs.animations.is_playing()`**: tick the animation queue, render (with `melee_grid: None`), poll input only to catch resize events (any key input is effectively swallowed — animations block gameplay input), and `continue`. This is how the zone-transition banner and screen-shake-on-death are guaranteed to play to completion before input resumes.
- **Else if `gs.projectile.animating`**: same shape, but calls `tick_projectile(&mut gs, ...)` (re-exported from `game::combat`) to advance an in-flight arrow/bolt/bullet one step per frame, then renders and continues.
- **Else** (normal play): poll events (50ms timeout). `Event::Resize` → `handle_resize`. `Event::Key(ke)` → `handle_game_key(&ke, &mut gs, ...)`; if it returns `true`, `run_game` returns `Ok(())` immediately (back to the outer menu loop). After draining events, recompute FOV (`gs.game_map.compute_fov(...)`, sight radius `10 + perception`) and re-center the viewport, then call `render_frame`, passing `Some((cursor_x, cursor_y, range))` for the melee-grid highlight overlay only when `gs.mode` is `MeleeGrid` or `SpecialMeleeGrid`.

Note the loop never explicitly checks `gs.mode == GameMode::Dead`; death is handled entirely through key dispatch (`GameMode::Dead` only accepts `Escape`, which returns `true` from `handle_game_key` and ends the loop) and through `render_frame`'s `match gs.mode` drawing the death overlay when applicable.

### `render_frame` — draw order (`src/app.rs:1169-1366`)

`render_frame` is called once per frame from every branch of both native's `run_game` and web's `tick_game`. Draw order (each layer is z-stacked on top of the previous by mutating the shared `Terminal` glyph grid):

1. `terminal.clear()`.
2. **Map tiles**: `terminal.blit(&gs.glyphs, ...)` blits the precomputed glyph buffer for the dungeon map, offset by the viewport camera position *plus* the current screen-shake offset (`gs.animations.shake_offset`) — this is how the shake animation visually shakes the whole map.
3. **FOV overlay**: `apply_fov_overlay(...)` darkens/hides tiles outside the player's visibility radius.
4. **Entities**: every `alive` entity that is currently visible (`gs.game_map.is_visible(e.x, e.y)`) is drawn at its glyph/color, bold style.
5. **Player**: drawn last among "actors" as a yellow bold `@`, always on top of any entity at the same cell.
6. **Debris warnings**: `gs.debris_warnings` (falling-ceiling style hazards) drawn as `!` (red, ≤1 turn left) or `?` (dark yellow, more turns left) with a dark red-tinted background, only when visible.
7. **Targeting overlay**: if `gs.targeting.active`, draws the ranged/magic aim reticle and any relevant hit-chance info via `draw_targeting_overlay`, keyed off the equipped weapon's scaling stat.
8. **Scroll-aim cursor**: if `gs.mode == GameMode::ScrollAim`, overlays a cyan `?` at the targeting cursor (separate from the weapon targeting overlay above — no weapon-stat computation needed for scrolls).
9. **Projectile animation frame**: `gs.projectile.render_info()` draws the currently-flying projectile glyph, if any.
10. **Animation cells**: `gs.animations.render_cells()` — arbitrary per-cell animation frames (e.g. melee slash flashes), skipped if `wx < -50` (a sentinel for "off-screen/inactive").
11. **Centered animation texts**: `gs.animations.centered_texts()` — e.g. the zone-transition banner text, floating damage-ish messages, centered horizontally on the map and offset vertically by `y_offset`.
12. **Melee-grid highlight**: if the caller passed `Some((cursor_x, cursor_y, range))` (only true in `MeleeGrid`/`SpecialMeleeGrid` mode — and note native's `run_game` also passes this for `SpecialMeleeGrid` while web's `tick_game` currently only checks `MeleeGrid`, see the parity table in §6), tints the reachable cells and highlights the aimed cell.
13. **Chrome**: `draw_frame` (panel borders), `draw_stats_panel` (character name/class, HP/gold/floor/bounty/level/xp bars), `draw_log_panel` (scrolling message log).
14. **Special-attack charge HUD**: a small stack of lines drawn just above the log panel (`layout.log_y - 5` and counting up) showing, conditionally: `[DUAL SHOT READY]` (Hunter dual-shot toggle), `[Arrows n/3]` (crossbow loaded count), `[Loading nt]` (crossbow reload countdown), `[Wand n/3]` (wand charge). These stack/overlap if multiple are active simultaneously (they will not be, in practice, since they're weapon-type-specific).
15. **Mode-specific full overlays**: a final `match gs.mode` draws the modal screen for whichever mode is active — dialogue box, chest loot/store box, inventory screen, targeting/melee/special-melee/scroll hint strips, NPC shop box, save-select overlay, death overlay, confirm-quit overlay, controls guide, or character sheet. Modes with no dedicated overlay (`Normal`) fall into the `_ => {}` arm.
16. `render_present(...)` — applies the optional CRT post-processing shader (`config.crt_enabled`) and presents the pixel buffer to the OS window / canvas.

`render_present` (`src/app.rs:1149-1167`) is the shared tail end of every render path: `renderer.render(terminal)` rasterizes the glyph grid to pixels, then if `config.crt_enabled`, CRT scanline/vignette/curvature parameters are pushed into the renderer and applied, then `window.present(renderer)` blits to screen. This function is also called directly (bypassing `render_frame`) by `run_splash`, `run_menu`, and `run_chargen`, since those screens don't need the game-specific overlay stack.

---

## 4. The web loop (`web.rs`)

### `Phase` enum and `App` struct

```rust
enum Phase {
    Menu(MenuState),
    Chargen(ChargenState),
    Game { gs: GameState, layout: GameLayout, viewport: Viewport, character: Character, current_zone: DungeonZone },
}

struct App {
    window: Window, terminal: Terminal, renderer: Renderer,
    config: Config, audio: Option<AudioEngine>, discord: GameDiscord,
    phase: Phase,
}
```

`Phase` is the web equivalent of "which native function are we currently inside" (`run_menu` vs `run_chargen` vs `run_game`'s loop body) — but since web has no call stack to park state on between frames, the per-phase state (`MenuState`, `ChargenState`, or the game bundle) is stored directly in the enum variant and mutated in place across ticks.

### `requestAnimationFrame` drives `tick()`

`start()` sets up a self-rescheduling closure: each browser paint, `app_ref.borrow_mut().tick()` runs, then immediately calls `request_animation_frame` again for the next paint. This means the "frame rate" of the whole game is whatever the browser's display refresh rate is (typically 60Hz via rAF), in contrast to native's poll-based timeouts (30/40/50ms depending on loop branch, which are *upper bounds* on how long `poll_events` blocks, not a fixed frame budget).

`App::tick()` (`src/web.rs:72-88`) first bails out if `!window.is_running()` (web's `Window::is_running()` is basically always `true` once created — there's no OS close button to press — so this is mostly dead-but-harmless code inherited from parity with native). It then reads which `Phase` variant is active into a plain integer tag (`phase_tag`) *before* dispatching, specifically to avoid holding a borrow of `self.phase` while also needing `&mut self` for the `tick_menu`/`tick_chargen`/`tick_game` calls — a borrow-checker workaround, not a behavioral choice.

### `tick_menu` / `tick_chargen` (`src/web.rs:90-165`)

Structurally identical to native's `run_menu`/`run_chargen` bodies, just flattened into "one iteration" instead of "one loop": draw, present, poll events (with a `0`ms timeout — see below), feed to `handle_event`, and on a terminal result mutate `self.phase` and `return` (ending this tick; the next rAF callback will run the new phase). Note `tick_chargen`, unlike native's `run_chargen`, does not resize `terminal`/`renderer` in a way that differs — it's the same code, just note that `web_window::Window` never actually emits `Event::Resize` (see §6), so this branch is unreachable in practice on web.

### `start_game` (`src/web.rs:167-196`)

Web's equivalent of the setup portion of native's `run_game` (before its `while` loop). Builds `GameLayout`/`Viewport`, constructs `GameState` from either a fresh character or a loaded save, and — **as of the fix described at the top of this document** — takes `loaded: Option<(usize, SaveData)>` and sets `gs.active_slot = slot` in the loaded branch, exactly mirroring native's `run_game` (`src/app.rs:305-311`). Pushes the zone-transition animation, updates Discord presence (a no-op on web — see `src/game/discord.rs:134-144`), and starts zone music. Finally assigns `self.phase = Phase::Game { .. }`.

Previously (pre-fix), the web build's `start_game` did not accept or apply the save slot, so after loading a save on web, `gs.active_slot` stayed at its `GameState`-default of `0` regardless of which slot was actually loaded — pressing "Save & Quit" (`GameMode::ConfirmQuit` → cursor `0`) would silently overwrite slot 0 instead of the slot the player loaded from. This is now fixed; do not reintroduce a `start_game` signature that drops the slot.

### `tick_game` (`src/web.rs:198-283`)

The web equivalent of one iteration of native's `run_game` `while` loop body — same three-way branch (animation tick / projectile tick / normal input+render), same calls into `app::render_frame`, `app::tick_projectile`, `app::handle_resize`, and `app::handle_game_key`. Two differences worth calling out:

- It destructures `self.phase` with `let Phase::Game { ref mut gs, ... } = self.phase else { return };` to get simultaneous mutable access to all the game-phase fields without fighting the borrow checker (a `RefCell`/`Rc` pattern substitute for what native gets for free from separate stack locals).
- The melee-grid highlight condition only checks `gs.mode == GameMode::MeleeGrid` (`src/web.rs:265-269`), whereas native's equivalent check in `run_game` (`src/app.rs:377-379`) also matches `GameMode::SpecialMeleeGrid`. This means on the web build, the reachable-cell tint is not drawn while aiming a Knight line-strike or Assassin triple-strike (`SpecialMeleeGrid`) — the mode-specific hint text at the bottom of the screen still appears (that's driven by `render_frame`'s internal `match gs.mode`, which is shared code), but the highlighted-cell overlay does not. This is a pre-existing small native/web visual inconsistency, not one of the two bugs this pass fixed — flagged here as a gotcha, not corrected, since the task only calls for documenting the current state.
- After `handle_game_key` returns `true` (`should_exit`), web resets to `Phase::Menu(MenuState::new())` and stops music in the same tick, rather than returning out of a function like native's `run_game` does — the effect (back to menu, same tick's frame already rendered) is equivalent.

### How it maps onto the same underlying game logic as native

All of the actual gameplay behavior — what a keypress does, how enemies act, how combat resolves, what gets rendered — lives in functions imported from `crate::game::*` and the shared `app::{render_frame, render_present, handle_resize, handle_game_key, tick_projectile}` functions. `web.rs` contains no game-rule logic of its own; it only contains the orchestration glue described above. This is intentional and is the reason the doc treats "native vs web" as a plumbing difference, not a logic difference — any bug fix to `handle_game_key` or `render_frame` automatically applies to both platforms since there is only one copy of that code.

---

## 5. Key dispatch: `handle_game_key` (`src/app.rs:479-1125`)

This is a single ~650-line function, `match gs.mode { ... }` over the `GameMode` enum, with a nested `match &ke.key` (and occasionally `ke.ctrl`) inside each arm. **If you're trying to find "what happens when the player presses key X," this is the one function to search** — search for the `Key::Char('x')` or `Key::Escape`/`Key::Enter` pattern inside the relevant `GameMode` arm. There is no other key-routing table; input handling is not spread across multiple files for the in-game phase (menu/chargen input handling lives separately in `MenuState::handle_event` / `ChargenState::handle_event`).

Signature:

```rust
pub(crate) fn handle_game_key(
    ke: &crate::input::KeyEvent,
    gs: &mut GameState,
    character: &mut Character,
    current_zone: &mut DungeonZone,
    discord: &mut GameDiscord,
    audio: &mut Option<AudioEngine>,
    config: &mut Config,
) -> bool
```

Returns `true` when the caller (native's `run_game` loop, web's `tick_game`) should end the current game session and return to the menu. This happens from exactly two places: `GameMode::ConfirmQuit` when the player confirms "Save & Quit" or "Quit without saving" (`Enter` with `confirm_quit_cursor` 0 or 1), and `GameMode::Dead` on `Escape` (acknowledging the permadeath screen).

### `GameMode` enum (`src/game/state.rs:24-57`)

| Variant | Meaning | Entered via |
|---|---|---|
| `Normal` | Default movement/exploration state. | Default; returned to from almost every other mode via `Escape` or completing an action. |
| `Targeting` | Aiming a ranged/magic weapon. | `F` in `Normal` with a non-melee weapon equipped. |
| `MeleeGrid` | Choosing a cell to melee-attack (any weapon). | `Ctrl+E` in `Normal`. |
| `SpecialMeleeGrid` | Directional/target picker for a weapon-specific special attack. | `Q` in `Normal`, only for Knight weapons (Sword/Spear/Scimitar → line strike) or Assassin weapons (Dagger/Poniard/Estoc → triple strike). |
| `ScrollItemPick` | Picking a backpack item to apply Identify/Enchant to. | Reading an Identify/Enchant scroll (`d` in `InventoryScreen`) with INT ≥ 5. |
| `ScrollAim` | Aiming a Fireball/Lightning/Teleport scroll at a map tile. | Reading one of those scrolls with INT ≥ 5. |
| `InventoryScreen` | Backpack/equipment browsing and management. | `I` in `Normal`. |
| `Dialogue` | NPC conversation text box. | Interacting (`E`) with a dialogue-bearing NPC (via `interact_adjacent`, not shown in the key-dispatch table since it's triggered from `Normal`'s `e` handler calling into `game::action`). |
| `ChestLoot` | Taking items out of an opened chest. | Interacting with a chest. |
| `ChestStore` | Depositing backpack items into a chest; also entered automatically when a looted chest becomes empty. | `d` in `ChestLoot`, or chest auto-empties. |
| `NpcShop` | Buying/selling/upgrading via a profession NPC (Blacksmith/Seamstress/Merchant/Hunter). | Interacting with a shop NPC. |
| `SaveSelect` | Choosing a save slot to write to. | `Ctrl+S` in `Normal`. |
| `Dead` | Permadeath screen. | HP drops to ≤0 after any enemy turn (see §7). |
| `ConfirmQuit` | "Save & Quit / Quit without saving / Cancel" dialog. | `Escape` in `Normal`. |
| `ControlsGuide` | Full-screen controls reference overlay. | `Ctrl+G` in `Normal`. |
| `CharacterSheet` | Character stats/talent overlay. | `Ctrl+I` in `Normal`. |

### `GameMode::Normal` key reference (`src/app.rs:489-564`)

This is the largest and most important arm — the state the player spends most of their time in. Full key table:

| Key | Action | Spends a turn? |
|---|---|---|
| `Ctrl+S` | Enter `SaveSelect`, cursor preset to `gs.active_slot`. | No |
| `W`/`↑`, `S`/`↓`, `A`/`←`, `D`/`→` | `try_move(gs, dx, dy)` — move or bump-attack. | Yes, if the move/attack function itself advances `gs.turn` (movement into open space or a successful bump always does; see `game::action::try_move`). |
| `.` or `Space` | Wait one turn in place (`gs.turn += 1` directly). | Yes |
| `>` | `descend_stairs(gs, current_zone, discord, audio)` — only succeeds if standing on stairs; updates `current_zone` and Discord presence on success. | Yes, on success |
| `F` | If a non-melee weapon is equipped: enters `Targeting` and activates the targeting cursor at the player's position. If melee or no weapon: prints a hint message, no mode change. | No |
| `Ctrl+I` | Enter `CharacterSheet`. | No |
| `I` | Enter `InventoryScreen`, reset `gs.inv_cursor` to 0. | No |
| `Ctrl+E` | Enter `MeleeGrid`. Sets `gs.melee_range` (2 for an equipped Spear, else 1) and seeds the cursor one tile "up" from the player, clamped to range. | No |
| `Q` | `handle_special_attack_q(gs, character, audio)` — see the dedicated subsection below. Turn cost depends on weapon type. | Weapon-dependent |
| `E` | `interact_adjacent(gs, character, audio)` — talk to an NPC, open a chest, enter a shop, etc., depending on what's adjacent. | Depends on the interaction |
| `Ctrl+G` | Enter `ControlsGuide`. | No |
| `G` (no ctrl) | No-op (explicitly matched to swallow the key rather than falling through to movement handling for any other reason — there is no `G`-only action). | No |
| `F1` | Toggle `config.crt_enabled` and immediately `config.save()`. | No |
| `Escape` | Reset `gs.confirm_quit_cursor = 0` and enter `ConfirmQuit`. | No |
| *(anything else)* | No-op. | No |

The arm captures `old_turn = gs.turn` before this match and runs the shared "did a turn happen" check (§7) afterward — this is the *only* `GameMode` arm that uses the diff pattern rather than calling `enemy_turn` inline, because it's the only arm mixing turn-spending and non-turn-spending keys in one match.

### Other modes, briefly

- **`Targeting`**: `WASD`/arrows move the aim cursor (`gs.targeting.move_cursor`); `Tab` cycles between valid targets in range (`cycle_target`); `Enter` fires (`fire_projectile`, which internally starts the projectile-animation phase handled by `tick_projectile` back in the main loop); `Escape` or `F` cancels back to `Normal`.
- **`InventoryScreen`**: `W`/`S` move the backpack cursor; `Enter` equips a weapon at the cursor (if the entry has a `weapon` payload); `A` equips armor; `U` unequips the main hand; `1`-`4` unequip armor slots 1-4 directly (bypassing the cursor); `D` uses/reads the item under the cursor (branches heavily on `Consumable::Scroll`/`Consumable::Potion` and the character's Intelligence stat — see below); `X` drops the item under the cursor; `Escape`/`I` returns to `Normal`.
- **`Dialogue`**: `Enter`/`Space` advances to the next dialogue line, wrapping back to `Normal` when the NPC's line list is exhausted; `Escape` exits immediately.
- **`ChestLoot`** / **`ChestStore`**: mirror-image cursor screens over the chest's `items` vs. the player's `gs.inventory.backpack`; `Enter` moves the item under the cursor across; `D` swaps between the two screens; `Escape` closes the chest UI. `ChestLoot` auto-transitions to `ChestStore` once the chest is emptied.
- **`NpcShop`**: `W`/`S` move within the current shop tab (buy/sell, tab count from `npc_shop_option_count`, which itself branches on `NpcProfession` — Blacksmith/Seamstress/Merchant/Hunter each expose a different option count); `Tab` switches between the two shop tabs and resets the cursor; `Enter` calls `npc::handle_shop_action(prof, tab, cursor, gs, character)`; `Escape` exits.
- **`MeleeGrid`**: `WASD`/arrows move a range-clamped attack cursor around the player; `Enter` calls `execute_melee_grid_attack` then unconditionally `enemy_turn`+death-check; `Escape` cancels.
- **`SpecialMeleeGrid`**: same cursor mechanics as `MeleeGrid` but always clamped to range 1 regardless of `gs.melee_range`; `Enter` branches on equipped weapon type between `execute_assassin_triple` (if an enemy is at the cursor, else a whiffed-attack message + manual `gs.turn += 1`) and `execute_knight_line`, then calls `gs.tick_crossbow_loading()` before the unconditional `enemy_turn`+death-check.
- **`ScrollItemPick`** / **`ScrollAim`**: two-step targeting flows entered from `InventoryScreen`'s `D` handler for INT ≥ 5 characters reading Identify/Enchant (item-pick) or Fireball/Lightning/Teleport (position-aim) scrolls. The scroll is *not* removed from the backpack merely by entering these modes — removal only happens inside the `Enter` handler, alongside the relevant `use_scroll_*` call, followed by an unconditional `enemy_turn`+death-check. `Escape` in either mode just clears `gs.pending_scroll` and returns to `Normal`; since the scroll was never removed from the backpack in the first place, there's nothing to restore — the read attempt simply never happened.
- **`SaveSelect`**: `W`/`S` wrap-cycle through `save::MAX_SLOTS` (3) slots; `Enter` serializes via `gs.to_save_data(character)` and calls `save::save_game`, updating `gs.active_slot` on success; `Escape` cancels without saving.
- **`ConfirmQuit`**: `W`/`S` wrap-cycle a 3-option cursor (Save & Quit / Quit without saving / Cancel); `Enter` dispatches on `gs.confirm_quit_cursor` (0 → save then return `true`; 1 → return `true`; other → back to `Normal`); `Escape` also cancels back to `Normal`.
- **`Dead`**: only `Escape` does anything (returns `true`, ending the session — see the permadeath gotcha in §7).
- **`ControlsGuide`** / **`CharacterSheet`**: pure read-only overlays; `Escape` (and, for the guide, also `G`; for the sheet, also `Ctrl+I`) returns to `Normal`.

### Two small helper functions worth knowing about

- `clamp_cursor(cursor: &mut usize, len: usize)` (`src/app.rs:52-56`) — after removing an item from a `Vec` (dropping/equipping/storing/selling), several arms call this to pull a now-out-of-bounds cursor back to the new last valid index (or `0` if the vec is now empty). It's a three-line function reused across `InventoryScreen`, `ChestLoot`, `ChestStore`, `ScrollItemPick`, and the scroll-use paths — anywhere a list the cursor indexes into can shrink out from under it mid-interaction.
- `npc_shop_option_count(gs: &GameState) -> usize` (`src/app.rs:58-83`) — computes how many selectable rows the current `NpcShop` tab has, branching on the shop NPC's `NpcProfession`. This exists because `NpcShop`'s `W`/`S`/`Enter` handlers all need to know the valid cursor range and it depends on profession-specific business rules (e.g. Blacksmith's buy tab is "upgrade" plus one row per upgradable backpack item; the sell tab is one row per backpack item regardless of profession).
- **`InventoryScreen`** handles equip main-hand (`Enter`), equip armor (`a`), unequip main-hand (`u`), unequip armor slot 1-4 (`1`-`4`), use/read consumable (`d` — this arm contains its own INT-gating logic for scrolls: INT ≤3 can't read scrolls at all, INT ==4 gets an untargeted generic use, INT ≥5 routes into `ScrollItemPick` or `ScrollAim` depending on scroll kind), and drop (`x`).
- **`MeleeGrid`** / **`SpecialMeleeGrid`** both implement a cursor-clamped-to-range WASD grid picker; `SpecialMeleeGrid`'s `Enter` branches on the equipped weapon type to decide between `execute_assassin_triple` (if an enemy occupies the cursor cell, else a "hits nothing" message and a spent turn) and `execute_knight_line`.
- **`ScrollItemPick`** / **`ScrollAim`** manage the two-step scroll-casting flow set up by `InventoryScreen`'s `d` handler; both are careful to remove the scroll from the backpack and adjust the target index if the scroll's own former index was before the target (`ScrollItemPick`'s `adjusted` calculation).
- **`SaveSelect`** wraps the cursor around `save::MAX_SLOTS` (3) and calls `save::save_game(gs.save_cursor, &data)`, updating `gs.active_slot` to the slot just saved to on success.
- **`ConfirmQuit`** cursor `0` = save via `gs.to_save_data(character)` + `save::save_game(gs.active_slot, ...)` then return `true`; cursor `1` = return `true` without saving; cursor `2` (or any other) = cancel back to `Normal`.
- **`Dead`** only responds to `Escape`, returning `true`. Note `GameState::player_died()` (`src/game/state.rs:355-364`) already deletes all save slots via `save::delete_all_saves()` at the moment of death (permadeath) — so `ConfirmQuit`'s "save" option is never reachable once dead, and there is nothing left to lose by the time this screen is showing.

### `handle_special_attack_q` (`src/app.rs:386-475`)

Called from `Normal`'s `q` key. Branches on `gs.inventory.equipped_weapon().weapon_type`, gated by a class check (`character.subclass != Some(specialist)` blocks non-specialists from using another class's weapon special):

- **Knight weapons** (Sword/Spear/Scimitar): opens `SpecialMeleeGrid` with a direction-picker message.
- **Barbarian weapons** (WarHammer/DualAxe/Mace): calls `execute_barbarian_sweep(gs, character, audio)` directly and **does not** call `enemy_turn` itself (this is the first of the two bugs fixed for this doc — see below and §7).
- **Assassin weapons** (Dagger/Poniard/Estoc): opens `SpecialMeleeGrid` with a target-picker message.
- **Hunter bows** (StealthBow/Bow/HuntingBow): toggles `gs.hunter_dual_mode` (no turn spent — it's a stance toggle, not an action).
- **Crossbows** (Light/regular/Mech): loads one arrow over 2/3/4 turns respectively, incrementing `gs.turn` directly (bypassing the generic `old_turn` check entirely, since this code path is not inside `Normal`'s outer match branch in a way that shares the check — it manually calls `gs.turn += 1` and relies on the *caller's* `if gs.turn > old_turn` check in `Normal`, since `handle_special_attack_q` is invoked from within that same `Normal` match arm, before the post-match check runs).
- **Wand**: increments `gs.wand_charge` (max 3), also spending a turn via direct `gs.turn += 1`.
- **Ranger/Warlock/Cleric weapons**: no `Q` special exists; prints a message and does nothing else.

---

## 6. Native vs WASM parity table

| Concern | Native (`app.rs` + `engine::window`) | Web (`web.rs` + `engine::web_window`) | Notes |
|---|---|---|---|
| Splash screen | `run_splash` — animated intro, runs once at process start. | **None.** `App::new()` goes straight to `Phase::Menu`. | If you change splash behavior, there is no web equivalent to keep in sync — it's native-only by design. |
| Top-level loop shape | Blocking `while window.is_running()` loops (`run_native`, `run_menu`, `run_chargen`, `run_game`), state held as stack locals. | Event-driven: `requestAnimationFrame` calls `App::tick()` once per browser paint; state held in a persistent `App`/`Phase` struct. | Any new top-level phase must be added to *both* the native `match result { .. }` in `run_native` and the `Phase` enum + `tick_*` methods in `web.rs`. |
| Window/canvas resize | `winit` emits `WindowEvent::Resized`; `Window::poll_events` converts it to `Event::Resize(w, h)`; both `run_menu`/`run_chargen`/`run_game` and `render`-adjacent code call `handle_resize` / resize `terminal`+`renderer` inline. | `web_window::Window` **never emits `Event::Resize`** — the canvas is a fixed pixel size set once in `Window::new` (CSS scales it to fill the page via `width:100%; height:100%; object-fit:contain`), and no `resize` DOM listener is registered. | The `Event::Resize` handling code in `web.rs`'s `tick_menu`/`tick_chargen`/`tick_game` is dead code on the current web build — harmless (it mirrors native for future-proofing / shared code paths) but will never fire unless a resize listener is added to `web_window.rs`. |
| Audio init | `AudioEngine::new()` (rodio-backed, `src/engine/audio.rs`) — real output device, `Option` because device init can fail. | `AudioEngine::new()` (`src/engine/web_audio.rs`) — Web Audio API, wrapped so a `click` listener calls `.resume()` on the underlying `AudioContext` (browser autoplay policy). | Both are named `AudioEngine` via `cfg`-gated re-export in `src/engine/mod.rs:16-19`, so `app.rs`'s calls to `audio.play_zone_music(...)`, `set_music_volume`, etc. are identical source text on both platforms — only the web path additionally needs the one-time `resume()` kick, handled entirely inside `web.rs::start()`, not inside `App::tick()`. |
| Discord Rich Presence | `GameDiscord` connects to a local Discord IPC socket; real presence updates (`src/game/discord.rs:1-130`). | `GameDiscord` is a zero-field stub struct; every method is a no-op (`src/game/discord.rs:134-144`). | Calls to `discord.set_menu()`/`set_in_game(...)`/`set_game_over(...)` appear identically in both `app.rs` and `web.rs` — no `cfg` branching needed at the call site, only inside `discord.rs`. |
| Save storage | Filesystem (`src/game/save.rs`, native branch): JSON files under a saves directory. | `localStorage` (`src/game/save.rs`, wasm branch): JSON strings keyed by slot. | Same `save::save_game`/`save::load_game` function names/signatures on both platforms (cfg-gated internally in `save.rs`), so `app.rs`'s `SaveSelect`/`ConfirmQuit` handling in `handle_game_key` needs no platform branching at all. |
| RNG seeding | `Rng::from_time()` uses `SystemTime::now()` nanos. | `Rng::from_time()` uses `js_sys::Math::random()`. | Same call site in both `run_game`/`start_game` (`GameState::new(&character, Rng::from_time())`); divergent implementation is entirely inside `src/game/rng.rs:16-29`. |
| `start_game`/`run_game` setup | `run_game(..., loaded: Option<(usize, SaveData)>)` sets `gs.active_slot = slot` when `loaded.is_some()`. | `start_game(&mut self, character, loaded: Option<(usize, SaveData)>)` — **as of this fix**, also sets `gs.active_slot = slot`. | This is the second bug fixed for this doc: web previously did not accept/apply the slot at all, so save-and-quit after loading a save on web could write to the wrong (default `0`) slot. Now both platforms match exactly. |
| Melee-grid highlight condition in the main render call | Highlights for `MeleeGrid` **and** `SpecialMeleeGrid` (`src/app.rs:377-379`). | Highlights only for `MeleeGrid` (`src/web.rs:265-269`). | Pre-existing minor visual inconsistency (not one of the two bugs called out for this pass) — noted as a gotcha in §4 and §7. Fix by mirroring native's `||` condition into `web.rs::tick_game` if desired. |
| Frame pacing | `poll_events(timeout_ms)` blocks up to 30/40/50ms depending on the loop branch (animation / projectile / normal), effectively rate-limiting to roughly 20-30Hz when idle, but returns immediately once an event is queued. | `poll_events(0)` never blocks (web's event queue is filled asynchronously by DOM listeners); pacing is entirely governed by the browser's `requestAnimationFrame` cadence (typically 60Hz). | Gameplay-visible animation speed (e.g. screen shake duration in frames) may *feel* faster on web than native purely due to this difference, since both count "frames," but frames arrive at different real-world rates. |
| Shared rendering/dispatch code | `render_frame`, `render_present`, `handle_resize`, `handle_game_key`, `handle_special_attack_q`, `tick_projectile` (re-exported), `npc_shop_option_count`, `clamp_cursor` — all defined once in `app.rs`, not `cfg`-gated, called from both `app.rs`'s own native loops and from `web.rs`. | Same functions, imported via `use crate::app::{...}` (`src/web.rs:11`). | This is the most important row: **the vast majority of behavior lives here and is not duplicated at all.** Only the outer plumbing (window/canvas ownership, loop vs. tick, phase storage) is duplicated between the two files. |

---

## 7. Gotchas

### The "did a turn happen" pattern

Nearly every action that should let enemies act follows the same idiom:

```rust
let old_turn = gs.turn;
// ... handle key, possibly gs.turn += 1 somewhere inside a called function ...
if gs.turn > old_turn {
    enemy_turn(gs, character, audio);
    if gs.hp <= 0 {
        gs.player_died();
        discord.set_game_over(gs.floor as i32);
    }
}
```

The canonical instance is `Normal`'s match arm in `handle_game_key` (`src/app.rs:490` sets `old_turn`, `:557-563` checks it), but the same `enemy_turn` + death-check pair is repeated *inline* (not factored into a helper) in several other `GameMode` arms that don't go through the generic `old_turn` diff because they already know a turn was just spent: `InventoryScreen`'s `d` handler (three separate call sites — MagicMap scroll, INT==4 generic scroll use, and potion use), `MeleeGrid`'s `Enter`, `SpecialMeleeGrid`'s `Enter`, `ScrollItemPick`'s `Enter`, and `ScrollAim`'s `Enter`. **There are roughly seven near-identical copies of the `enemy_turn(...); if gs.hp <= 0 { player_died(); discord.set_game_over(...); }` triplet in `handle_game_key`.** If enemy-turn logic or the death-check ever needs to change, grep for `enemy_turn(gs, character, audio)` across `app.rs` — every call site needs the same treatment; there is no single choke point.

Why does `Normal` use the `old_turn` diff instead of just calling `enemy_turn` inline like the others? Because `Normal`'s match has many arms that do *not* spend a turn (opening a menu, toggling CRT, entering targeting mode) mixed with ones that do (movement, waiting, descending stairs) — the diff pattern is a cheap way to cover all turn-spending arms without annotating each one individually. The other modes' `Enter` handlers are single-purpose (there's only one thing `Enter` can do in `MeleeGrid`, for instance), so they just call `enemy_turn` unconditionally at the point they know a turn was spent.

### Barbarian special attack — do not double-call `enemy_turn`

`handle_special_attack_q`'s Barbarian branch (`src/app.rs:412-418`) is the one case where a function called *from inside* `Normal`'s match arm (`execute_barbarian_sweep`) itself increments `gs.turn`, and the surrounding code deliberately does **not** also call `enemy_turn` — it relies entirely on `Normal`'s outer `old_turn` check running after the match returns. The comment left in the source is explicit about this:

```rust
// execute_barbarian_sweep already advances gs.turn; the caller's
// `if gs.turn > old_turn { enemy_turn(...) }` check resolves the
// enemy turn once. Do not call enemy_turn here too.
execute_barbarian_sweep(gs, character, audio);
```

This is the first of the two bugs fixed for this documentation pass: previously, `handle_special_attack_q`'s Barbarian arm *also* called `enemy_turn` directly, so a single Barbarian sweep triggered two enemy turns in one player action (once from the explicit call, once from `Normal`'s `old_turn` check firing afterward because `gs.turn` had indeed advanced). If you're adding a new `Q`-special weapon branch that advances `gs.turn` itself, follow the Barbarian pattern (let the caller's `old_turn` check handle it) — do **not** follow the crossbow/wand branches' pattern of `gs.turn += 1` without an explicit `enemy_turn` call, since those *also* rely on the outer `old_turn` check, just via a plain increment rather than a combat function. In short: inside `Normal`'s `q` arm, nothing should ever call `enemy_turn` directly — that arm's turn resolution is handled exactly once, by the `Normal` block's trailing `if gs.turn > old_turn` check, no matter which weapon branch fired.

### `active_slot` must be set on load, on both platforms

`GameState::new` and `GameState::from_save` both default `active_slot` to `0` internally (`src/game/state.rs:248`, `:310`). It is the *caller's* responsibility to overwrite it with the actual loaded slot immediately after construction when resuming a save — both `run_game` (native, `src/app.rs:305-308`) and `start_game` (web, `src/web.rs:173-176`) do this with the identical two-line pattern:

```rust
let mut gs = if let Some((slot, save)) = loaded {
    let mut gs = GameState::from_save(save);
    gs.active_slot = slot;
    gs
} else {
    GameState::new(&character, Rng::from_time())
};
```

This is the second bug fixed for this documentation pass: web's `start_game` previously took only `character: &Character` with no `loaded` parameter at all, so it always went through the `GameState::new(...)` branch even when the caller had just loaded a save — `active_slot` silently stayed `0`. `gs.active_slot` is read in exactly two places in `handle_game_key`: `SaveSelect`'s initial cursor position (`gs.save_cursor = gs.active_slot` when entering the mode, `Ctrl+S`) and `ConfirmQuit`'s save option (`save::save_game(gs.active_slot, &data)`). Any future refactor that adds a third way to construct a `GameState` from a save must remember to set `active_slot` too — nothing enforces this at the type level (it's a plain `usize` field with no invariant checking).

### Permadeath erases saves at the moment of death, not on quit

`GameState::player_died()` (`src/game/state.rs:355-364`) calls `save::delete_all_saves()` immediately when HP drops to ≤0, before the player has acknowledged the death screen or pressed anything. This means the "Save & Quit" option in `ConfirmQuit` is unreachable in practice once dead (the player is forced into `GameMode::Dead`, which only accepts `Escape`), but it also means there is no "undo" — closing the app without pressing anything further still results in erased saves, since deletion already happened synchronously inside the key-handling call that dropped HP to zero.

### Animation and projectile phases block input entirely

Both native's `run_game` and web's `tick_game` check `gs.animations.is_playing()` and `gs.projectile.animating` *before* polling for `Event::Key` at all — during these phases, keyboard input is drained (native still polls, but only resize events are acted on; the key events, if any arrive, are silently discarded since the `for event in events` loop in those branches doesn't match `Event::Key`) and the render loop free-runs until the animation/projectile finishes. If a new animation type is added that should be interruptible by input, this early-return structure needs to change in both files identically (it currently isn't interruptible in either).

### `handle_game_key`'s size means grep, not skim

At ~650 lines with 15 `GameMode` arms each containing their own nested `match &ke.key`, this is not a function to read top-to-bottom when investigating a specific keybinding bug. Search for the literal key pattern (e.g. `Key::Char('x')`) combined with the known or suspected `GameMode`, or search for the feature name (e.g. `chest_cursor`, `shop_tab`, `pending_scroll`) to jump to the relevant arm.

### Resize is effectively native-only right now

Because `engine::web_window::Window` never produces `Event::Resize` (no listener registered, fixed canvas backing size — see §6), all `handle_resize` calls reachable from `web.rs` are currently unreachable dead paths. This is fine as-is (the canvas scales via CSS instead), but it means testing resize-related layout code (`GameLayout::from_grid`, `Viewport::resize`) by resizing the browser window will not exercise it — only resizing the native OS window will.
