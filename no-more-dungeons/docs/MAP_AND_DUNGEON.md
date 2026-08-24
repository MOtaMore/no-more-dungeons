# Maps & Dungeon Generation

## 1. Purpose & scope

This document describes how map data is represented and how dungeon floors are
generated in the current source tree, based on a direct reading of:

- `src/game/map/tile.rs`
- `src/game/map/definition.rs`
- `src/game/map/loader.rs`
- `src/game/map/procgen.rs`
- `src/game/map/mod.rs`
- `src/game/dungeon.rs`

It deliberately ignores `MAP_FORMAT.md` and the sibling `legacy/` directory as
sources of truth. `MAP_FORMAT.md` exists at the repository root and documents a
hand-authored PNG/JSON map format — the format is real (it matches
`definition.rs`/`loader.rs` below), but as explained in this section, nothing
in the running game currently loads a map that way. Treat `MAP_FORMAT.md` as a
design note for a subsystem that is present but disconnected, not as a
description of how floors actually get built when you play the game.

### The most important fact before you touch any map code

**There are two separate, non-interoperating map systems in this codebase.**

1. **`src/game/map/*`** (`procgen.rs`, `loader.rs`, `definition.rs`, plus the
   shared `tile.rs`) — a hand-authored PNG/JSON map pipeline. It defines its
   own `MapDefinition`/`TileDef` model with `Interaction` and `material`
   fields intended for NPCs, doors, signs, and triggers, and a PNG-palette
   loader (`load_map`) plus a small BSP-ish standalone generator
   (`generate_procedural`). All of it is `pub` and re-exported from
   `src/game/map/mod.rs`.

2. **`src/game/dungeon.rs`** — a from-scratch, zone-aware BSP-lite room
   generator (`generate_floor` → `generate_dungeon`/`generate_boss_arena` →
   `try_generate`). This is what the live game calls **every single time** a
   floor is created or the player descends stairs.

These two systems share only the `GameMap`/`Tile`/`TileKind` types from
`tile.rs`. They do not call into each other anywhere.

**Verification of the dead-code claim.** A repo-wide search (excluding
`legacy/`) for the public entry points of system 1 —
`generate_procedural`, `load_map`, `find_map_definitions`, and
`MapDefinition` — turns up matches only inside `src/game/map/` itself
(their own definitions, `mod.rs`'s re-exports, and `loader.rs` using
`MapDefinition::from_json`). No file under `src/game/` outside the `map`
module — not `state.rs`, not `action.rs`, not `app.rs`, not `web.rs`, not
`spawn.rs` — references any of these four names. The subsystem is compiled
(it's not behind a disabled feature flag, aside from `loader.rs` being
excluded on `wasm32`, see §5) and publicly exported, but nothing calls it.
It is dead code as of this reading, consistent with the last audit.

**Verification of the "interaction/material are unread" claim.** `Tile`
(`tile.rs:81-92`) carries `material: Option<String>` and
`interaction: Option<Interaction>`. Searching for `.interaction` and
`.material` usages on tiles across `src/` shows they are only ever *written*
— in `loader.rs::tile_from_def` (`loader.rs:154,157`) when building a `Tile`
from a `TileDef`, and set to `None` by every `Tile` constructor in `tile.rs`
(`Tile::new`, `Tile::styled`, and the static `VOID` tile in
`GameMap::get`). No file reads `tile.interaction` or `tile.material` to
drive gameplay logic anywhere in `src/`. All the `.material` hits elsewhere
in the codebase (`armor.rs`, `item.rs`, `npc.rs`, `consumable.rs`, `ai.rs`,
`state.rs`) belong to an unrelated `Material` enum on weapons/armor — not to
`Tile::material`. The claim holds exactly as stated: these two `Tile` fields
are populated by the dormant loader but never consulted by gameplay code.
Special-purpose tiles that *do* affect gameplay (NPC profession stations,
stairs) are instead recognized live by matching on `TileKind` directly — see
§3's discussion of `spawn.rs` and `action.rs::descend_stairs` — never via
`Tile.interaction`.

Sections 2–3 below describe the live system in the depth you need to safely
modify it. Section 4 describes the dormant pipeline as a reference for anyone
deciding whether to resume or delete it. Section 5 lists sharp edges in both.

---

## 2. The tile model (`tile.rs`)

Both systems share this module, so changes here affect the dead pipeline too.

### `TileKind`

An enum of 16 terrain/feature variants (`tile.rs:8-41`):

`Wall`, `Floor`, `Door`, `Water`, `ShallowWater`, `Grass`, `Bone`, `Gravel`,
`Moss`, `StairsDown`, `StairsUp`, `Anvil`, `ShopCounter`, `Loom`,
`HunterPost`, `Void`.

`Bone`/`Gravel`/`Moss` are per-zone floor decorations (Necropolis, Mines,
Mines respectively — see §3). `Anvil`/`ShopCounter`/`Loom`/`HunterPost` mark
where a profession NPC (Blacksmith/Merchant/Seamstress/Hunter) stands.

