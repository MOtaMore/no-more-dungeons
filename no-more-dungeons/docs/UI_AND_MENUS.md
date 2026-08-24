# UI: Menus, Character Creation & HUD

## 1. Purpose & scope

This document covers the presentation layer of *No More Dungeons*: the main
menu and settings screens, character creation, the in-game HUD and overlay
screens (inventory, shops, character sheet, controls guide), the ASCII
particle/animation system, and Discord Rich Presence integration.

It was written by reading the current source directly, in full, on
2026-08-18:

- `src/game/menu/mod.rs`, `state.rs`, `settings.rs`, `draw.rs`
- `src/game/chargen/mod.rs`, `data.rs`, `state.rs`, `draw.rs`
- `src/game/draw.rs` (in-game HUD/overlay rendering, 939 lines)
- `src/game/animation.rs`
- `src/game/discord.rs`
- Supporting context: `src/app.rs` (native game loop / consumer of the
  animation queue), `src/game/config.rs` (`Config` persistence),
  `src/game/state.rs` (`GameLayout`), `src/engine/terminal.rs` (drawing
  primitives and bounds behavior)

It intentionally ignores any pre-existing `.md` files in the repo as a
source of truth, and ignores the sibling `legacy/` directory entirely. All
statements below are traceable to the files listed above as they exist
right now, including a chargen fix that landed just before this was
written (see §3.3).

The rendering model throughout the project is a fixed-size character grid
(`Terminal`, `src/engine/terminal.rs`) addressed by `(x, y)` cell
coordinates, `Glyph { ch, fg, bg, style }` per cell, with `Color` values
(named ANSI-ish colors or `Color::Rgb(r,g,b)`). All the modules below
build their visuals by issuing `terminal.print/fill/draw_box/set/...`
calls directly against this grid — there is no retained widget tree, no
layout engine, and no diffing; each frame is drawn from scratch.

---

## 2. Menu system (`game/menu/*`)

### 2.1 Module layout

`src/game/menu/mod.rs` just re-exports:

```rust
mod draw;
pub mod settings;
mod state;

pub use draw::draw_menu;
pub use state::{MenuResult, MenuState};
```

So the public surface consumed by `app.rs` is `MenuState` (owns
navigation/cursor state) and `draw_menu` (pure rendering function), plus
`settings::SettingsScreen`/`SettingsTab` for the settings sub-screen.

### 2.2 `MenuState` (`menu/state.rs`)

`MenuState` models three screens via a private `Screen` enum:

```rust
enum Screen {
    Main,
    Settings(SettingsScreen),
    LoadSelect,
}
```

- `MenuResult` is what the menu loop can resolve to for the caller in
  `app.rs`: `Play`, `LoadGame(usize)` (0-based save slot), or `Quit`.
- The main-menu entry list is *not* static — `build_main_entries()`
  (`menu/state.rs:25`) conditionally prepends `"Continue"` only if
  `save::has_any_save()` is true, then always appends `"New Game"`,
  `"Settings"`, `"Quit"`. `MenuState::refresh()` rebuilds this list and
  resets the cursor to 0; it's meant to be called when control returns to
  the menu from a finished/aborted game so a freshly-created save makes
  `"Continue"` appear without restarting the process.
- `handle_event(&mut self, event, config: &mut Config)` dispatches on the
  current `Screen`. Note it takes `&mut Config` directly — the menu owns
  no config state itself; `SettingsScreen::handle_event` mutates the
  caller's `Config` in place. This is the only path by which UI input
  changes persisted settings.
- Main-menu navigation (`handle_main`): `W`/`Up` and `S`/`Down` wrap
  around the entry list; `Enter` matches on the *label string* of the
  selected entry (`"Continue"`, `"New Game"`, `"Settings"`, `"Quit"`) to
  decide what to do — i.e., the dispatch is coupled to the display text,
  not a separate enum, so renaming a label in `build_main_entries()`
  would silently break the corresponding `Enter` branch in `handle_main`.
  `Escape` on the main screen quits.
- `"Continue"` transitions to `Screen::LoadSelect` (`load_cursor` reset to
  0), not immediately to `MenuResult::LoadGame` — the user still has to
  pick a slot.
- Load-select (`handle_load_select`): `W/S` cycle through
  `save::MAX_SLOTS` slots (wrapping); `Enter` only produces
  `MenuResult::LoadGame(load_cursor)` if `save::list_slots()[load_cursor]`
  is `Some(..)` — selecting an empty slot is silently ignored, there is no
  audible/visual "invalid" feedback. `Escape` returns to `Screen::Main`.
- Settings: entering is `self.screen = Screen::Settings(SettingsScreen::new())`;
  `SettingsScreen::handle_event` returns a `SettingsResult` (`Stay` /
  `Back`) that `MenuState` translates into staying on the settings screen
  or popping back to `Screen::Main`.
- Accessors (`is_on_main`, `is_on_load_select`, `main_cursor`,
  `load_cursor`, `main_entries`, `settings`) exist purely so `draw.rs` can
  read state without `MenuState` depending on the `Terminal`/drawing
  types — a clean state/view split for this module (unlike the game HUD
  modules, see §7).

### 2.3 Settings screen (`menu/settings.rs`)

`SettingsTab` is `Graphics | Controls | Sound`, with `SettingsTab::ALL`
giving traversal order and `label()` giving display text. Tab switching
uses index arithmetic (`index()`/`from_index()`), not a `match`-based
next/prev, so adding a fourth tab only requires extending `ALL` and the
two match arms in `label()`/`index()`.

`SettingsScreen { tab: SettingsTab, row: usize }` — `row` is the cursor
position *within* the active tab, reset to 0 on every tab switch.

Row counts are separate constants per tab:

- `GFX_ROWS = 5` — row 0 CRT Filter toggle, row 1 CRT Type (cycles
  Classic/Flat/Curved), row 2 Curvature, row 3 Vignette, row 4 Intensity.
- `SND_ROWS = 3` — row 0 Music, row 1 SFX, row 2 Ambient.
- Controls tab has `max_rows() == 0`: it's purely informational (a static
  keybinding list), so `W/S` navigation and `A/D` adjustment are no-ops
  while on that tab (`max_rows() > 0` guards both `Up`/`Down` handlers).

Input handling in `handle_event`:

- `Tab` / `Shift+Tab` cycle `self.tab` forward/back through
  `SettingsTab::ALL` and reset `row = 0`.
- `W/Up`, `S/Down` move `row` within `[0, max_rows())`, wrapping.
- `A/Left`, `D/Right` call `adjust(config, -1 | 1)`.
- `Enter` calls `toggle(config)`.
- `Escape` returns `SettingsResult::Back` (handled by `MenuState` to pop
  to the main screen).

`adjust()` (the "hold and repeat" style interaction) branches on
`(self.tab, self.row)`:

- Graphics row 0 (CRT Filter): `Left`/`Right` don't decrement/increment a
  counter, they *set* `config.crt_enabled = dir > 0` directly — pressing
  Left always turns it off, pressing Right always turns it on (not a true
  toggle-via-arrows).
- Graphics row 1 (CRT Type): clamped `i8` cycle across 0..=2
  (`Classic/Flat/Curved`), clamped rather than wrapping — at the ends,
  repeated presses in the same direction are no-ops.
- Graphics rows 2–4 (Curvature/Vignette/Intensity): `u8` sliders, ±5 per
  keypress (`step = dir * 5`), clamped to `0..=100`.
- Sound rows 0–2 (Music/SFX/Ambient): same ±5-per-press pattern via
  `Config::set_music_volume`/`set_sfx_volume`/`set_ambient_volume`, which
  internally clamp to `0..=100` as well (belt-and-suspenders clamping —
  `adjust()` already clamps before calling the setter).

`toggle()` (bound to `Enter`) is a *different* mutation path than
`adjust()`:

- Graphics row 0: flips `crt_enabled` (a real toggle, unlike the
  arrow-key path above).
- Graphics row 1: advances CRT Type by one, wrapping mod 3 (unlike the
  clamped cycle from arrows).
- Sound rows 0–2: `Enter` is a **mute/restore** shortcut — if the volume
  is currently `> 0` it's set to exactly `0`; if it's `0` it's restored to
  a hardcoded default (`80` for Music/SFX, `60` for Ambient — matching
  `Config::default()`'s values, but duplicated here as literals rather
  than referencing the default). If a user had manually set a volume to a
  non-default value, muted it, then hit Enter again, they get the
  hardcoded default back, not their previous value — there's no "last
  volume before mute" memory.

### 2.4 Persistence via `Config`

`Config` (`src/game/config.rs`) is the single struct holding all persisted
settings: `crt_enabled: bool`, `crt_type: u8`, `crt_vignette/intensity/curvature: u8`
(all default 50 via `#[serde(default = ...)]` so old save files without
these fields deserialize cleanly), and `music_volume/sfx_volume/ambient_volume: u8`
(defaults 80/80/60, no `#[serde(default)]` — these were presumably present
since the first version of the struct).

Persistence is compiled per target:

- Native (`#[cfg(not(target_arch = "wasm32"))]`): `Config::config_path()`
  resolves to `<exe_dir>/saves/config.json`; `save()` pretty-prints JSON
  via `serde_json` and writes it (creating the `saves/` dir if needed,
  ignoring I/O errors silently); `load()` returns `Config::default()` if
  the file doesn't exist or fails to parse.
- Web (`#[cfg(target_arch = "wasm32")]`): uses `window().local_storage()`
  under the key `"nmd_config"`, same default-on-failure behavior.

Nothing in `menu/*` calls `config.save()` directly — check the call site
in `app.rs`/`web.rs` if you need to know exactly when settings hit disk
(likely on leaving the settings screen or on process exit); the settings
UI itself only ever mutates the in-memory `Config` that's threaded through
by reference.

### 2.5 Rendering (`menu/draw.rs`)

`draw_menu(terminal, menu, config)` is the single entry point: it clears
the terminal, then dispatches to one of `draw_settings` /
`draw_load_select` / `draw_main_menu` based on `MenuState`'s accessors,
and finally draws a centered footer hint line whose text is chosen by
`menu.is_on_main()` / `is_on_load_select()` (three different hardcoded
hint strings).

Notable specifics:

- `draw_main_menu` draws a decorative outer double-line box
  (`draw_double_box`), a hand-drawn ASCII title (`draw_title`, a fixed
  6-line array of `(text, Color)` centered at `y=4`), then a second inner
  box sized to the dynamic entry count (`box_h = entries.len() + 4`) and
  centered vertically at `h/2 - 1`. The selected entry is drawn with a
  filled row (`fill` then an overlaid `>` glyph and label); everything
  else uses plain `print`.
- The version string `"v0.3.2"` is hardcoded as a literal in
  `draw_main_menu` (`menu/draw.rs:98`) — it is **not** read from
  `Cargo.toml`/`CARGO_PKG_VERSION` or any shared constant, so it will go
  stale unless updated by hand at each release. Cross-check against
  `Cargo.toml`'s version when cutting a release.
- `draw_load_select` renders `save::list_slots()` as fixed-height slot
  boxes (`slot_h = 4`), each either showing `"Slot N - {name}"` +
  `"Floor {floor} | {zone} | Turn {turn}"` for a populated slot, or
  `"Slot N - Empty"` for `None`.