`TileKind::from_str(s: &str) -> Self` (`tile.rs:45-65`) maps the JSON-facing
snake_case strings (`"wall"`, `"floor"`, `"shallow_water"`, `"stairs_down"`,
`"hunter_post"`, etc.) to variants. **Any unrecognized string — including
typos — silently falls through to `TileKind::Void`** (`tile.rs:63`,
`_ => TileKind::Void`). There is no error path. This function is currently
only called from the dormant loader (`loader.rs:146`); see §5 for why that
matters if the pipeline is ever revived.

Two inherent methods classify a bare `TileKind` (`tile.rs:68-75`):

```rust
pub fn is_solid(&self) -> bool {
    matches!(self, TileKind::Wall | TileKind::Void)
}
pub fn is_opaque(&self) -> bool {
    matches!(self, TileKind::Wall | TileKind::Void)
}
```

Both currently have identical bodies — only `Wall` and `Void` are solid/
opaque by kind; everything else (including `Door` and deep `Water`, despite
the doc comments on those variants suggesting otherwise) is passable and
see-through unless a per-tile override says so. `TileKind::is_solid` is
called directly in one place outside `tile.rs` itself: the dormant
`procgen.rs` corridor-carving code (`procgen.rs:72,82`). Nothing in the live
`dungeon.rs` path calls `TileKind::is_solid`/`is_opaque` directly — it goes
through `Tile`'s methods instead (next).

### `Tile`

```rust
pub struct Tile {
    pub kind: TileKind,
    pub glyph: Glyph,
    pub material: Option<String>,
    pub solid: Option<bool>,
    pub opaque: Option<bool>,
    pub interaction: Option<Interaction>,
}
```
(`tile.rs:81-92`)

`solid`/`opaque` are *overrides*; when `None` they're inferred:

```rust
pub fn is_solid(&self) -> bool {
    self.solid.unwrap_or_else(|| self.kind.is_solid())
}
pub fn is_opaque(&self) -> bool {
    self.opaque.unwrap_or_else(|| self.is_solid())
}
```
(`tile.rs:118-125`)

Note the fallback chain: `Tile::is_opaque` falls back to the tile's already
-resolved `is_solid()` (which may itself be an explicit override), **not**
to `TileKind::is_opaque()`. In practice, because both `TileKind` methods
have identical bodies today, this distinction is invisible — but if someone
later gives `TileKind::is_opaque` different logic from `is_solid` (e.g. to
make deep water opaque without being solid), it would silently have no
effect on `Tile`s that don't set an explicit `solid`/`opaque` override,
because `Tile::is_opaque` never consults `TileKind::is_opaque` at all.

All 16 `TileKind` variants have a matching constructor (`Tile::wall()`,
`Tile::floor()`, …, `Tile::void()`, `tile.rs:127-189`) that bakes in a
default glyph/color and leaves `material`/`solid`/`opaque`/`interaction` as
`None`. These constructors are what both `dungeon.rs` and `procgen.rs` use
to build tiles — neither live generator ever sets `material` or
`interaction`; only `loader.rs::tile_from_def` does.

### `GameMap`

This is the live grid struct (not a "Map"/"Level" type — it's literally
named `GameMap`, `tile.rs:194-207`):

```rust
pub struct GameMap {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub tiles: Vec<Tile>,
    pub spawn: Option<(u32, u32)>,
    #[serde(skip)]
    pub visible: Vec<bool>,
    pub explored: Vec<bool>,
}
```

- `tiles` is a flat row-major `Vec<Tile>` of length `width * height`, indexed
  as `y * width + x`.
- `visible` is per-turn FOV state, marked `#[serde(skip)]` — it is not
  persisted in save files and is expected to be recomputed after load.
- `explored` **is** serialized — "has this tile ever been seen" persists
  across saves (fog-of-war memory), matching `GameMap::reveal_all()` being
  used for the Magic Map scroll effect.

`GameMap::new(width, height)` (`tile.rs:210-221`) allocates `n = (width *
height) as usize` and fills `tiles`/`visible`/`explored` with `n` elements
(`vec![Tile::wall(); n]`, i.e. the whole map starts as solid wall — callers
carve floors out of it). **The multiplication `width * height` happens in
`u32` arithmetic before the cast to `usize`** — see §5 for why that's a risk
in principle even though it's not exercised today.

Key accessors:
- `get(x, y) -> &Tile` / `set(x, y, tile)` (`tile.rs:223-244`) — bounds
  checked; `get` on an out-of-bounds coordinate returns a static `Void` tile
  rather than panicking.
- `is_walkable(x: i32, y: i32) -> bool` (`tile.rs:252-257`) — bounds check
  plus `!tile.is_solid()`.
- `is_transparent(x, y)` (`tile.rs:262-267`) — bounds check plus
  `!tile.is_opaque()`; used by FOV.
- `to_glyphs()` (`tile.rs:247-249`) flattens the map to a `Vec<Glyph>` for
  the renderer — rendering works purely off glyphs baked into each `Tile`,
  not off `TileKind` (a grep of `draw.rs` for `TileKind` finds no hits at
  all). This means recoloring/redrawing a tile kind means changing the
  constructor in `tile.rs`, not touching the renderer.

### FOV

`GameMap::compute_fov(ox, oy, radius)` (`tile.rs:306-312`) implements
recursive shadowcasting across the 8 octants (`transform_octant`,
`cast_light`, `tile.rs:314-375`) — standard roguelike symmetric-shadowcasting,
not the topic of this document beyond noting it operates on `is_transparent`
(hence on `Tile.opaque`/`solid` overrides, which are always `None` for
tiles produced by the live generator, so in practice FOV blocking today is
just `kind == Wall`).

### Duplication against `TileDef` (`definition.rs`)

The dormant pipeline's `TileDef` (§4) re-implements the exact same
solid/opaque inference logic independently:

```rust
// definition.rs:200-210
pub fn is_solid(&self) -> bool {
    self.solid.unwrap_or_else(|| {
        matches!(self.kind.as_str(), "wall" | "void")
    })
}
pub fn is_opaque(&self) -> bool {
    self.opaque.unwrap_or_else(|| self.is_solid())
}
```

This is a straight duplicate of `TileKind`/`Tile`'s logic, just keyed on a
raw JSON `kind: String` instead of the `TileKind` enum. `loader.rs` never
actually calls `TileDef::is_solid`/`is_opaque` — `tile_from_def` (see §4)
copies `td.solid`/`td.opaque` straight into the resulting `Tile` and lets
`Tile::is_solid`/`is_opaque` do the resolution at query time. So `TileDef`'s
copies of this logic are currently unreachable, doubly-dead code inside an
already-dead module — but if you ever consolidate the two systems, this is
the logic that would need de-duplicating first.

---

## 3. Live dungeon generation (`dungeon.rs`)

### Entry points and callers

`generate_floor(floor: u32, rng: &mut Rng) -> DungeonResult` (`dungeon.rs:
134-143`) is the single entry point. It is called from exactly two places:

- `GameState::new` in `src/game/state.rs:188`, when starting a new game
  (floor 1).
- `descend_stairs` in `src/game/action.rs:58`, every time the player takes
  the stairs down (`gs.floor += 1` then `dungeon::generate_floor(gs.floor,
  &mut gs.rng)`).

Both callers take the returned `DungeonResult { map, rooms, player_pos }`,
install `map` as `gs.game_map`, `rooms` as `gs.dungeon_rooms`, move the player
to `player_pos`, explicitly re-stamp that tile as `Tile::floor()` (in case a
decoration pass put something else there), and pass `rooms`/`game_map` into
`spawn::spawn_floor_entities` (`src/game/spawn.rs`) to populate monsters,
profession NPCs, and chests for the new floor.

`Rng` here is `crate::game::rng::Rng` (`src/game/rng.rs`) — a small xorshift64
generator with `range(min, max)` **inclusive** on both ends (`rng.rs:44-51`),
`choose`, and `shuffle`. It is *not* the same RNG type as the dormant
pipeline's `SimpleRng` in `procgen.rs` (see §4) — the two map systems don't
even share their randomness source, reinforcing how separate they are. The
live `Rng` is part of `GameState` and persists/reseeds across the whole
run (used for combat, loot, etc., not just maps).

### Zone system

```rust
pub enum DungeonZone { Sewer, Mines, Necropolis }
```
(`dungeon.rs:22-26`)

`DungeonZone::from_floor(floor)` (`dungeon.rs:30-36`):

| Floors | Zone | Notes |
|---|---|---|
| 1–5 | Sewer ("The Royal Sewer") | |
| 6 | Sewer | boss floor (Rat King) |
| 7–13 | Mines ("The Putrid Mines") | |
| 14 | Mines | boss floor (Hobgoblin King) |
| 15–23 | Necropolis ("The Necro Limbo") | |
| 24+ | Necropolis | floor 24 is boss floor (The Cursed Necromancer); 24 is also where `action.rs::descend_stairs` refuses to go further ("You have conquered the dungeon!") |

`DungeonZone::is_boss_floor(floor)` (`dungeon.rs:39-41`) is
`matches!(floor, 6 | 14 | 24)` — hardcoded, not derived from the zone
boundaries above (they happen to line up, but nothing enforces that
algebraically if the ranges are ever edited without also editing this list).

`DungeonZone::name()` (`dungeon.rs:44-50`) supplies the display string used
in the "Floor N — Zone Name" message and Discord presence
(`app.rs`/`web.rs`/`state.rs`/`save.rs` all call `DungeonZone::from_floor`
for UI/status purposes).

`random_monster_for_zone`/`random_monster_for_floor` in `entity.rs` also key
off `DungeonZone` to pick per-zone, per-depth monster tables — outside the
scope of this doc but worth knowing the zone enum fans out beyond just map
generation.

### `DungeonParams` — per-zone tuning knobs

```rust
pub struct DungeonParams {
    pub map_width: u32,
    pub map_height: u32,
    pub max_rooms: usize,
    pub room_min_size: u32,
    pub room_max_size: u32,
}
```
(`dungeon.rs:86-92`), constructed by `DungeonParams::for_zone` (`dungeon.rs:
94-119`):