- `draw_settings` draws the outer box, title, a tab bar
  (`draw_tab_bar`, active tab highlighted with `SELECTED_BG`, `│`
  separators between tabs, an `hsep` underline), then an inner content
  box, then dispatches to `draw_graphics_tab` / `draw_controls_tab` /
  `draw_sound_tab`.
- `draw_graphics_tab` / `draw_sound_tab` share a repeated per-row pattern:
  highlight row background if selected, print the label, print a `<`
  hint, print the value (toggle text / cycling label / a `draw_volume_bar`
  filled-block bar), print a `>` hint. The `<`/`>` hint glyphs are drawn
  unconditionally (not hidden at the ends of a range) — e.g. Curvature at
  0% still shows a `<`, which is a minor affordance inconsistency with
  chargen's stat screen (§3.3), where the arrow hint *is* conditionally
  hidden at the boundary.
- Column positions in these tabs are hardcoded offsets from the row's `x`
  (`x + 22`, `x + 24`, `x + 25`, `x + 28`, `x + 31`, ...) tuned by eye per
  row/label length — see §7 for the cross-module pattern this is part of.
- `draw_controls_tab` is a static keybinding reference list
  (`&[(&str, &str)]` pairs) plus a "Controls are not configurable in this
  version" note and a "Gamepad: Not available in this build" stub — there
  is no controller support wired up anywhere in this module.

---

## 3. Character creation (`game/chargen/*`)

### 3.1 Flow overview

`Step` (`chargen/state.rs`) enumerates, in order:

```
Name → Age → Class → Subclass → Talent → Confirm
```

`Step::index()` maps each variant to `0..=5`, used by `chargen/draw.rs`'s
`draw_steps` to render a progress breadcrumb (`✓`/`>`/`·` markers, green
for completed, white+bold for current, dim for upcoming) labeled `"Name
Age Class Spec Talent Done"`.

> **Note:** an earlier version of this flow also had a `Class::Custom`
> option (skip picking a subclass, freely allocate stats from a base of 2
> via an interactive `Step::Stats` screen). Custom character creation was
> removed entirely — `Class` now only has `Warrior`/`Archer`/`Mage`, every
> character goes through the Subclass step, and stats are always the
> subclass's recommended spread (see §3.2). This also means old saves
> containing a `Class::Custom` character will fail to deserialize (no
> schema-version/migration path exists — see
> [`docs/KNOWN_ISSUES.md`](KNOWN_ISSUES.md)).