| Zone | map_width | map_height | max_rooms | room_min_size | room_max_size |
|---|---|---|---|---|---|
| Sewer | 120 | 60 | 35 | 3 | 8 |
| Mines | 120 | 60 | 25 | 4 | 12 |
| Necropolis | 120 | 60 | 22 | 5 | 14 |

`map_width`/`map_height` are identical (120×60) across all three zones today
— only room count and room size range vary. This uniformity is exactly what
makes the arithmetic in the next subsection safe *right now*; see the
underflow warning below for why that's fragile.

Boss floors ignore `DungeonParams` entirely and use a separate hardcoded
60×40 layout (`generate_boss_arena`, see below).

### `Room`

```rust
pub struct Room { pub x: u32, pub y: u32, pub w: u32, pub h: u32 }
```
(`dungeon.rs:56-61`), with `center()` (`x + w/2, y + h/2`), `contains(px,
py)`, and:

```rust
pub fn intersects(&self, other: &Room) -> bool {
    self.x < other.x + other.w
        && self.x + self.w > other.x
        && self.y < other.y + other.h
        && self.y + self.h > other.y
}
```
(`dungeon.rs:72-77`)

This is a plain AABB overlap test with **no padding/margin** — two rooms are
allowed to be placed with their edges directly adjacent (sharing a wall) as
long as their interiors don't overlap. (Contrast with the dormant
`procgen.rs`'s overlap test, which pads each room by 2 tiles on placement —
`procgen.rs:38` — a stricter rule that the live generator does not use.)

### Room placement & corridor connection (`try_generate`, `dungeon.rs:170-298`)

For each of `params.max_rooms` slots, up to 4 placement attempts are made:

```rust
let w = rng.range(params.room_min_size as i32, params.room_max_size as i32) as u32;
let h = rng.range(params.room_min_size as i32, params.room_max_size as i32) as u32;
let x = rng.range(1, (params.map_width - w - 1) as i32) as u32;
let y = rng.range(1, (params.map_height - h - 1) as i32) as u32;
```
(`dungeon.rs:176-179`)

If the candidate `Room` intersects any already-placed room, the attempt is
discarded and retried (up to 4 times per slot); if all 4 attempts collide,
that room slot is simply skipped — there is no error, the dungeon just ends
up with fewer than `max_rooms` rooms. Once a non-overlapping room is found:
it's carved to floor (`carve_room`), and if there was a previous room, a
corridor is carved between the two room centers — randomly either
horizontal-then-vertical or vertical-then-horizontal (`rng.range(0, 1) ==
0`, `dungeon.rs:191-197`) via `carve_h_corridor`/`carve_v_corridor`
(straight 1-tile-wide lines, `dungeon.rs:364-380`).

**Underflow risk in the room-position arithmetic.** `params.map_width - w -
1` and `params.map_height - h - 1` are computed in **unsigned `u32`
arithmetic** before being cast to `i32` for `rng.range`. With today's fixed
constants (`map_width = 120`, `map_height = 60`, and `room_max_size` capped
at 14 for the largest zone, Necropolis), the worst case is `120 - 14 - 1 =
105` and `60 - 14 - 1 = 45` — comfortably positive, so this never underflows
today. But `DungeonParams` is a plain public struct with public fields, and
nothing in the code enforces `room_max_size < map_width - 1` or `room_max_size
< map_height - 1`. If a future zone preset (or a hand-edited `for_zone` call,
or a difficulty/config system that scales `room_max_size` up) ever sets
`room_max_size >= map_height` (60) for example, `params.map_height - h - 1`
underflows: in a debug build this panics immediately (`attempt to subtract
with overflow`); in a release build (which Rust builds with overflow checks
off by default) it silently wraps to a huge `u32` near `u32::MAX`, which then
gets cast to `i32` (producing a negative or otherwise nonsensical number)
and fed into `rng.range(1, that)` — `Rng::range` treats `min >= max` as "just
return `min`" (`rng.rs:46-47`), so the practical failure mode in release is
rooms silently clustering at `x = 1` / `y = 1` rather than a crash, which
would be a confusing silent bug rather than a loud failure. **If you add or
edit a zone preset, keep `room_max_size` at least 2 less than both
`map_width` and `map_height`.**

**Sewer-only wide corridors** (`dungeon.rs:206-224`): if the zone is `Sewer`
and at least 4 rooms exist, 1–2 extra 3-tile-wide corridors are carved
between random room pairs via `carve_wide_h_corridor`/`carve_wide_v_corridor`
(`dungeon.rs:382-406`). These helpers compute an offset row/column with
`y.wrapping_add(dy).wrapping_sub(half)` — deliberate use of wrapping
arithmetic as a bounds-check idiom: if the subtraction would underflow, it
wraps to a huge value that then correctly fails the `< map.height` /
`< map.width` guard on the same line and is skipped. This is intentional and
safe, not a bug.

**Stairs down** (`dungeon.rs:227-234`): placed at the center of the *last*
room if there are ≥2 rooms; if there's exactly one room, stairs go at
`(room.x + 1, room.y + 1)` instead (safe because every zone's
`room_min_size` is ≥3, so a 1-room dungeon still has room for an offset
floor tile). There is no stairs-up placement anywhere in `dungeon.rs` — the
player's entry point on a new floor is just wherever `player_pos` lands, not
a `TileKind::StairsUp` tile; `StairsUp` is defined in `tile.rs` but never
placed by the live generator (only referenced as an unused-in-practice
variant here — the dormant `procgen.rs` does place it as random decoration,
§4).

**Special NPC rooms** (`dungeon.rs:237-262`): for interior rooms (excluding
the first and last), up to 2 get converted into a profession station —
`Tile::anvil()`, `shop_counter()`, `loom()`, or `hunter_post()` at the room
center — with a `SPECIAL_ROOM_CHANCE` of 25% for the first placement and
25/3 ≈ 8% (integer division) for the second. This only fires if the room's
center tile is still plain `Floor` at that point (it always is — this check
runs before `apply_zone_decoration`).

**Zone decoration** (`dungeon.rs:410-491`, dispatched by
`apply_zone_decoration`): each zone paints a fraction of `Floor` tiles into
its flavor tile —
- `decorate_sewer`: non-room floor tiles have a 40% chance to become
  `ShallowWater`; ~30% of rooms (≥5×5) get a small 2×2 deep-`Water` puddle
  near center.
- `decorate_mines`: room floor tiles get gravel (20%) or moss (15%, i.e.
  rolls 20–34); corridor floor tiles get moss (30%) or gravel (15%, rolls
  30–44).
- `decorate_necropolis`: any floor tile has a 35% chance to become `Bone`.

After decoration, every `Wall` tile gets a pseudo-random color variant based
on `(x*7 + y*13) % 5` (purely cosmetic, no effect on `is_solid`/`is_opaque`)
— this exact block is duplicated three times verbatim (`try_generate`,
`generate_boss_arena`, and again in the dead `procgen.rs`) rather than
factored into a shared helper.

### The retry-then-fallback guarantee (`generate_dungeon`, `dungeon.rs:146-168`)

```rust
fn generate_dungeon(params: &DungeonParams, zone: DungeonZone, rng: &mut Rng) -> DungeonResult {
    for _ in 0..20 {
        let result = try_generate(params, zone, rng);
        if result.rooms.len() >= 2 {
            return result;
        }
    }
    let mut result = try_generate(params, zone, rng);
    if result.rooms.is_empty() {
        let rx = params.map_width / 2 - 3;
        let ry = params.map_height / 2 - 3;
        let room = Room::new(rx, ry, 7, 7);
        carve_room(&mut result.map, &room);
        let (cx, cy) = room.center();
        result.map.set(cx, cy, Tile::floor());
        result.player_pos = (cx, cy);
        result.map.spawn = Some((cx, cy));
        result.rooms.push(room);
    }
    result
}
```

This is the "guaranteed spawn room" logic: try up to 20 times to get a
dungeon with **at least 2** rooms (so there's a real dungeon to explore); if
all 20 attempts come up short, run `try_generate` one more time and, *only
if that final attempt produced zero rooms*, force a 7×7 room at the exact
map center and place the player/spawn/stairs-adjacent point there.

**Nuance worth knowing:** the fallback only checks `result.rooms.is_empty()`,
not `result.rooms.len() < 2`. So it's possible (if rare, since with 22–35
room slots getting exactly 0 or exactly 1 non-colliding placements 21 times
in a row is astronomically unlikely, but not impossible for an
adversarial/small map) for `generate_dungeon` to return exactly **1** room
rather than the "≥2" the retry loop was aiming for — the code's real
guarantee is "at least one room with a valid spawn and no panics," not
literally "at least 2 rooms." With the 120×60 / room_min_size≥3 constants in
play today this is a corner case, not an observed failure — but a future
preset with far fewer max_rooms/room_max_size, or a much smaller map, would
make it far more likely.

The fallback's `params.map_width / 2 - 3` / `params.map_height / 2 - 3`
arithmetic is itself only safe because `map_width`/`map_height` are ≥120/60
today; for a hypothetical zone with `map_width < 6` this would also
underflow in `u32`. Not a live bug, but the same class of fragility as the
room-placement underflow above — this whole module leans on the current
120×60 constants being large relative to room sizes, without asserting it
anywhere.

### Boss arenas (`generate_boss_arena`, `dungeon.rs:302-352`)

Ignores `DungeonParams` completely. Fixed 60×40 map: an 8×6 entry room at
`(2,2)`, a 30×26 arena room at `(14,4)` (both comfortably inside the 60×40
bounds — `14+30=44<60`, `4+26=30<40`), connected by one H+V corridor between
their centers. Zone decoration is still applied (so a Sewer boss floor gets
shallow water, etc.), and the player spawns at the entry room's center, not
in the arena.

---

## 4. The dormant map-definition pipeline (`map/mod.rs`, `procgen.rs`, `loader.rs`, `definition.rs`)