`ChargenState` (`chargen/state.rs`) holds all cursors and the in-progress
`Character` fields: `name`, `age`, `class_cursor`, `sub_cursor`, `stats`,
`class`, `subclass`, `talent_cursor`, `talent`. `ChargenState::new()`
seeds `age = 18`, `class = Class::Warrior` (a default that's overwritten
as soon as the user reaches the Class step and confirms a choice — it's
never presented as "pre-selected" in a way the user sees, since the Class
step's own cursor starts at 0 = Warrior anyway), and `stats =
Stats::base()` (overwritten again the moment a subclass is chosen).

Each step has its own `handle_*` method invoked from
`handle_event`/`match self.step`. Universal pattern: `W/S` or `Up/Down`
move a cursor (wrapping), `Enter` commits and advances `step`, `Escape`
goes back one step (except `Name`, where `Escape` returns
`ChargenResult::Cancel` to abort character creation entirely back to the
menu).

Per-step specifics:

- **Name**: typed character filter allows alphanumeric, space, `-`, `'`;
  capped at 20 chars; auto-capitalizes the first character as soon as the
  string reaches length 1 (so pasting/fast-typing a lowercase first
  letter still gets capitalized). `Enter` only advances if
  `name.trim().len() >= 2`, and trims the stored name at that point.
- **Age**: `A/Left` and `D/Right` decrement/increment within `16..=24`
  inclusive (hardcoded bounds, no display of why 16/24 specifically).
- **Class**: cycles `Class::ALL = [Warrior, Archer, Mage]`. `Enter`
  always advances straight to `Step::Subclass`.
- **Subclass**: cycles `state.class.subclasses()` (3 options per class).
  `Enter` locks in the subclass's recommended stats (see §3.2) and
  advances to `Step::Talent`.
- **Talent**: cycles `Talent::ALL.len() + 1` options (6 talents + a
  trailing synthetic "None" at index `Talent::ALL.len()`). `Escape` here
  goes back to `Step::Subclass`.
- **Confirm**: `Enter`/`Char('y')` produces `ChargenResult::Done(Character
  { .. })`, cloning/copying all accumulated fields. `Escape`/`Char('n')`
  goes back to `Step::Talent`.

### 3.2 Stat assignment

Stats are always the chosen subclass's recommended spread — there is no
interactive point-allocation step anymore. On `Subclass` step `Enter`
(`chargen/state.rs`, `handle_subclass`):

```rust
self.subclass = Some(sub);
self.stats = Stats::base();
let offsets = sub.recommended_stats();
for i in 0..6 {
    let val = (4i8 + offsets[i]).max(1) as u8;
    self.stats.set(i, val);
}
self.step = Step::Talent;
```

Each subclass defines a fixed `[i8; 6]` offset table in `chargen/data.rs`
(`Subclass::recommended_stats`, e.g. Knight is `[3, 0, -1, -1, 2, 1]` for
`[STR, DEX, INT, PER, CHA, LCK]`). The final stat is `(4 +
offset).max(1)` — i.e. **base 4, plus the per-stat offset, floored at 1**
so a stat can never be pushed to 0 or negative even if a subclass's
offset is as low as -2. The user never sees a "spend points" UI; stats
are presented read-only (`chargen/draw.rs`'s `draw_subclass` previews the
resulting numbers live as the subclass cursor moves, labeled "Resulting
stats:") and are locked in the instant `Enter` is pressed on a subclass.

`Stats::base()` (`chargen/data.rs`) still exists and sets every stat to
2 — it's used only as a transient reset value inside `handle_subclass`
(immediately overwritten by the loop above) and as `ChargenState::new()`'s
initial placeholder before the user ever reaches the Subclass step.

### 3.3 Rendering (`chargen/draw.rs`)

`draw_chargen` clears, draws the outer double box, title, breadcrumb
(`draw_steps`), dispatches to one `draw_*` function per `Step`, then
draws a per-step footer hint (a match on `Step`, one hardcoded string per
step, centered via manual `w.saturating_sub(hint.len())/2` — note this
uses `.len()` (bytes) rather than `.chars().count()`, unlike most other
centering calls in this codebase which use `.chars().count()`; harmless
while all hint strings are ASCII, but inconsistent).

Per-step draw functions are straightforward box+list/box+field renders
using the same selected-row highlight idiom as the menu module (`fill` +
overlaid `>` + `print` for the selected row, plain `print` otherwise).
Two are worth calling out:

- `draw_subclass` live-previews the resulting stats beneath the subclass
  list, recomputing `(4 + offset).max(1)` independently of
  `ChargenState` (this is *display only* — the authoritative computation
  happens in `handle_subclass` on `Enter`; if the two formulas ever drift
  apart, the preview would lie about what gets applied).
- `draw_confirm` renders a read-only summary box (name/age, class/spec,
  full stat table, talent) sized with a hardcoded height of `22` rows
  regardless of content (some content combinations, e.g. no subclass
  line for edge cases, leave trailing blank space rather than resizing).

---

## 4. In-game HUD & overlays (`game/draw.rs`)

This module holds every in-game rendering function except the map/FOV
itself and animation overlay compositing, both of which live in
`app.rs`/`web.rs` (they call into `apply_fov_overlay` here, but the
world-tile and entity glyph blitting loop is in `app.rs`). All functions
here are `pub(crate)` free functions taking `&mut Terminal` plus whatever
state they need — there is no HUD-owning struct; `app.rs`/`web.rs` calls
these directly each frame based on `GameMode`.

### 4.1 Frame chrome — `draw_frame`, `draw_stats_panel`, `draw_log_panel`

- `draw_frame` draws the static double-line-esque border: a manual
  box-drawing loop around the map region (`layout.map_w+1` ×
  `layout.map_h+1`), then two titled boxes via `draw_box_title`: `"
  Status "` around the stats panel column and `" Log "` around the
  message-log row. `GameLayout` (`game/state.rs:536-556`) computes these
  regions from the live grid size: `stats_w = STATS_PANEL_W.min(w/3)`
  (`STATS_PANEL_W = 29`), `log_h = LOG_PANEL_H.min(h/4)` (`LOG_PANEL_H =
  7`), `map_w/map_h` get the remainder (each floored at a minimum of
  10/5). So the HUD reflows with window size, but the two panel sizes are
  capped, not scaled, at larger sizes — extra space beyond the caps goes
  entirely to the map.
- `draw_stats_panel` prints, top to bottom: character name, `"F{floor}
  {zone} | Lv.{level}"`, an hsep, an HP bar (`draw_hbar`, green/darkred
  fill), an XP bar (custom RGB purple), gold, all 6 stat abbreviations
  with values, an hsep, equipped weapon (name colored by
  `WeaponStatus::color()`, `*`-prefixed if `is_specialty(subclass)`,
  followed by a second line with damage/price/durability — see the
  broken/durability formatting note in §7), total defense
  (`inventory.total_defense(subclass)`), an optional bounty-tracker block
  if `bounty_target.is_some()`, another hsep, and a `"[Ctrl+G]
  Controls"` footer hint. Every row position is an explicit `y +=
  1`/`y += 2` accumulator — there's no list/stack layout helper, each
  function re-derives its own vertical rhythm.
- `draw_log_panel` renders the tail of the message log:
  `messages[messages.len().saturating_sub(max_lines)..]`, one line per
  row, colored per-message (`Vec<(String, Color)>` — the color is chosen
  by the caller when the message was pushed, not by this function).
  Long messages are **not wrapped or truncated** here — if a message
  string is wider than the log panel, `terminal.print` will just keep
  writing until it hits the terminal's own right edge (`print` clips at
  `self.width`, per `engine/terminal.rs:102-112`), potentially overprinting
  into the stats panel column since the log panel spans `x=1..grid_w`
  conceptually but nothing here clips to `layout.map_w`.

### 4.2 Controls guide overlay — `draw_controls_guide`

Fixed-size overlay: `w = layout.grid_w.min(56)`, **`h = 36` hardcoded**,
positioned at `bx = (grid_w - w)/2`, `by = 1` (fixed, not centered
vertically). Content is a flat sequence of `terminal.print` calls with a
manually incremented `y` cursor across four sections (Movement, Combat,
Inventory `[I]`, System), each line pairing a `[Key]` in `key_fg` at
column `x` with a description at column `kx = x + 20`.

**Fit against the default grid height:** the app's default terminal size
is `DEFAULT_GRID_W = 90`, `DEFAULT_GRID_H = 36` (`src/app.rs:46-47`).
`draw_controls_guide`'s box spans rows `by..by+h-1` inclusive = rows
`1..=36`, i.e. it needs 37 valid row indices (`0..=36`) to render
without clipping, but a 36-row terminal only has valid indices `0..=35`
— row `36` is out of bounds. `Terminal::set`/`print` bounds-check via
`index()` (`engine/terminal.rs:71-77`) and silently drop out-of-range
writes (no panic), so nothing crashes, but **the box's bottom border row
is silently dropped at the default window size** (the `draw_box` call's
bottom edge falls on row 36). Walking through the actual content
`y`-accumulation in `draw_controls_guide`, the last printed line ("`[ESC
/ G] Close this guide`") lands at `y = 32`, well inside the visible
`0..=35` range — so in practice no *readable content* is clipped at the
default size, only the decorative bottom border line and 3 rows of
otherwise-blank fill beneath the last line. This becomes a real content
clip (readable lines cut off) only if the window/grid is resized shorter
than 36 rows, or if more sections are ever added to this function without
also raising `h` or shrinking the section list — there is no scroll
fallback here the way there is for item lists (§4.3), so anyone adding a
new keybind section should recount the cumulative `y` against `by + h -
2` by hand.

### 4.3 Item-list overlays and the scroll-math duplication

`draw_scrolled_rows` (`game/draw.rs:346-397`) is a generic helper meant to
render a scrollable list inside a fixed-height box:

```rust
fn draw_scrolled_rows<F>(
    terminal: &mut Terminal, bx: u32, by: u32, h: u32, y: &mut u32,
    total: usize, selected: usize, bg: Color, mut draw_row: F,
)
where F: FnMut(&mut Terminal, u32, usize, bool)
```

It computes a `visible` row budget from the remaining space between `*y`
and `by + h - 2`, derives a `scroll` offset from `selected` (with a
correction pass so that when an "above" indicator line is inserted, the
budget shrinks by one more than naively expected, keeping the selected
row from being pushed past the last visible slot by the indicator lines
themselves), optionally prints a `"(... N above)"` line, then iterates
rows from `scroll..total`, printing a `"(... N below)"` line and breaking
early if the current row would be the last visible one and rows remain.

This helper is actually used by `draw_chest_box`, `draw_chest_store_box`,
and (for the Blacksmith/Seamstress "services" sub-list) inside
`draw_npc_shop_box`.

**However, `draw_inventory_screen`'s backpack list (`game/draw.rs:399-506`,
specifically lines 458-502) and the standalone `draw_backpack_list`
helper (`game/draw.rs:748-792`, used by the Merchant/Blacksmith/Seamstress
shop screens for the "sell/inventory" tab) each re-implement the exact
same scroll math by hand** — `visible`, `naive_scroll`, the `scroll`
correction formula, the `"(... N above/below)"` messages, the
`is_last_row` break condition — instead of calling `draw_scrolled_rows`.
The row-drawing bodies differ (inventory screen needs weapon/armor/
consumable-specific formatting; the shop backpack list needs a sell-price
suffix), but that's exactly what `draw_scrolled_rows`'s `draw_row`
closure parameter exists to accommodate — both call sites could be
rewritten to use it with a custom closure, the way `draw_chest_box`
already does for item lines. As it stands there are **three** independent
copies of this scroll-window algorithm in this file. This is a
duplication/maintenance risk flagged explicitly: any future bugfix to the
scrolling behavior (off-by-one in the "above/below" indicator accounting,
different visible-row budget, etc.) has to be found and applied in three
places, and it would be easy to fix `draw_scrolled_rows` while missing
that `draw_inventory_screen` and `draw_backpack_list` need the identical
fix applied by hand.

### 4.4 Dialogue, chest, and shop overlays

- `draw_dialogue_box` — fixed 50×7 centered box, `print_wrap` for the
  current dialogue line (`data.dialogue[data.dialogue_idx]`), fixed
  footer hint.
- `draw_chest_box` / `draw_chest_store_box` — near-identical 45-wide,
  16-tall centered boxes (yellow border for chest/take, cyan for
  store/deposit), both driven through `draw_scrolled_rows` +
  `draw_item_line` (a shared per-row weapon/generic-item formatter used
  by both).
- `draw_npc_shop_box` — the most complex overlay: header shows NPC name
  and gold; a `[TAB] {tab0} | {tab1}` row whose labels depend on
  `NpcProfession` (Blacksmith/Seamstress → "Services"/"Inventory",
  Merchant → "Buy"/"Sell", Hunter → "Bounties" only, no second tab UI
  drawn even though `tab1_label` still computes a default "Inventory"
  string that's simply unused for Hunter). Body content is a `match` over
  `NpcProfession` with per-profession sub-layouts: Blacksmith/Seamstress
  list repair-all + per-item upgrade rows (Seamstress additionally offers
  a flat-cost "Backpack +5 slots" row) via `draw_scrolled_rows`; Merchant
  shows two fixed "Buy random weapon/armor" rows with no list at all;
  Hunter shows a single "Request bounty" row. The tab-1 view for all
  shopkeeper types (except Hunter, which has none) is
  `draw_backpack_list` — the by-hand-duplicated scroller from §4.3.

### 4.5 Full-screen overlays — inventory, death, quit/save confirmation, character sheet

- `draw_inventory_screen` — up to 60×30 centered box; "Equipped:" section
  (main-hand weapon + 4 armor slots by fixed `slot_names = ["Head",
  "Body", "Legs", "Feet"]`), an hsep, then "Backpack (N/cap):" with the
  hand-rolled scroller from §4.3. Each backpack row's formatting branches
  on `item.weapon`/`item.armor`/`item.consumable` presence to choose
  color and suffix — this is the "item-kind formatting fan-out" mentioned
  in §7, repeated with small variations across this function,
  `draw_item_line`, `draw_backpack_list`, and `draw_stats_panel`'s
  equipped-weapon block.
- `draw_death_overlay` — fixed 40×10 centered box, "YOU HAVE PERISHED",
  name/floor-zone/turns-survived, and the hard warning "All saves
  erased." (confirms permadeath-on-death is enforced elsewhere, but this
  is where the player is told about it).
- `draw_confirm_quit_overlay` — 3-option list (`Save & Quit` / `Quit
  without saving` / `Cancel`) with the same selected-row-fill idiom used
  everywhere else in this codebase.
- `draw_save_select_overlay` — save-slot picker for manual saves
  (distinct from the menu's load-slot picker in §2.5, but visually and
  structurally near-identical — another candidate for a shared "slot
  list" widget if one were ever extracted).
- `draw_character_sheet` — the largest single overlay (54×30 box):
  name/age, class/spec, then a two-column block (`Stats` on the left at
  `x`, `Status` on the right at `x+28`) where the right column
  opportunistically reuses the same 6-row loop that prints stat rows to
  also print HP/Level/XP/Gold/Floor/Zone on rows 0-5 respectively (a
  `match i { 0 => .., 1 => .., ... }` inside the stat loop — a slightly
  unusual coupling of two unrelated pieces of data to the same loop
  index, purely to save vertical space), then Talent, then an "Equipment"
  section duplicating the main-hand/armor-slot rendering also found in
  `draw_stats_panel` and `draw_inventory_screen` (again, the
  broken/durability formatting pattern — see §7).

---

## 5. Animation system (`game/animation.rs`)

### 5.1 Data model

`AnimEffect` is an enum of 9 variants, each carrying its own `frame: u8`
counter and payload:

| Variant | Payload | `duration()` (frames) |
|---|---|---|
| `DamageNumber` | x, y, amount, color | 8 |
| `HealNumber` | x, y, amount | 8 |
| `ParticleBurst` | `Vec<Particle>` | 10 |
| `ScreenShake` | intensity | 6 |
| `CellFlash` | x, y, ch, color | 3 |
| `MeleeSlash` | x, y | 4 |
| `SpellImpact` | x, y, color | 6 |
| `BossEntrance` | name | 20 |
| `ZoneTransition` | name | 15 |

`Particle { x, y, vx, vy, ch, color, life }` uses `f32` positions/
velocities so particle bursts can move sub-cell-per-frame; they're
rounded to integer cell coordinates only at render time
(`p.x.round() as i32`).

`tick(&mut self) -> bool` advances one frame and returns whether the
effect is finished (`frame >= duration()`). For `ParticleBurst`
specifically, `frame_mut()` (which every variant routes through to get at
its `frame` field) has a side effect: it also steps every particle's
position (`p.x += p.vx`, `p.y += p.vy`), applies a constant gravity
(`p.vy += 0.05`), and decrements `life` — i.e. particle physics simulation
is piggy-backed onto the "get a mutable reference to the frame counter"
accessor, which is a slightly surprising place to hide it if you're
scanning for where particle motion happens.

### 5.2 Queue (`AnimationQueue`)

`AnimationQueue { effects: Vec<AnimEffect>, shake_offset: (i32, i32) }`:

- `push(effect)` — enqueue.
- `is_playing()` — `!effects.is_empty()`; callers (`app.rs:328`,
  `web.rs:213`) use this to gate whether to keep calling `tick()` every
  frame (animations only advance while at least one is queued).
- `tick()` — recomputes `shake_offset` from scratch each call by scanning
  all active `ScreenShake` effects and summing a per-effect magnitude
  that decays linearly over its 6-frame duration and alternates sign each
  frame (`if frame % 2 == 0 { += mag } else { -= mag }`), giving a jitter
  rather than a monotonic offset; multiple simultaneous shakes sum
  additively. Then `effects.retain_mut(|e| !e.tick())` advances and prunes
  everything in one pass.
- `render_cells() -> Vec<(i32, i32, char, Color)>` — per-effect,
  per-frame cell contributions for the ones that render as world-space
  glyphs: `DamageNumber`/`HealNumber` (digits floating upward via
  `offset_y = -frame/2`, fading via `color.darken()` past the halfway
  point), `ParticleBurst` (one cell per live particle), `CellFlash` (only
  while `frame < 3`), `MeleeSlash` (cycles `['/','-','\\','|']` by
  `frame % 4`), `SpellImpact` (an expanding ring of `*+oO.` glyphs keyed
  by a small hardcoded offset table per radius 0-3+). `BossEntrance` and
  `ZoneTransition` also emit cells here — see §5.3, this is the crux of
  the sentinel-coordinate mechanism.
- `centered_texts() -> Vec<(String, i32, Color)>` — a *separate* API,
  independent of `render_cells()`, that returns full text lines plus a
  vertical offset and color, specifically for `BossEntrance` (the boss
  name, color-phased dark-red → red → dark-yellow across the 20-frame
  duration while `frame < 15`, plus a second line "A powerful presence
  awaits..." shown only for frames 5..12) and `ZoneTransition` (the zone
  name, dark-yellow → dark-gray while `frame < 10`).

### 5.3 The sentinel-coordinate convention — and a real mismatch to know about

`render_cells()`'s `BossEntrance` and `ZoneTransition` arms push cells at
deliberately out-of-map coordinates as a "this isn't a normal world cell,
handle me specially (or not at all) externally" signal:

```rust
AnimEffect::BossEntrance { name, frame } => {
    if *frame < 15 {
        let text = format!("  {}  ", name);
        let c = ...;
        cells.push((-999, -999, '!', c)); // marker
        for (i, ch) in text.chars().enumerate() {
            cells.push((-100 + i as i32, -1, ch, c));
        }
    }
}
AnimEffect::ZoneTransition { name, frame } => {
    if *frame < 10 {
        let c = ...;
        for (i, ch) in name.chars().enumerate() {
            cells.push((-100 + i as i32, -2, ch, c));
        }
    }
}
```

So there are two distinct sentinel shapes emitted: a single fixed marker
cell at exactly `(-999, -999)` (only for `BossEntrance`), and a run of
per-character cells at `x = -100 + i`, `y = -1` (BossEntrance text) or
`y = -2` (ZoneTransition text), where `i` is the character's index in the
string.

**The consumer**, `app.rs:1240-1245` (native loop; `web.rs` has an
analogous loop):

```rust
for (wx, wy, ch, color) in gs.animations.render_cells() {
    if wx < -50 { continue; }
    if let Some((sx, sy)) = viewport.world_to_screen(wx, wy) {
        terminal.set(sx, sy, Glyph::styled(ch, color, Color::Black, STYLE_BOLD));
    }
}
```

The intended contract is: any cell with `wx < -50` is a sentinel and must
be skipped here rather than converted through `viewport.world_to_screen`
and blitted as if it were a real map-relative coordinate. For ordinary
boss/zone names this holds — `(-999, -999)` is obviously `< -50`, and for
the text run, `x = -100 + i` is `< -50` as long as `i < 50`, i.e. as long
as the rendered string (`"  {name}  "`, 4 characters of padding plus the
name) is under 50 characters, which covers every boss/zone name currently
in the game by a wide margin.

**But the cutoff and the sentinel ranges are not actually the same
range, and that gap is real, not just theoretical:** the threshold
`-50` was seemingly chosen as "safely below any real map/viewport
coordinate," not derived from the sentinel values `-999`/`-100`. If a
future boss or zone name pushes the padded text past 50 characters (`i >=
50`), those characters' `x = -100 + i` would be `>= -50` and would **not**
be skipped by this filter — they'd instead be passed into
`viewport.world_to_screen(wx, wy)` as if they were real world
coordinates, where they'd most likely resolve to `None` (off the visible
viewport) and simply not render, but *could* coincidentally map onto a
visible cell for some viewport scroll positions, corrupting a random map
tile with a stray character for one frame. Conversely, the actual text
these markers are meant to represent is **not** rendered through this
path at all in the current code — `centered_texts()` (§5.2) is what
`app.rs:1247-1253` actually uses to draw the boss/zone banner text
on-screen (via `terminal.print` at a screen-centered position, entirely
independent of `render_cells()`/`world_to_screen`). That means:

- The `(-999, -999, '!', c)` marker cell and the `-100+i` text cells
  emitted by `render_cells()` for `BossEntrance`/`ZoneTransition` are, in
  the current wiring, **pure dead weight** — they're computed every
  frame an entrance/transition animation is active, immediately filtered
  out by the `wx < -50` check, and never displayed. The actual on-screen
  banner comes exclusively from `centered_texts()`.
- Because that filtering is coincidental (a wide-margin numeric
  threshold) rather than an explicit `match` on the effect variant, there
  is no compiler-enforced link between "`render_cells()` must never leak
  a BossEntrance/ZoneTransition cell onto the map" and "the sentinel
  constants are `-999`/`-100`." If either the `-100` base or the `-50`
  cutoff is changed independently in a refactor — or if a long name pushes
  `i` past 50 — the invariant silently breaks in the direction of
  rendering garbage onto the map rather than failing loudly.
- If you're touching this system: the cleanest fix is either to stop
  emitting the now-unused sentinel cells from `render_cells()` for these
  two variants (since `centered_texts()` already fully replaces their
  visual purpose), or, if some other consumer is ever added that *does*
  want the raw marker cells, to gate the skip in that consumer on the
  effect kind rather than a coordinate threshold.

### 5.4 Convenience constructors

The bottom of the file exposes plain functions used throughout the
gameplay code (`combat.rs`, `consumable.rs`, `ai.rs`, `action.rs`,
`state.rs`) to build effects without spelling out the enum literal:
`damage_number`, `crit_damage_number` (same shape, yellow instead of
red), `heal_number`, `melee_slash`, `spell_impact`, `death_burst` (12
particles, randomized angle/speed/char/life via the game's own `Rng`),
`hit_spark` (5 particles, smaller/shorter-lived), `screen_shake`,
`boss_entrance`, `zone_transition`, `cell_flash`. These are the only
supported way effects get queued — nothing outside this file constructs
an `AnimEffect` variant directly.

---

## 6. Discord Rich Presence (`game/discord.rs`)

`GameDiscord` wraps `discord_rich_presence::DiscordIpcClient` behind a
struct that's a documented **silent no-op if Discord isn't running**:
`try_connect()` swallows a failed `connect()` into `client: None`, and
every subsequent call is a no-op whenever `client` is `None`. On
`wasm32`, the entire type is replaced by a zero-field stub with the same
method signatures, all bodies empty — Discord presence simply doesn't
exist in the web build.

State reported, and exactly when (native build; `web.rs` calls the same
three methods at the same conceptual points):

- **Main menu** — `set_menu()` sets details `"No More Dungeons"` / state
  `"In the Main Menu"`. Called once right after `GameDiscord::new()`
  (`app.rs:94`) and again at the top of every iteration of the outer
  `while window.is_running()` loop (`app.rs:102`), i.e. every time control
  returns to the menu after a game ends or is exited.
- **In-game** — `set_in_game(zone, depth, level, hp, max_hp)` sets details
  `"{zone} — Floor {depth}"` / state `"Level {level} · HP: {hp}/{max_hp}"`.
  Called at two points only: once when `run_game` starts
  (`app.rs:318`, whether starting fresh or resuming a load) and once every
  time the player descends to a new floor (`game/action.rs:83`, the
  floor-generation routine). **`level` is passed as the literal `1` at
  both call sites** — it is never wired to the character's actual level,
  so the Discord status always reads "Level 1" regardless of how far the
  character has actually progressed. HP/max_hp are correspondingly only
  as fresh as the last floor transition — they do not update on every
  point of damage/healing during a floor, only at floor-descend and
  session-start.
- **Game over** — `set_game_over(depth)` sets details `"Game Over"` /
  state `"Reached Floor {depth}"`. Called from every code path in
  `app.rs` that ends a run on player death (there are 8 call sites at
  lines 561, 690, 703, 716, 908, 969, 1009, 1041 — one per distinct
  death-triggering branch in the input/update loop, rather than a single
  centralized "on death" hook).
- `close()` clears the activity and closes the IPC connection; called
  once at process exit (`app.rs:128`, after the outer menu loop breaks on
  `MenuResult::Quit`).

`update()` (the shared internal setter) de-duplicates via a
`LastPresence { details, state }` equality check — if the new
details/state pair equals what was last sent, it's a no-op, avoiding
redundant IPC calls when, e.g., the menu is re-entered without the text
changing. If `set_activity` fails (e.g. Discord was closed mid-session),
it attempts one `reconnect()` + retry before giving up silently for that
call; a subsequent call with the same content, though, would never retry
the reconnect because of the dedup check above — recovery only happens
the *next* time the presence text actually changes.

---

## 7. Gotchas

Cross-cutting issues worth knowing before touching any of these three
draw modules:

- **No shared row/list/panel widget anywhere.** Every overlay in
  `menu/draw.rs`, `chargen/draw.rs`, and `game/draw.rs` independently
  re-derives box position (`bx = (container_w - w) / 2`, etc.), its own
  running `y` cursor incremented by hand, and its own selected-row
  highlight (`fill` the row, overlay a `>` `Glyph::styled(..., STYLE_BOLD)`,
  then `print` the label). There's no `Row`/`List` abstraction, so every
  new screen re-derives this idiom from scratch, and every existing screen
  has to be edited individually if the idiom ever needs to change (e.g. a
  different selection indicator).
- **Hardcoded per-row column offsets, tuned by eye, scattered across all
  three draw modules with no named constants.** Examples: `menu/draw.rs`'s
  graphics tab uses `x + 22`, `x + 24`, `x + 25`, `x + 28`, `x + 31` for
  different rows' value columns depending on each row's label width and
  value format; `chargen/draw.rs`'s stats screen uses `box_x + 22`
  (value) and a follow-on `bar_x = val_x + 7`; `game/draw.rs`'s character
  sheet uses `x + 22` (stat values) and `rx = x + 28` (the second
  "Status" column). None of these numbers are named constants or
  computed from label lengths — they're literal magic numbers per call
  site, so a label rename that changes length (e.g. localizing
  "Intensity" to a longer word) can silently misalign a value column
  without any compiler warning.
- **The "broken/durability" formatting fan-out is duplicated at least
  four times with slightly different wording each time.** The pattern
  "if the weapon/armor `is_broken()`, print a red `" [BROKEN]"` suffix;
  otherwise print `" ({current}/{max})"` with a status/durability color"
  appears independently in: `draw_stats_panel`'s weapon block
  (`game/draw.rs:132-141`), `draw_item_line` (`game/draw.rs:325-344`),
  `draw_inventory_screen`'s equipped section (both main-hand and each
  armor slot, `game/draw.rs:414-447`) *and again* inside its backpack
  loop (`game/draw.rs:479-492`), and `draw_character_sheet`'s equipment
  section (`game/draw.rs:893-928`, essentially a copy of
  `draw_inventory_screen`'s equipped-section code). Each copy computes
  the broken/durability string slightly differently (some inline
  `format!`, some via a `dur_info` intermediate variable; the exact
  color chosen for a broken vs. intact item is re-picked independently
  each time rather than being a shared helper) — a change to how
  durability should display (e.g. showing a percentage instead of
  raw/max) requires hunting down and editing every one of these sites.
- **The scroll-window algorithm is triplicated** — see §4.3 in detail:
  `draw_scrolled_rows` exists as the "correct" generic helper but
  `draw_inventory_screen` and `draw_backpack_list` each reimplement the
  identical `visible`/`naive_scroll`/`scroll`-correction/`"(... N
  above/below)"` logic by hand instead of calling it. Any scroll-related
  bugfix needs to be applied in three places or the two hand-rolled
  copies will drift from the canonical helper.