**Read this section only if you're deciding whether to resume hand-authored
maps.** If you're not planning to use PNG/JSON authored maps, this entire
subsystem — `procgen.rs`, `loader.rs`, `definition.rs`, and the associated
re-exports in `mod.rs` — is a reasonable deletion candidate; nothing in the
live game references it (§1). What follows documents what it would do if
wired in, and the concrete bugs you'd hit first.

### Module surface (`mod.rs`)

```rust
pub mod definition;
#[cfg(not(target_arch = "wasm32"))]
pub mod loader;
pub mod procgen;
pub mod tile;

pub use definition::{EntityDef, Interaction, MapDefinition};
#[cfg(not(target_arch = "wasm32"))]
pub use loader::{find_map_definitions, load_map};
pub use procgen::generate_procedural;
pub use tile::{GameMap, Tile, TileKind};
```

Note `loader` is compiled out entirely on `wasm32` (the web build target —
this project has a `web.rs`/wasm path, see §5). `definition.rs` and
`procgen.rs` are *not* gated, so `MapDefinition`/`TileDef`/`Interaction`/
`EntityDef` types and `generate_procedural` still exist in web builds even
though `load_map` (the thing that would actually use `MapDefinition` to
build a real map) does not.

### The JSON/PNG map format (`definition.rs`)

A map is one `.json` file (`MapDefinition`, `definition.rs:22-56`)
referencing one or more PNG layer images plus a palette:

```json
{
  "name": "Test Dungeon",
  "layers": ["base.png", "objects.png"],
  "spawn_color": "#FFFF00",
  "default_color": "#111111",
  "palette": {
    "#000000": { "kind": "wall", "glyph": "#", "fg": [85,85,85], "material": "stone" }
  },
  "entity_layer": "entities.png",
  "entities": {
    "#FF0000": { "type": "enemy", "name": "Rat", "hp": 10, "damage": 2, "defense": 0 }
  }
}
```

Fields:
- `layers: Vec<String>` — PNG filenames, relative to the JSON file, composited
  bottom-to-top (later layers override earlier ones wherever their pixel is
  non-transparent).
- `spawn_color: String` — a `"#RRGGBB"` hex color; the pixel matching this
  color becomes a `Floor` tile and its position becomes `map.spawn`.
- `default_color: Option<String>` — if set, an unrecognized pixel color falls
  back to this palette entry's `TileDef` instead of `Void`.
- `palette: HashMap<String, TileDef>` — hex color → tile definition.
- `entity_layer: Option<String>` / `entities: HashMap<String, EntityDef>` — an
  optional second PNG whose pixel colors spawn `Entity` objects (enemies,
  NPCs, chests) instead of tiles.

`TileDef` (`definition.rs:59-101`) mirrors `Tile` closely: `kind: String`
(the raw string later passed to `TileKind::from_str`), `glyph: String`
(first char used, default via `default_entity_glyph`/`default_fg` helpers
where applicable), `fg`/`bg: [u8;3]`, `style: Option<String>` (`"none"` /
`"bold"` / `"dim"` / `"reverse"`, resolved by `style_bits()`,
`definition.rs:217-225`), `material: Option<String>`, `solid`/`opaque:
Option<bool>` overrides, and `interaction: Option<Interaction>`.

`Interaction` (`definition.rs:104-127`) is the structured hook this whole
pipeline was building toward: a `type` field (`"npc"`, `"container"`,
`"door"`, `"stairs"`, `"sign"`, `"trigger"`) plus optional `id`/`target`/
`text` payload fields. This is the type that, per §1, nothing currently
reads once a `Tile` is built — it round-trips from JSON into `Tile.
interaction` and stops there.

`EntityDef` (`definition.rs:130-167`) describes enemies/NPCs/chests spawned
from the optional entity-layer PNG: `type` (`"enemy"`/`"npc"`/`"chest"`),
`name`, `glyph`, `color`, and type-specific fields (`hp`/`damage`/`defense`
for enemies, `dialogue: Vec<String>` for NPCs, `loot: Option<String>` naming
a loot preset for chests — currently only `"test_weapons"` is recognized,
`loader.rs:182-185`).

`MapDefinition::from_json` (`definition.rs:178-190`) parses via
`serde_json` and normalizes every palette/entity hex key to uppercase
`#RRGGBB` (`normalize_hex_key`, `definition.rs:194-197`) so `"#fff"`-style
casing mismatches between the JSON and the PNG-derived hex string don't
cause silent palette misses — though note it does *not* expand 3-digit CSS
shorthand (`"#fff"` stays `"#FFF"`, a 3-character string, which will never
match a 6-character `"#RRGGBB"` pixel-derived key; only literal 6-digit hex
is actually usable).

### Loading (`loader.rs::load_map`, `loader.rs:13-142`)

Given a JSON path: reads and parses the `MapDefinition`; errors if `layers`
is empty; loads every layer PNG via the `image` crate (`Cargo.toml` pulls in
`image 0.25` with only `png`/`ico` features) and requires all layers to share
the first layer's exact pixel dimensions (mismatches are a hard error, not a
crop/pad). It parses `spawn_color` into `(r,g,b)` (`parse_hex_color`,
`loader.rs:193-202`, expects exactly `#` + 6 hex digits) and pre-resolves
`default_color` to its `TileDef`, if present.

It then allocates a `GameMap::new(map_w, map_h)` and, for every pixel
coordinate, walks the layers **top-to-bottom** (`layers.iter().rev()`,
`loader.rs:70`) looking for the first layer whose pixel alpha is `> 127`
(the topmost non-transparent pixel wins compositing). If every layer is
transparent there, the tile becomes `Void`. If the resolved color matches
`spawn_color`, the tile becomes `Floor` and `map.spawn` is recorded. Otherwise
the hex string is looked up in `palette`; on a miss, `default_def` is used;
on a further miss, the tile becomes `Void`. Each resolved `TileDef` is
converted to a `Tile` by `tile_from_def` (`loader.rs:145-159`), which — this
is where the format's `kind` strings get resolved — calls
`TileKind::from_str(&td.kind)` (see §5 for the silent-Void-on-typo gotcha)
and copies `material`/`solid`/`opaque`/`interaction` straight across
unmodified.

If `entity_layer` is set, a second PNG is loaded (again dimension-checked
against the base layers) and walked the same way: pixels with alpha `< 128`
are skipped, pixels matching `spawn_color` just re-record `map.spawn` (no
tile change — the entity layer doesn't paint tiles), and any other pixel
found in `entities` spawns an `Entity` via `entity_from_def`
(`loader.rs:162-190`) at that coordinate.

`find_map_definitions(dir)` (`loader.rs:211-228`) is a directory scan that
returns every `*.json` path in a directory, sorted — the obvious "discover
available maps" helper a menu screen would call, but again, nothing calls
it.

### `generate_procedural` (`procgen.rs`) — the pipeline's own, separate generator

This is a third, wholly independent map generator (not to be confused with
`dungeon.rs`'s `generate_dungeon`): `generate_procedural(width, height, seed)
-> GameMap` (`procgen.rs:25-135`). It has its own private `SimpleRng`
xorshift64 implementation (`procgen.rs:4-22`) — a near-duplicate of
`game::rng::Rng` but not the same type, and with inclusive-range semantics
implemented independently. It is simpler and un-themed compared to
`dungeon.rs`:

- Attempts to place up to 50 rooms (fixed constant, not parameterized), each
  5–15 wide × 4–10 tall, with a 2-tile padding overlap check
  (`procgen.rs:37-39`) — no retry-with-fallback if a room can't be placed,
  it just tries the next of the 50 slots.
- Connects rooms **in placement order** (`rooms[i-1]` to `rooms[i]`,
  `procgen.rs:62-90`) rather than nearest-neighbor or the H/V-random choice
  `dungeon.rs` uses — always horizontal-then-vertical.
- Sprinkles floor decorations (water, grass, extra glyph variants, doors,
  stairs up/down) at 200 random points (`procgen.rs:93-109`) — this is the
  one place `TileKind::StairsUp` actually gets placed by any generator in
  this codebase.
- Applies the same wall-color-variant pass as `dungeon.rs` (verbatim
  duplicate logic, `procgen.rs:112-124`).
- Spawns the player at the center of `rooms[0]`, **only if `rooms` is
  non-empty** (`procgen.rs:127-132`).

### Bugs/gaps as of this reading

1. **`u32` underflow in room placement for small maps.** Exactly the same
   pattern as `dungeon.rs` (§3) but with no safety net at all:
   ```rust
   let rx = rng.range(1, (width - rw - 1) as i32) as u32;
   let ry = rng.range(1, (height - rh - 1) as i32) as u32;
   ```
   (`procgen.rs:34-35`), where `rw` is randomly 5–15 and `rh` is randomly
   4–10. Unlike `dungeon.rs`, **there is no fixed, known-safe caller** —
   `generate_procedural(width, height, seed)` takes arbitrary caller-supplied
   `u32` dimensions with no minimum-size validation anywhere in this
   function or its (nonexistent) callers. Any caller passing e.g. `width <
   16` risks `width - rw - 1` underflowing in `u32` (panics in debug,
   wraps in release) whenever the RNG happens to roll a large `rw`. Because
   nothing currently calls this function, this has evidently never been hit
   in practice — but it means the function is unsafe to call with small or
   unvalidated dimensions as written.

2. **No guaranteed-room fallback.** `dungeon.rs`'s `generate_dungeon` retries
   20 times and then force-carves a room as a last resort (§3). Here, if all
   50 room-placement attempts fail (e.g. because they keep overlapping, or —
   per bug 1 — because a panic doesn't even let it get that far), `rooms`
   stays empty. Because `GameMap::new` fills every tile with `Tile::wall()`
   by default, the result is a **map that is entirely solid wall on every
   tile, with `map.spawn` left as `None`** — an unplayable dungeon with no
   error raised. There is nothing analogous to `dungeon.rs`'s "at least try
   to force one 7×7 room" behavior.

Both of these are exactly the kind of latent defects you'd expect in a path
nobody exercises: not necessarily wrong for the inputs it happens to be
called with today (there are no callers), but unsafe by construction the
moment someone wires it up without also fixing them.

---

## 5. Gotchas

A consolidated list of sharp edges across both systems, for quick reference.

- **Silent fallback to `Void` on unrecognized tile-kind strings.**
  `TileKind::from_str` (`tile.rs:45-65`) maps any string it doesn't
  recognize — including a simple typo like `"flor"` or a forgotten
  underscore like `"shallowwater"` — to `TileKind::Void` with no warning,
  no error, and no log line. `Void` is solid and opaque (`tile.rs:69,74`),
  so a typo in a hand-authored map's palette JSON silently produces an
  invisible, impassable wall instead of the intended tile, and the failure
  mode looks like "there's a hole in my map" rather than a JSON validation
  error. Only reachable today via the dormant `loader.rs::tile_from_def`
  (`loader.rs:146`), so this only bites if/when that pipeline is revived.

- **Unchecked `width * height` in map allocation and indexing.**
  `GameMap::new` (`tile.rs:210-221`) computes `let n = (width * height) as
  usize;` — the multiplication happens in **`u32` arithmetic first**, then
  the result is cast to `usize`. `u32::MAX` is ~4.29 billion, so any
  `width`/`height` pair whose product exceeds that overflows before the
  cast ever runs: in a debug build this panics; in a release build (default
  Cargo profile has overflow checks off) it silently wraps to some smaller
  `n`, and every element accessor — `get`/`set`/`is_transparent`/`reveal`/
  etc. — repeats the same `y * self.width + x` computation in `u32`
  arithmetic at query time (`tile.rs:225,266,274,...`). If `tiles.len()`
  ends up smaller than `width * height` "should" be due to a wraparound,
  bounds checks that only compare `x < self.width && y < self.height` (not
  against `tiles.len()`) can compute an index that's in-bounds by that
  check yet out of range for the actual (wrapped, shorter) `Vec` — an
  out-of-bounds panic on ordinary-looking access. Not reachable through
  either live caller today (`dungeon.rs` hardcodes 120×60/60×40; nothing
  else constructs a `GameMap` with untrusted dimensions), but it is a latent
  risk in `GameMap::new` itself and would become live the moment any code
  path (including a revived `generate_procedural`, which does take
  caller-supplied `width`/`height`) accepts external or configurable map
  dimensions without validating them first.

- **`Tile::is_opaque`'s fallback chain skips `TileKind::is_opaque`
  entirely.** As detailed in §2, `Tile::is_opaque()` falls back to `self.
  is_solid()`, not to `self.kind.is_opaque()`. Today this is invisible
  because both `TileKind` methods have identical bodies, but it means
  `TileKind::is_opaque` is effectively unreachable dead logic for any
  `Tile` that doesn't set an explicit `opaque` override — editing it alone
  would not change any live tile's opacity.

- **`Room::intersects` (live generator) has no padding.** Rooms in
  `dungeon.rs` can be placed with edges touching (sharing a wall), unlike
  the dormant `procgen.rs`'s 2-tile buffer. Not a bug, but a behavioral
  difference worth knowing if you're trying to reason about "why do these
  two generators produce differently-spaced layouts."

- **`generate_dungeon`'s "≥2 rooms" retry can still return exactly 1 room.**
  The 20x retry loop's acceptance condition (`rooms.len() >= 2`) is not the
  same as the final fallback's trigger condition (`rooms.is_empty()`) — see
  §3. The actual guarantee is "at least one room, always," not "at least
  two rooms, always."

- **The room-position arithmetic in both `dungeon.rs::try_generate`
  (`params.map_width - w - 1`) and `procgen.rs::generate_procedural`
  (`width - rw - 1`) is unsigned subtraction that underflows if room size
  ever approaches map size.** Safe today only because of the specific
  hardcoded constants in play (120×60 / 60×40 maps, room sizes capped at
  14); see §3 and §4 for the exact numbers and failure modes in debug vs.
  release builds.

- **`loader.rs` (and therefore `load_map`/`find_map_definitions`) is
  compiled out on `wasm32`** (`mod.rs:2-3,8-9`), because it depends on the
  `image` crate for PNG decoding. Even if you decide to resume the
  hand-authored pipeline, it would need a different loading strategy (e.g.
  embedding decoded map data at build time) to work in the web build this
  project also targets (`src/web.rs` exists and is a live target — see
  `DungeonZone` usage in `web.rs:18,35,181`). `definition.rs` and
  `procgen.rs` are not `wasm32`-gated, so their types/functions remain
  compiled (and remain unused) in web builds too.

- **`TileDef::is_solid`/`is_opaque` (`definition.rs:200-210`) are never
  actually called.** `loader.rs::tile_from_def` copies the raw `Option<bool>`
  overrides into the resulting `Tile` and lets `Tile::is_solid`/`is_opaque`
  do the resolution; `TileDef`'s own copies of that logic are dead code
  inside an already-dead module. If you ever merge the two systems, this
  duplication is one of the first things to collapse.