- **`draw_controls_guide`'s fixed `h = 36` sits exactly at the edge of
  the default 36-row grid** (§4.2) — currently harmless because the
  actual content only reaches row 32, but there is no assertion or
  scroll fallback protecting against a future edit that adds more lines;
  a naive addition of ~4-5 more lines of keybindings would start clipping
  real content rather than just the decorative border, and it would clip
  silently (no panic, no visible error) rather than obviously.
- **Discord presence's `level` field is hardcoded to `1` at both call
  sites** (`app.rs:318`, `game/action.rs:83`) — see §6. Anyone wiring up
  "show my character's actual level in Discord" should look here first;
  it's not a missing feature so much as a parameter that was never
  connected to `character`/`gs.level`.
- **Menu main-entry dispatch is string-keyed.** `MenuState::handle_main`'s
  `Enter` branch matches on the literal label strings produced by
  `build_main_entries()` (`"Continue"`, `"New Game"`, `"Settings"`,
  `"Quit"`) rather than on a parallel enum — renaming a label constant
  without updating the match (or vice versa) compiles cleanly and fails
  only at runtime (the entry becomes unselectable/no-ops on Enter).
- **Settings' `Enter`-to-mute/restore uses hardcoded restore values**
  (`80`/`80`/`60` for Music/SFX/Ambient in `settings.rs:200-209`) that
  happen to match `Config::default()` today but are not sourced from it
  — if the defaults ever change, these three literals need a matching
  manual update or muting-then-unmuting will restore the *old* default,
  not the current one.
- **The version string shown on the main menu (`"v0.3.2"`,
  `menu/draw.rs:98`) is a hand-maintained literal**, disconnected from
  `Cargo.toml`. It needs to be bumped by hand alongside version
  bumps elsewhere, and nothing will catch a missed update.
