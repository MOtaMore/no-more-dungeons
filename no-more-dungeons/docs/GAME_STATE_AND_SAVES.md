# Game State, Entities & Save System

## 1. Purpose & scope

This document is a reference for the core runtime data model of *No More Dungeons*: the central `GameState` struct, the entity/monster/NPC model, floor spawning, the RNG, persistent configuration, and the save/load system. It is derived entirely from reading the current source under `src/game/` (specifically `state.rs`, `entity.rs`, `npc.rs`, `spawn.rs`, `save.rs`, `rng.rs`, `config.rs`, `mod.rs`, plus the supporting modules those files pull in: `dungeon.rs`, `map/tile.rs`, `item.rs`, `armor.rs`, `potion.rs`, `inventory.rs`, `chargen/data.rs`, `targeting.rs`, `animation.rs`). It does not cover rendering, input handling, AI behavior, or combat formulas in depth — those are referenced only where they touch state/save/entity structure. Existing `.md` files elsewhere in the repo were intentionally not consulted; everything below reflects the code as it stands.

The `legacy/` sibling directory is a separate, unrelated codebase and is out of scope.

## 2. `GameState` — the central struct

Defined in `src/game/state.rs:100-179`. The module doc comment explains the motivation directly:

> "Gathers the ~30 loose local variables that previously lived inside `run_game` into a single struct, so helper functions can take `&mut GameState` instead of dozens of individual references."

This is a pragmatic refactor artifact, not a designed-from-scratch architecture: `GameState` is one large, flat, public-field struct rather than a composition of smaller owned subsystems. Every field is `pub`, and essentially all game logic (combat, AI, consumables, shop transactions, dialogue, save/load) takes `&mut GameState` and reaches into its fields directly. There is no encapsulation boundary to speak of — this is worth knowing before trying to "clean up" the struct, since a large fraction of the codebase depends on direct field access.

### 2.1 Field groups

The fields are grouped by comment banners in the source; the groups and their purpose:

**Core dungeon state**
- `rng: Rng` — the single game-wide RNG instance (see §5). Everything procedural (dungeon generation, loot, monster choice, damage rolls) draws from this one stream.
- `potion_disguise: PotionDisguise` — per-run randomized mapping from `PotionKind` to a cosmetic color name, plus per-kind "identified" flags (see `src/game/potion.rs:117-170`).
- `floor: u32` — current dungeon depth, 1-based.
- `game_map: GameMap` — the tile grid for the current floor (`src/game/map/tile.rs`).
- `dungeon_rooms: Vec<Room>` — the room list produced by dungeon generation for the current floor; index 0 is always the player's starting room (see §4).
- `player_x, player_y: i32` — player's world position. Not part of `Entity`/`entities` — the player has no `Entity` representation at all; it's tracked purely by these two fields plus `hp`/`max_hp`/etc.
- `entities: Vec<Entity>` — every enemy, NPC, and chest on the current floor. See §2.2 for the crucial "never removed" convention.

**Player vitals**: `hp`, `max_hp: i32`, `gold: u32`, `level: u32`, `xp: u32`, `xp_next: u32` (XP required to reach the next level — see §8.2 for the uncapped growth formula).

**Progression**: `inventory: Inventory` (backpack + equipped slots, `src/game/inventory.rs`), `turn: u32` (monotonic turn counter, incremented once per player action in the game loop, e.g. `src/app.rs:1037`).

**Bounty**: `bounty_target: Option<MonsterKind>`, `bounty_reward: u32`, `bounty_kills: u32`, `bounty_required: u32` — state for the Hunter NPC's bounty-quest mechanic (see §8.3).

**Log**: `messages: Vec<(String, Color)>` — the scrolling message log shown in the UI. Never trimmed in `state.rs` itself (trimming, if any, happens in the drawing/UI layer — not verified here as out of scope).

**Boss mechanics**: `debris_warnings: Vec<(i32, i32, u8)>` — telegraphed hazard tiles for boss fights (position + a countdown/type byte).

**Rendering**: `animations: AnimationQueue` (`src/game/animation.rs`) and `glyphs: Vec<Glyph>` — a flattened glyph buffer mirroring `game_map`, rebuilt via `game_map.to_glyphs()` whenever the map changes (on `GameState::new` and `GameState::from_save`). This is a cached derived value, not restored from the map on every frame — callers that mutate individual tiles must remember to refresh `glyphs` (not verified further; out of scope for this doc, but worth knowing when working on map-mutation scrolls like Magic Map).

**UI mode**: `mode: GameMode` — an enum with 16 variants (`Normal`, `Targeting`, `MeleeGrid`, `SpecialMeleeGrid`, `ScrollItemPick`, `ScrollAim`, `InventoryScreen`, `Dialogue`, `ChestLoot`, `ChestStore`, `NpcShop`, `SaveSelect`, `Dead`, `ConfirmQuit`, `ControlsGuide`, `CharacterSheet`) driving which input handler and draw routine is active (`state.rs:22-57`). `GameMode` is not serialized — it is not part of `SaveData`; a freshly loaded game always starts in `GameMode::Normal` (see §2.3).

**UI cursors / transient selection state**: `targeting: TargetingState` (`src/game/targeting.rs`), `inv_cursor`, `dialogue_entity: Option<usize>`, `chest_entity: Option<usize>`, `chest_cursor`, `shop_entity: Option<usize>`, `shop_cursor`, `shop_tab`, `melee_cursor_x/y`, `melee_range`, `save_cursor`, `active_slot: usize` (see §2.3 and §8.1), `confirm_quit_cursor`.

Note that `dialogue_entity`, `chest_entity`, `shop_entity`, and `TargetingState::target_entity` are all `Option<usize>` indices *into* `entities`. This is exactly why the "never remove, only mark dead" convention (§2.2) is load-bearing: if an entity were removed from the middle of the `Vec`, every stored index after it would silently point at the wrong entity.

**Special attack state**: `hunter_dual_mode: bool` (Hunter bow double-shot flag), `crossbow_arrows_loaded: u8` / `crossbow_turns_to_load: u8` (crossbow reload mini-mechanic), `wand_charge: u8` (Sorcerer wand charge-up, 0–3).

**Scroll targeting state**: `pending_scroll: Option<ScrollKind>`, `pending_scroll_inv_idx: usize`, `scroll_item_cursor: usize` — used while INT ≥ 5 characters are asked to pick a target/item for Identify/Enchant/Fireball/etc.

**Projectile**: `projectile: ProjectileState` (`state.rs:60-97`) — in-flight ranged-attack animation: a precomputed path (`Vec<(i32,i32)>`), current `step`, glyph/color, optional `target: Option<usize>` entity index, `damage`, and `is_ranged`. `render_info()` returns the current cell to draw, clamped to the last path point via `step.min(path.len().saturating_sub(1))`.

None of the "UI cursors", "special attack state", "scroll targeting state", or `mode`/`animations`/`glyphs`/`projectile` fields are persisted in `SaveData` — they are all reset to defaults on load (see §2.3). Only gameplay-meaningful state survives a save/load round trip.

### 2.1.1 Full field reference

For quick lookup, every `GameState` field, its type, and whether it round-trips through `SaveData` (`to_save_data`/`from_save`) or is reset on construction:

| Field | Type | Persisted? |
|---|---|---|
| `rng` | `Rng` | Yes |
| `potion_disguise` | `PotionDisguise` | Yes |
| `floor` | `u32` | Yes |
| `game_map` | `GameMap` | Yes (`visible` excepted — §7.5) |
| `dungeon_rooms` | `Vec<Room>` | Yes |
| `player_x`, `player_y` | `i32` | Yes |
| `entities` | `Vec<Entity>` | Yes |
| `hp`, `max_hp` | `i32` | Yes |
| `gold` | `u32` | Yes |
| `level`, `xp`, `xp_next` | `u32` | Yes (defaulted for legacy saves) |
| `inventory` | `Inventory` | Yes |
| `turn` | `u32` | Yes |
| `bounty_target` | `Option<MonsterKind>` | Yes |
| `bounty_reward`, `bounty_kills`, `bounty_required` | `u32` | Yes |
| `messages` | `Vec<(String, Color)>` | Yes (via `SerColor`, §7.2.1) |
| `debris_warnings` | `Vec<(i32,i32,u8)>` | Yes (defaulted for legacy saves) |
| `animations` | `AnimationQueue` | No — reset to `AnimationQueue::new()` |
| `glyphs` | `Vec<Glyph>` | No — recomputed from `game_map.to_glyphs()` |
| `mode` | `GameMode` | No — reset to `GameMode::Normal` |
| `targeting` | `TargetingState` | No — reset to `TargetingState::new(px, py)` |
| `inv_cursor`, `chest_cursor`, `shop_cursor`, `shop_tab`, `save_cursor`, `confirm_quit_cursor`, `scroll_item_cursor` | `usize`/`u8` | No — reset to `0` |
| `dialogue_entity`, `chest_entity`, `shop_entity` | `Option<usize>` | No — reset to `None` |
| `melee_cursor_x`, `melee_cursor_y` | `i32` | No — reset to `0` |
| `melee_range` | `i32` | No — reset to `1` |
| `active_slot` | `usize` | No — reset to `0` by `from_save` itself; **callers must overwrite it** (§8.1) |
| `hunter_dual_mode` | `bool` | No — reset to `false` |
| `crossbow_arrows_loaded`, `crossbow_turns_to_load` | `u8` | No — reset to `0` |
| `wand_charge` | `u8` | No — reset to `0` |
| `pending_scroll` | `Option<ScrollKind>` | No — reset to `None` |
| `pending_scroll_inv_idx` | `usize` | No — reset to `0` |
| `projectile` | `ProjectileState` | No — reset to `ProjectileState::new()` |

The pattern is consistent: anything that describes "the world and the character's permanent progress" is persisted; anything that describes "what the UI is currently doing" is not. `Character` (name/stats/talent/class) is persisted too, but as noted in §2.3 it travels as a sibling value passed alongside `GameState`, not as one of these fields.

### 2.2 Entities are marked dead, never removed

`Entity::take_damage` (`src/game/entity.rs:467-485`) sets `self.alive = false` and `self.blocks = false` when HP drops to 0 (barring the Necromancer boss-lives revive case, see §3.2). Nothing in the codebase calls `Vec::remove` or `Vec::retain` on `gs.entities` — confirmed by grepping the whole `src/` tree: there is no `entities.remove(...)` or `entities.retain(...)` anywhere. Every consumer that needs "the currently active entities" filters with `.iter().filter(|e| e.alive)` (e.g. `src/game/combat.rs:148`, `src/game/ai.rs:31`, `src/app.rs:1192`) or checks `e.alive` inline before acting on it.

This convention exists because so much other state stores raw `usize` indices into `entities` — `dialogue_entity`, `chest_entity`, `shop_entity`, `TargetingState::target_entity`, `ProjectileState::target`, and local variables like `eidx` passed around combat/consumable functions. If a dead entity were removed from the `Vec`, every later index would shift down by one and silently reference the wrong entity (or panic on out-of-bounds, or worse, alias a live entity). Keeping dead entities in place at a fixed index makes those stored indices permanently valid for the lifetime of the floor.

Practical implications for future work:
- The `entities` vector only ever grows within a floor (aside from being fully replaced when a new floor is generated in `spawn_floor_entities`). A floor with a lot of combat accumulates dead entries; there is no periodic compaction, and none is needed since each floor gets a fresh `Vec` in `GameState::new`'s equivalent per-floor codepath — but note that per-floor level transition code (not in the files reviewed here) presumably replaces `entities` wholesale on `floor` change.
- Any new code that wants to add/index entities must always re-check `.alive` before treating a lookup as "found," since dead corpses remain valid, non-panicking entries.
- Chest entities also never get removed after being looted; `ChestData::opened` (§3) tracks whether it's already been emptied, but the chest stays on the map and in the vector.

### 2.3 Constructors: `new` vs `from_save`

`GameState::new(character: &Character, rng: Rng)` (`state.rs:183-259`) builds a brand-new floor-1 game: generates the dungeon (`dungeon::generate_floor`), places the player on the returned spawn tile, spawns floor entities, computes `max_hp = 15 + STR*3`, and initializes every transient field (mode, cursors, projectile, etc.) to its default. `active_slot` is initialized to `0`.

`GameState::from_save(save: SaveData)` (`state.rs:262-323`) is the load path. It moves nearly every persisted field straight out of `SaveData` (RNG state, floor, map, rooms, player position, entities, HP/gold/level/xp, inventory, turn, bounty fields, debris warnings) and converts `messages` from the save's `SerColor` wrapper back to the engine's `Color`. It then **re-initializes every transient/UI field to its default**, exactly like `new` does: `mode: GameMode::Normal`, fresh `TargetingState::new(px, py)`, `inv_cursor: 0`, all the `Option` selection fields to `None`, `animations: AnimationQueue::new()`, a fresh `ProjectileState`, and — importantly — **`active_slot: 0`** unconditionally. It appends a "Game loaded." message. See §8.1 for why `active_slot` needing an explicit post-construction fix-up is a real gotcha.

`to_save_data(&self, character: &Character) -> SaveData` (`state.rs:326-352`) is the inverse: it clones/copies every field that has a `SaveData` counterpart. Notably it takes `character: &Character` as a separate parameter — `Character` is *not* a `GameState` field; it lives in the caller (`app.rs`/`web.rs`) alongside `GameState` and is passed in and out of `GameState` explicitly at every call site. This means the "full game state" a player experiences is actually split across two sibling values (`GameState` + `Character`) that the call site must keep in sync — there's no single owning struct.

### 2.4 Other `GameState` methods worth knowing

- `player_died()` — pushes death messages, queues a screen-shake animation, calls `save::delete_all_saves()` (this is a **permadeath** game — dying wipes all three save slots, not just the active one), and sets `mode = GameMode::Dead`.
- `check_bounty_kill(&mut self, entity: &Entity)` — compares `entity.name()` (a `&str`) against `bounty_target.map(|k| k.name())`. See §8.3 for the string-based matching gotcha.
- `award_xp(&mut self, entity: &Entity, character: &mut Character)` — see §8.2 for the leveling formula and its lack of an upper bound.
- `gold_drop`, `calc_melee_damage`, `handle_enemy_kill`, `apply_weapon_wear`, `zone_music_id`, `tick_crossbow_loading` — combat/economy helpers that read `rng`, `inventory`, and `character` together; included here only because they live on `GameState` itself rather than in `combat.rs`.

### 2.5 `GameLayout` (unrelated to save state)

`state.rs:529-556` also defines `GameLayout`, a small UI-layout calculator (panel widths/heights derived from the terminal grid size). It has nothing to do with persistence; it's colocated in this file simply because it was part of the original `run_game` locals that got extracted alongside `GameState`.

## 3. Entity model

### 3.1 `EntityKind`, `Entity` (`src/game/entity.rs`)

`EntityKind` is a 3-variant enum wrapping the per-kind payload:

```rust
pub enum EntityKind {
    Enemy(EnemyData),
    Npc(NpcData),
    Chest(ChestData),
}
```

There is no "Player" variant — the player is never an `Entity`; it's the standalone `player_x`/`player_y`/`hp`/`max_hp`/`inventory`/etc. fields directly on `GameState`. This means player-vs-entity code paths are structurally different from entity-vs-entity code (e.g. AI never needs to treat the player as "just another entity" in its indexing, but by the same token any code that wants to treat "all combatants" uniformly has to special-case the player).

`Entity` itself (`entity.rs:387-398`):
```rust
pub struct Entity {
    pub x: i32,
    pub y: i32,
    pub glyph: char,
    pub color: Color,
    pub kind: EntityKind,
    pub blocks: bool,   // does it block movement?
    pub alive: bool,    // still active? (see §2.2)
}
```

`EnemyData` (`entity.rs:22-36`):
```rust
pub struct EnemyData {
    pub name: String,
    pub hp: i32,
    pub max_hp: i32,
    pub damage: u16,
    pub defense: u16,
    pub monster_kind: Option<MonsterKind>,
    #[serde(default)] pub ai_state: u16,     // boss phase/turn counter
    #[serde(default)] pub boss_lives: u8,    // multi-life bosses (Necromancer)
}
```
`ai_state` and `boss_lives` both have `#[serde(default)]`, meaning they were added after the initial save format and old saves missing these fields deserialize them as `0` rather than failing. This is the *only* forward-compatibility mechanism present anywhere in the save format — there is no similar per-field default handling on most other structs (see §7.3).

`NpcData` (`entity.rs:368-375`): `name`, `dialogue: Vec<String>`, `dialogue_idx: usize` (current line pointer), `profession: Option<NpcProfession>`.

`ChestData` (`entity.rs:380-383`): `items: Vec<Item>`, `opened: bool`.

Construction helpers: `Entity::enemy(...)` (raw stat constructor, used for test/ad-hoc enemies), `Entity::npc(...)`, `Entity::chest(...)`, `Entity::monster(x, y, kind: MonsterKind, floor: u32)` (the normal path — derives stats from `MonsterKind::base_stats(floor)` and sets `boss_lives = 3` if `kind == MonsterKind::CursedNecromancer`), and `Entity::profession_npc(x, y, profession)`.

`Entity::take_damage(&mut self, amount) -> bool` (entity.rs:467-485) is the single damage-application chokepoint for all entities: it early-returns `false` for non-positive damage, subtracts HP only on the `EntityKind::Enemy` arm (NPCs and chests cannot take damage through this path at all), and on lethal damage checks `boss_lives`: if `boss_lives > 1` it decrements lives, fully heals (`hp = max_hp`), and returns `false` ("not truly dead" — this is the Necromancer's revive mechanic); otherwise it clamps `hp` to `0`, sets `alive = false` and `blocks = false`, and returns `true`.

`Entity::name(&self) -> &str` dispatches on `kind` (`Enemy` → `e.name`, `Npc` → `n.name`, `Chest` → the literal `"Chest"`). This is the same `name()` used for bounty-kind string matching (§8.3).

Note the `impl PartialEq for Item` at the very bottom of `entity.rs:529-533` — it's placed there (not in `item.rs`) purely because `ChestData`'s `#[derive(PartialEq)]` needs `Item: PartialEq`, and it compares items **by name only** (`self.name == other.name`). Two physically different items (different durability, different enchant state) with the same generated name compare equal under this impl.

### 3.2 `MonsterKind` (`entity.rs:40-283`)

A flat `Copy` enum listing every monster in the game, grouped by zone:
- **Sewer** (floors 1–5): `Rat, Centipede, Slime, Toad, Crocodile, Snake`
- **Mines** (floors 7–13): `Goblin, Kobold, Spider, Bat, Hobgoblin, Orc, Troll`
- **Necropolis** (floors 15–23): `Skeleton, Zombie, Wraith, Ghoul, Specter, Lich, DarkKnight`
- **Bosses**: `RatKing` (floor 6), `HobgoblinKing` (floor 14), `CursedNecromancer` (floor 24)
- **Boss minions**: `RatQueen` (summoned by RatKing)

Per-kind data is all hardcoded in `match` arms on `&self`, not data-driven from any external file:
- `name()`, `glyph()`, `color()` — display.
- `base_stats(floor) -> (hp, damage, defense)` — base triple scaled by `1.0 + (floor - 1) * 0.08` (an 8%-per-floor linear scaling applied uniformly regardless of monster kind or zone).
- `is_boss()` — true for the three boss kinds.
- `xp_reward()` — flat per-kind XP value; all three bosses reward exactly `100`.
- `boss_for_floor(floor) -> Option<Self>` — `6 → RatKing`, `14 → HobgoblinKing`, `24 → CursedNecromancer`, else `None`. This is the single source of truth tying boss floors to boss kinds; `DungeonZone::is_boss_floor` (dungeon.rs) independently hardcodes the same three floor numbers, so the two lists must be kept in sync by hand if boss floors ever change.
- `sfx_id()` — index into procedural creature audio.
- `is_animal()` — used by the `AnimalFriend` talent to make certain monsters non-hostile.

For quick reference, the base (floor-1, pre-scaling) stats and rewards for every kind, from `base_stats`/`xp_reward`/`is_boss` (`entity.rs:162-233`):

| Kind | Zone | HP | Dmg | Def | XP | Boss |
|---|---|---|---|---|---|---|
| Rat | Sewer | 3 | 1 | 0 | 3 | |
| Centipede | Sewer | 4 | 1 | 0 | 4 | |
| Toad | Sewer | 2 | 1 | 0 | 3 | |
| Slime | Sewer | 5 | 1 | 1 | 4 | |
| Snake | Sewer | 3 | 2 | 0 | 5 | |
| Crocodile | Sewer | 7 | 2 | 1 | 8 | |
| Goblin | Mines | 5 | 2 | 1 | 5 | |
| Kobold | Mines | 4 | 2 | 0 | 4 | |
| Bat | Mines | 2 | 1 | 0 | 3 | |
| Spider | Mines | 3 | 2 | 0 | 4 | |
| Hobgoblin | Mines | 8 | 2 | 1 | 10 | |
| Orc | Mines | 9 | 3 | 1 | 12 | |
| Troll | Mines | 13 | 3 | 2 | 16 | |
| Skeleton | Necropolis | 6 | 2 | 1 | 8 | |
| Zombie | Necropolis | 8 | 2 | 1 | 8 | |
| Ghoul | Necropolis | 7 | 2 | 1 | 10 | |
| Wraith | Necropolis | 7 | 3 | 0 | 12 | |
| Specter | Necropolis | 5 | 3 | 0 | 12 | |
| Lich | Necropolis | 11 | 4 | 2 | 18 | |
| DarkKnight | Necropolis | 13 | 3 | 3 | 20 | |
| RatKing | Boss (floor 6) | 30 | 4 | 2 | 100 | yes |
| HobgoblinKing | Boss (floor 14) | 55 | 5 | 3 | 100 | yes |
| CursedNecromancer | Boss (floor 24) | 90 | 7 | 4 | 100 | yes (3 `boss_lives`) |
| RatQueen | RatKing minion | 6 | 2 | 0 | 5 | |

All of these are scaled at spawn time by `base_stats(floor)`'s `1.0 + (floor - 1) * 0.08` multiplier (applied identically to hp/dmg/def, each independently rounded) — the table above is the floor-1 baseline only. `is_animal()` returns true for `Rat, Toad, Crocodile, Snake, Spider, Bat, RatQueen` (used by the `AnimalFriend` talent).

`random_monster_for_zone(zone, rng)` picks uniformly from a fixed per-zone pool. `random_monster_for_floor(floor, rng)` (entity.rs:321-363) is the one actually used by floor spawning (§4): it computes `depth` = floor's position within its zone (0-based), then indexes into a hand-tuned, zone-specific table of monster pools that widens as depth increases — e.g. Sewer depth 0 only offers `[Rat, Centipede, Toad]`, while depth ≥ 4 offers `[Snake, Crocodile, Slime]`. This produces the "weaker enemies early, stronger enemies deeper" curve without any weighting beyond uniform-choice-within-the-current-pool.

### 3.3 NPC professions (`src/game/npc.rs`)

`NpcProfession` is a 4-variant enum: `Blacksmith`, `Seamstress`, `Merchant`, `Hunter`, each with a `name()`, flavor `greeting()`, and map `glyph()`. These NPCs spawn at fixed special-room tiles (`TileKind::Anvil/ShopCounter/Loom/HunterPost`) placed during dungeon generation (§4) and are turned into `Entity::profession_npc` during floor spawning.

The bulk of `npc.rs` is shop/upgrade logic, not entity/state modeling per se, but two pieces matter for the state/save story:

- **Material upgrade sequences** (`next_material`, `upgrade_cost`): each of the 20 `Material` variants (see §7.3) belongs to one of five 4-tier chains (Warrior metals, Archer wood, Archer leather, Mage paper, Mage fabric); `next_material` walks a material to the next tier or returns `None` at T4. Upgrade cost is `150/500/1500` gold for metals and `50/120/280` for everything else, keyed by `material.tier()`.
- **Bounty kills** (`handle_shop_action`, `NpcProfession::Hunter` arm, npc.rs:410-428): if no bounty is active, picks `random_monster_for_floor(gs.floor, ...)` as the target, a required kill count in `[2,5)`, and a reward of `count * (10 + floor*3)`, boosted by CHA and the `Materialist` talent. This writes directly into `GameState`'s bounty fields (`bounty_target/required/kills/reward`), which are then driven forward by `GameState::check_bounty_kill` (§2.4, §8.3) elsewhere.

Repair (`repair_item`, `repair_all_gear`) and backpack-upgrade (`BACKPACK_UPGRADE_COST = 200`, `+5` slots) logic mutate `Inventory`/`gold` directly and are otherwise unremarkable bookkeeping.

### 3.4 Items, weapons and armor (`item.rs`, `armor.rs`, `inventory.rs`)

`ChestData.items` and `Inventory` (backpack, `main_hand`, `off_hand`, 4-slot `armor` array) are all `Vec<Item>`/`Option<Item>`, so the item/weapon/armor type hierarchy is part of the entity/state graph even though it lives in separate files. Summarized here because it's directly relevant to which enums are save-format-sensitive (§7.3):

`Item` (`item.rs:346-355`) is a flat carrier: `name`, `description`, `glyph`, `color`, and three mutually-exclusive optional payloads — `weapon: Option<WeaponStats>`, `armor: Option<ArmorStats>`, `consumable: Option<Consumable>`. Nothing in the type system enforces "exactly one of these three is `Some`" — it's a convention upheld by the constructor functions (`make_weapon`, `make_armor`, `consumable_item`), not an enum. `Item` implements `PartialEq` by name only (§3.1), which matters for `ChestData`'s derived `PartialEq`.

**Weapons** (`WeaponStats`, item.rs:358-374): `kind: WeaponKind` (`Melee|Ranged|Magic`), `weapon_type: WeaponType` (21 archetypes — 3 per non-mage subclass, one each for the 3 mage subclasses), `grip: Grip` (`OneHand|TwoHands`), `base_damage`, `range`, projectile glyph/color, `scaling_stat: usize` (which of the 6 stats scales this weapon's damage), `material: Material`, `status: Status`, `current_durability: u16`. Computed methods derive `damage()`, `durability()`, and `price()` from `base_damage`/class base × `material.damage_mult()`/`durability_mult()`/`price_mult()` × the same multipliers from `status`. `effective_damage(stat_value, subclass)` folds in a stat bonus (`(stat - 2) * 0.5`, floored at 0) and a `class_affinity` multiplier that rewards a subclass wielding its own `WeaponType::specialist()` weapon (+15%) and penalizes off-kind weapons (e.g. a Cleric using a non-magical melee/ranged weapon at 0.50×).

**Armor** (`ArmorStats`, armor.rs:174-182): `armor_class: ArmorClass` (`Plate|Leather|Cloth`, matching Warrior/Archer/Mage), `slot: ArmorSlot` (`Head|Body|Legs|Feet`), `material`, `status`, `current_durability`. `defense()`/`max_durability()`/`price()` follow the same base × per-slot multiplier (`defense_mult`: Head 0.6, Body 1.0, Legs 0.7, Feet 0.4) × material × status pattern as weapons. `effective_defense(subclass)` applies a matching-class bonus (1.2×) or mismatch penalty (0.85×) via `ArmorClass::matches_subclass`. Only `ArmorClass::Plate` is `upgradeable_by_blacksmith()`; only `Leather`/`Cloth` are `upgradeable_by_seamstress()` — this split is what §3.3's `blacksmith_can_upgrade`/`seamstress_can_upgrade` guards enforce.

**Material** (`item.rs:157-183`) is the single 20-variant enum spanning all five upgrade chains (Warrior metal, Archer wood, Archer leather, Mage paper, Mage fabric), reused identically by both weapons and armor — `Material::tier()` (0–3) drives `damage_mult` (1.0/1.5/2.0/2.7), `durability_mult` (1.0/1.6/2.4/3.2), and `price_mult` (1.0/2.5/6.0/15.0) uniformly regardless of which of the five chains a given material belongs to. `is_repairable()` is `tier() >= 2` — T1/T2 gear is permanently destroyed on breaking, T3/T4 gear can be repaired (this is a property of the *equipped item's current material*, not of `Status`).

**Status** (rarity: `Common|Rare|Handcrafted|Unique`) applies its own independent damage/durability/price multipliers on top of `Material`'s, and drives display color (`Gray/Cyan/DarkYellow/Magenta`).

Loot generation (`item::random_weapon`, `armor::random_armor`, and `spawn.rs`'s `random_loot_item`) all share the same floor-depth-weighted tier curve (`floor_to_material_tier`/`floor_to_armor_material_tier` — identical thresholds, duplicated rather than shared as one function) and the same rarity roll (`70% Common / 20% Rare / 8% Handcrafted / 2% Unique`, duplicated between `item.rs::random_status` and `armor.rs`'s inline equivalent in `random_armor`).

## 4. Spawning (`src/game/spawn.rs`)

`spawn_floor_entities(floor, rooms, game_map, rng, player_x, player_y, disguise) -> Vec<Entity>` is the single entry point called from `GameState::new` (and presumably from floor-transition code elsewhere, not reviewed here) to populate a freshly generated floor. It branches immediately on whether the floor is a boss floor (`DungeonZone::is_boss_floor`, dungeon.rs):

**Boss floors** (`spawn_boss_floor`): places exactly one boss `Entity::monster` at the center of `rooms.last()` (the boss arena room; see dungeon.rs's `generate_boss_arena`, which always returns exactly two rooms — an entry room and the arena — with `rooms.last()` = the arena). If the boss is `RatKing`, it additionally scatters up to 6 `RatQueen` minions within a 5×5 box around the boss, filtered by `is_walkable` and non-overlap. No chests or NPCs spawn on boss floors — `spawn_floor_entities` returns immediately after `spawn_boss_floor`, skipping the normal-room and chest passes entirely.

**Normal floors**: two passes over `rooms.iter().skip(1)` — i.e. **room index 0 is deliberately excluded from all monster/NPC/chest spawning**. This is the room-selection convention for the player spawn: dungeon generation (`dungeon.rs`'s `try_generate`) sets `player_pos = rooms.first().map(|r| r.center())`, so the player always starts in `rooms[0]`, and `spawn_normal_rooms`/`spawn_chests` both skip that same room by starting their iteration at index 1. There's no explicit "is this the player's room" check by coordinate — the invariant is maintained purely by both sides agreeing that index 0 is special, which is fragile if room ordering logic in `dungeon.rs` ever changes (e.g. reordering or shuffling `rooms` after generation would silently break this).

  - `spawn_normal_rooms`: for each room (from index 1 on), checks the tile at the room's center. If it's one of the four special tile kinds (`Anvil/ShopCounter/Loom/HunterPost`), it spawns the matching profession NPC there and skips monster spawning for that room entirely (`continue`). Otherwise it spawns `rng.range(1,3)` monsters at uniformly random positions within the room's bounding box, rejecting positions that coincide with the player's spawn tile or an already-placed entity. Monster kind comes from `random_monster_for_floor(floor, rng)` (§3.2).
  - `spawn_chests` (skipped for boss floors): per room (again skipping room 0), a flat 30% chance (`rng.range(0,99) >= 30` rejects) gated additionally on room size (`w >= 4 && h >= 4`), places one chest with `rng.range(1,3)` loot items near — but not exactly at — the room center (offset by 1 tile inward to avoid overlapping an NPC that might occupy the exact center). Loot rolls: 40% weapon, 30% armor (cumulative to 70%), then a 50/50 split between potion and scroll for the remainder (`random_loot_item`, spawn.rs:122-135 — note the `rng.range(0,1)` call here consumes one RNG draw whether or not its result is used for the weapon/armor branches, meaning the RNG stream is not identical between branches; a minor determinism footgun if anyone ever wants to replay a fixed-seed run against a modified loot table).

`summon_near(cx, cy, kind, count, floor, game_map, entities, rng)` is a separate utility (used by boss/scroll effects, not the initial floor population) that tries up to 10 random offsets within a 7×7 box per requested summon, spawning on the first walkable, unoccupied tile found; returns the actual number spawned (may be less than `count` if the area is crowded).

## 5. RNG (`src/game/rng.rs`)

`Rng` is a from-scratch **xorshift64** generator — the module comment states this explicitly: "Simple xorshift64 RNG — no external dependency needed." It has one field, `state: u64`, and derives `Clone, Debug, Serialize, Deserialize`, meaning the *entire RNG stream state* round-trips through saves byte-for-byte (§7).

- `Rng::new(seed: u64)` — seeds with `seed`, except `0` is special-cased to `1` (xorshift is degenerate at an all-zero state, since XOR-shift of `0` is always `0`).
- `Rng::from_time()` — two implementations gated by `#[cfg(target_arch = "wasm32")]`: native uses nanoseconds since `UNIX_EPOCH`; web uses `js_sys::Math::random() * u64::MAX`. This is the only platform-dependent piece of the RNG.
- `next_u64(&mut self) -> u64` — the core xorshift step: `x ^= x<<13; x ^= x>>7; x ^= x<<17;`, updates and returns `state`.
- `range(min, max) -> i32` — **inclusive** on both ends (`[min, max]`), computed as `next_u64() % (max - min + 1) + min`. Returns `min` directly if `min >= max` (guards against a zero/negative-width range panicking on the modulo). Note this is the standard "modulo bias" approach (not a bias-corrected rejection sampler) — for the small ranges used throughout the game (mostly under a few hundred) the bias is negligible, but it's not statistically uniform in the strict sense.
- `choose<T>(slice) -> &T` — panics on an empty slice (`assert!`), otherwise `next_u64() % len` indexing.
- `shuffle<T>(slice)` — in-place Fisher–Yates using `next_u64() % (i+1)` for each swap partner.

### 5.1 One RNG, one stream — determinism scope

There is exactly one `Rng` instance in play at a time: `GameState::rng`, threaded by `&mut` reference into dungeon generation, monster/loot selection, combat rolls (crit chance, gold drop), NPC bounty/shop rolls, and summon placement. There is no separate "world-gen seed" vs. "combat seed" split — everything shares one sequential stream.

Practical determinism consequences:
- **Procgen is fully reproducible from a seed** in isolation (e.g. calling `generate_floor(floor, &mut Rng::new(seed))` twice yields the same map), *but* in actual play the same `Rng` also gets consumed by combat and shop interactions between floor generations, so replaying "the same seed" through real gameplay is only reproducible if input timing/choices are also identical — there's no per-subsystem seed isolation that would let you regenerate "just the dungeon" deterministically mid-run without affecting the combat RNG's position in the stream, or vice versa.
- **Save/load preserves the RNG's exact position** (§7), so a saved-and-reloaded game continues the *same* pseudorandom sequence rather than reseeding — this is intentional and important: reloading a save does not "reroll" anything; the next `rng.range(...)` call after a load produces exactly what it would have produced had the game never been closed.
- **Nothing in the reviewed code hashes or derives a display seed** the player can see or share (no "seed: 12345" shown anywhere in these files) — `from_time()` is the only seeding path found, so runs are not currently seed-selectable by the player.
- Combat rolls (crit chance in `calc_melee_damage`, gold drop variance, stat-on-levelup selection) and procgen (room placement, monster/loot choice) are **not** distinguished by any flag or separate generator — both are "just more calls to the same `rng`." This means changes to how often or in what order procgen consumes random numbers (e.g. tweaking `spawn_chests`) will shift the RNG stream's position going into subsequent combat, which is only observable as "different combat outcomes on the same nominal seed" if someone is trying to keep old seeds reproducible — there is no such requirement enforced anywhere.

## 6. Config (`src/game/config.rs`)

`Config` is a small, flat, `Default`-able struct with two groups of settings, all persisted as a single JSON blob (native: `<exe_dir>/saves/config.json`; web: `localStorage["nmd_config"]`) — separate from the save-slot files, and not versioned either.

**Graphics (CRT shader settings)**:
- `crt_enabled: bool`
- `crt_type: u8` — 0 = Classic, 1 = Flat, 2 = Curved (default `0`)
- `crt_vignette: u8` (0–100, default `50`) — corner darkening strength
- `crt_intensity: u8` (0–100, default `50`) — scanline/effect intensity
- `crt_curvature: u8` (0–100, default `50`) — barrel-distortion strength

**Sound**: `music_volume`, `sfx_volume`, `ambient_volume: u8` (all 0–100, defaults `80/80/60`).

The four CRT fields other than `crt_enabled` all carry `#[serde(default = "...")]` (`default_crt_type`, `default_crt_vignette`, `default_crt_intensity`, `default_crt_curvature`) — meaning these were added after `crt_enabled` shipped, and old `config.json` files missing them deserialize with the documented default rather than failing. `crt_enabled` and the three volume fields have no such attribute, i.e. they were present from the start (or at least predate this defaulting convention) and are required keys in the JSON — a config file missing `crt_enabled` would fail to deserialize (falling back to `Config::default()` via the `unwrap_or_default()` in `Config::load`, so this fails soft rather than crashing, but it silently discards every other setting in that file too).

Persistence:
- `Config::set_music_volume/set_sfx_volume/set_ambient_volume` clamp to `0..=100` via `clamp_vol` (only an upper clamp — `v.min(100)` — since `u8` already has a natural floor of `0`).
- Native `save()`/`load()`: `serde_json::to_string_pretty` / `from_str`, written to `saves/config.json` next to the executable, creating the directory if needed. `load()` returns `Config::default()` if the file doesn't exist or fails to parse (`unwrap_or_default()`), so corruption is silently masked rather than surfaced to the player.
- Web `save()`/`load()`: same JSON shape, stored under the single `localStorage` key `"nmd_config"` via `web_sys::Storage`.

Config is loaded once at startup and passed by `&mut Config` through the app/game loop; nothing in the reviewed files shows automatic periodic saving — callers presumably call `config.save()` explicitly after a settings-menu change (not verified here, out of scope).

## 7. Save system (`src/game/save.rs`)

### 7.1 Storage location

- **Native** (`#[cfg(not(target_arch = "wasm32"))]`): JSON files at `<directory containing the executable>/saves/slot_{1,2,3}.json` (1-based filenames for a 0-based `slot` parameter: `slot_path(slot)` appends `slot + 1`). `saves_dir()` derives the directory from `std::env::current_exe()`, falling back to `.` on any resolution failure.
- **Web** (`#[cfg(target_arch = "wasm32")]`): `window.local_storage()`, one key per slot: `"nmd_save_1"`, `"nmd_save_2"`, `"nmd_save_3"` (`slot_key`). Same JSON payload shape as native — the only difference is the storage backend, gated entirely by `#[cfg(target_arch = "wasm32")]` blocks within this same file (there is no separate web-specific save module; `save.rs` itself branches).

`MAX_SLOTS: usize = 3` is the sole source of truth for slot count, shared by both platforms.

### 7.2 `SaveData` — full field list

```rust
pub struct SaveData {
    pub character: Character,
    pub floor: u32,
    pub rng: Rng,
    pub potion_disguise: PotionDisguise,
    pub game_map: GameMap,
    pub dungeon_rooms: Vec<Room>,
    pub player_x: i32,
    pub player_y: i32,
    pub hp: i32,
    pub max_hp: i32,
    pub gold: u32,
    pub inventory: Inventory,
    pub turn: u32,
    pub entities: Vec<Entity>,
    pub bounty_target: Option<MonsterKind>,
    pub bounty_reward: u32,
    pub bounty_kills: u32,
    pub bounty_required: u32,
    pub messages: Vec<(String, SerColor)>,
    #[serde(default = "default_level")]   pub level: u32,      // default 1
    #[serde(default)]                     pub xp: u32,          // default 0
    #[serde(default = "default_xp_next")] pub xp_next: u32,     // default 20
    #[serde(default)]                     pub debris_warnings: Vec<(i32, i32, u8)>,
}
```

Field-by-field meaning:

| Field | Meaning |
|---|---|
| `character` | Full character sheet: name, age, class/subclass, six stats, optional talent (`chargen::data::Character`). This is where permanent character build data lives — `GameState` itself never owns a `Character`; it's threaded alongside it (§2.3). |
| `floor` | Current dungeon depth (1-based). Validated `>= 1` on load (see §7.4). |
| `rng` | The exact `Rng { state: u64 }` — see §5.1: loading resumes the identical pseudorandom sequence. |
| `potion_disguise` | The run's potion-color disguise mapping + identified flags, so identification progress survives a save. |
| `game_map` | The full tile grid for the current floor, including `explored` (fog-of-war memory) but **not** `visible` (see §7.5 — `visible` is `#[serde(skip)]` and is recomputed, not restored). |
| `dungeon_rooms` | The room list for the current floor (needed to keep room-based logic, e.g. NPC/bounty flavor text referencing zone name, working after reload — also structurally required since nothing regenerates rooms on load). |
| `player_x`, `player_y` | Player world position. |
| `hp`, `max_hp` | Player HP. |
| `gold` | Player currency. |
| `inventory` | Backpack (`Vec<Item>` + `backpack_cap`), equipped main/off hand, and 4-slot armor array. |
| `turn` | Monotonic turn counter. |
| `entities` | The entire per-floor entity vector, **including dead ones** (§2.2) — a save file literally contains every corpse and looted chest that ever existed on the current floor, since nothing is ever pruned. |
| `bounty_target` | Active bounty's `MonsterKind`, if any. |
| `bounty_reward`, `bounty_kills`, `bounty_required` | Bounty progress counters. |
| `messages` | The message log, serialized via the `SerColor` shim (§7.2.1) rather than the engine's own `Color` type directly. |
| `level`, `xp`, `xp_next` | Player level and XP progress — added after the initial format (see the `#[serde(default...)]` attributes) and backfilled with `1 / 0 / 20` for pre-leveling saves. |
| `debris_warnings` | Active boss hazard-tile warnings — also added later, defaults to empty. |

#### 7.2.1 `SerColor` — why messages don't serialize `Color` directly

`Color` (the engine's color type — `Rgb(u8,u8,u8)` plus a fixed set of named variants) is not used directly in `SaveData::messages`. Instead, `SerColor` is a small `Named(String) | Rgb(u8,u8,u8)` shim: `From<Color> for SerColor` turns named variants into their `Debug`-formatted name string (`format!("{:?}", other)`) and RGB variants into `Rgb(r,g,b)` directly; `From<SerColor> for Color` reverses this via a hardcoded string-match table (`"Black" => Color::Black`, …, falling back to `Color::Gray` for any unrecognized name). This means:
- If a named `Color` variant is ever renamed, its `{:?}` output changes, and **old saved messages using the old name silently become gray** on load (the fallback swallows the mismatch instead of erroring).
- This conversion applies only to the message log's color tags — every other `Color` field in the save graph (tile glyphs inside `GameMap`, entity colors, item colors, weapon/armor status colors) serializes `Color` directly via its own `Serialize`/`Deserialize` derive, not through `SerColor`. `SerColor` is purely a `messages`-log-specific historical workaround, not a general save-format color layer.

### 7.3 No schema version field — enums that are save-format-sensitive

**There is no version field anywhere in `SaveData`, `Config`, or any nested struct.** Compatibility is handled entirely, field-by-field, through serde's `#[serde(default...)]` attribute where someone remembered to add it (as seen on `level`/`xp`/`xp_next`/`debris_warnings` in `SaveData`, `ai_state`/`boss_lives` in `EnemyData`, and the four `crt_*` fields in `Config`). There is no top-level migration path, no "if version < N, patch the JSON" step, and no rejection of saves from a meaningfully different build beyond the two ad-hoc sanity checks in `load_game` (map dimensions non-zero, floor `>= 1` — see §7.4). This means:

- **Adding a new struct field is safe** as long as it carries `#[serde(default)]` (or a named default fn) — this is the pattern already established and should be followed for any future addition.
- **Renaming, removing, or reordering an existing field will break every existing save silently or loudly** depending on the specific change: renaming a field is a hard deserialize error (`serde_json::from_str` returns `Err`, surfaced to the player as a generic "Deserialize error: ..." string — see `load_game`); removing a field the same; reordering fields is harmless for a struct (`serde_json`'s default field-name-keyed map format doesn't care about order) but **is dangerous for enum variant identity in some serde configurations** — see below.
- **Any enum whose variant set, variant order, or variant names change is a save-breaking change**, because `serde_json`'s default enum representation encodes the variant *by name* (for the externally-tagged JSON representation serde derives by default, e.g. `"Rat"` or `{"Enemy": {...}}`), so renaming a variant is a hard break (old saves reference a name that no longer exists), while adding a *new* variant is safe (old saves simply never contained it), and reordering variants is safe under the default JSON representation used here (unlike bincode/postcard-style positional formats, where variant order encodes as an integer index and reordering silently reinterprets a save as the wrong variant — that failure mode does not currently apply here since the format is JSON, but would apply immediately if the project ever switched to a binary serde format without also adding explicit `#[serde(rename)]`/discriminant pinning).

The enums that appear, directly or nested, inside `SaveData` and are therefore save-format-sensitive:

- `MonsterKind` (`entity.rs`) — appears in `EnemyData.monster_kind`, `SaveData.bounty_target`. 23 variants across 4 conceptual groups (sewer/mines/necropolis/bosses) plus `RatQueen`.
- `EntityKind` (`entity.rs`) — `Enemy | Npc | Chest`, the tag on every `Entity` in `SaveData.entities`.
- `NpcProfession` (`npc.rs`) — `Blacksmith | Seamstress | Merchant | Hunter`, inside `NpcData.profession`.
- `Talent` (`chargen/data.rs`) — 6 variants, inside `Character.talent`.
- `Class`, `Subclass` (`chargen/data.rs`) — inside `Character`.
- `WeaponKind`, `WeaponType`, `Grip`, `Status` (`item.rs`) — inside every `Item.weapon` (`WeaponStats`), which appears throughout `Inventory` (backpack, main/off hand) and `ChestData.items`.
- `Material` (`item.rs`) — 20 variants across 5 tier-groups; inside `WeaponStats.material` and `ArmorStats.material` (armor.rs). This is the single largest enum in the save graph and the one most likely to be extended (new materials) — extension is safe, renaming any existing variant is not.
- `ArmorClass`, `ArmorSlot` (`armor.rs`) — inside `ArmorStats`, itself inside every `Item.armor`.
- `PotionKind`, `ScrollKind` (`potion.rs`) — inside `Consumable`, itself inside every `Item.consumable`, and `PotionKind` additionally indexes the fixed-size `PotionDisguise.mapping`/`identified` arrays by `kind as usize` — so `PotionKind`'s variant *order* also matters here independent of serde: `PotionDisguise` is saved as two `[usize; 8]`/`[bool; 8]` arrays keyed by enum discriminant, so **reordering `PotionKind`'s variants changes what each saved slot means**, silently reassigning identification progress to the wrong potion kind. (`ScrollKind` has no equivalent positional-array dependency in the reviewed code.)
- `EquipSlot` (`inventory.rs`) — not actually stored anywhere inside `Inventory` itself (armor slot is `usize` inside a fixed `[Option<Item>; 4]` array, keyed by `ArmorSlot as usize` at equip time, not by `EquipSlot`); included here for completeness since it's serde-derived but it does not currently appear as a field type anywhere in `SaveData`'s reachable graph.
- `GameMode` — explicitly **not** save-format-sensitive: it has no `Serialize`/`Deserialize` derive at all and is never part of `SaveData`. Safe to freely add/remove/reorder variants.

**Practical guidance for future changes**: never rename or delete a variant of any enum in the list above without a migration step (there currently is none to hook into — one would have to be built, e.g. a manual `serde_json::Value` pre-pass in `load_game` before typed deserialization, mirroring what `list_slots` already does for its lightweight header read). Adding new variants at the end (or anywhere, for JSON) is safe. Any change to `PotionKind`'s variant *order or count* specifically requires also checking `PotionDisguise`'s fixed-size arrays, since that's a positional dependency serde's derive doesn't protect against.

### 7.4 Load-time validation

`load_game` (native and web versions, functionally identical) performs exactly two sanity checks after successful deserialization, both returning `Err(String)` (not a panic) on failure:
1. `data.game_map.width == 0 || data.game_map.height == 0` → `"Corrupt save: invalid map dimensions"`.
2. `data.floor == 0` → `"Corrupt save: floor must be >= 1"`.

These catch gross corruption (e.g. a truncated/zeroed file) but do nothing to validate internal consistency (e.g. `player_x/y` outside map bounds, `entities` referencing out-of-range coordinates, `hp > max_hp`, or a `bounty_kills > bounty_required`). Any deeper corruption either surfaces later as a panic/logic bug during play, or is silently tolerated by whatever code happens to touch it.

### 7.5 The `visible` field is deliberately not restored from disk

`GameMap.visible: Vec<bool>` carries `#[serde(skip)]` (`map/tile.rs:203`) — it is never written to the save file at all (skipped on serialize, and reconstructed as `Vec::default()` i.e. empty on deserialize). Both `load_game` implementations immediately patch this up:
```rust
let n = (data.game_map.width * data.game_map.height) as usize;
data.game_map.visible = vec![false; n];
```
This is necessary because a deserialized `GameMap` would otherwise have `visible` sized `0`, and any subsequent index into it (e.g. `is_visible`) would panic. `explored` (the persistent fog-of-war memory), by contrast, *is* serialized normally — it has no `#[serde(skip)]` — since "what the player has ever seen" is meaningful to keep across a reload, whereas "what's lit up on the current turn" is a per-frame FOV computation result (`compute_fov`) that gets recomputed the moment the loaded game starts rendering anyway.

### 7.6 `list_slots` / `has_any_save` / `delete_all_saves`

`list_slots()` deliberately avoids fully deserializing `SaveData` (which would require parsing the entire map/entity graph just to show a menu row) — it instead parses into a generic `serde_json::Value` and plucks `character.name`, `floor`, and `turn` directly via untyped `.get(...)` calls, then derives `zone` from `floor` via `DungeonZone::from_floor`. Any of these four `.get()`/`.as_str()`/`.as_u64()` calls returning `None` (e.g. a save file that's valid JSON but missing/mistyped one of these keys) makes the whole slot silently show as empty (`None`) in the returned `Vec<Option<SlotInfo>>` — there's no distinction in the UI between "no save in this slot" and "a save exists but its header is unreadable."

`has_any_save()` — `true` if any of the 3 slot files/keys exist, used to decide whether to show a "Continue" option on the main menu.

`delete_all_saves()` — unconditionally removes/clears all `MAX_SLOTS` files/keys, ignoring errors (`let _ = ...`). This is the permadeath wipe called from `GameState::player_died()` (§2.4) — death erases *every* slot, not just the one being played.

## 8. Gotchas

### 8.1 `active_slot` must be set explicitly by every caller of `from_save`

`GameState::from_save` unconditionally sets `active_slot: 0` (state.rs:310) regardless of which slot was actually loaded — `SaveData` has no slot-number field of its own (the slot is a filesystem/localStorage-key concept external to the save payload, not part of the game state). This means `from_save` alone produces a `GameState` that thinks it's slot 0 even if it was loaded from slot 3.

As of this writing, both call sites correctly patch this up immediately after construction:
- Native, `src/app.rs:305-308`:
  ```rust
  let mut gs = GameState::from_save(save);
  gs.active_slot = slot;
  ```
- Web, `src/web.rs:173-175`: identical pattern.

This is correct *today*, but it is a convention enforced by every caller remembering to do it, not by the type system — nothing prevents a future third call site (e.g. a debug/dev harness, a quickload shortcut, or a test) from calling `GameState::from_save(save)` and forgetting the follow-up assignment, silently causing "Save & Quit" (`app.rs:1077-1098`, `ConfirmQuit` mode, option 0) to write back to slot 0 instead of the slot the player actually loaded from. Any new load path must replicate the `gs.active_slot = slot` line, or `from_save` should be changed to take `slot` as a parameter to make the omission impossible.

### 8.2 XP/leveling formula has no upper bound

`GameState::award_xp` (state.rs:389-425):
```rust
self.xp += reward;
while self.xp >= self.xp_next {
    self.xp -= self.xp_next;
    self.level += 1;
    self.max_hp += 3;
    self.hp = self.max_hp;              // full heal on every level-up
    self.xp_next = (self.xp_next * 3) / 2;   // ×1.5 per level, integer division
    // + one random stat +1, chosen uniformly from the 6 stats via rng.range(0,5)
}
```
Starting `xp_next = 20` (both in `GameState::new` and via `default_xp_next()` in `SaveData`). Both `xp`, `xp_next`, and `level` are plain `u32` with no cap, no diminishing returns curve, and no design-imposed maximum level. The `while` loop correctly handles multi-level gains from a single large XP reward (e.g. a boss kill granting `100` XP could jump multiple levels if `xp_next` is small), but nothing stops `level` from climbing indefinitely with enough grinding — the `u32` type itself is the only ceiling (which is effectively unreachable in practice). Any future balancing work that wants a level cap needs to add that check explicitly; it does not exist today.

Note also that `xp_next` growing by `*3/2` each level (integer-truncated) means the growth curve is not perfectly geometric — small early values of `xp_next` will round down repeatedly, slightly compressing early-game leveling relative to a true ×1.5 exponential.

### 8.3 Bounty completion matches by display name, not by enum equality

`check_bounty_kill` (state.rs:367-386):
```rust
let Some(target_kind) = self.bounty_target else { return };
if entity.name() != target_kind.name() { return; }
```
Despite `bounty_target: Option<MonsterKind>` and `entity.kind` (for enemies) also carrying an `Option<MonsterKind>` (`EnemyData.monster_kind`), the match is done by comparing `Entity::name()` (a plain `&str`, which for `EntityKind::Enemy` is `EnemyData.name` — the enemy's *display name string*, set once at spawn time from `MonsterKind::name()`) against `target_kind.name()` (also a `&str`). This works correctly today because `Entity::monster(...)` always sets the enemy's `name` field from `kind.name()` at construction time, so the two strings are guaranteed identical for any entity actually created via that constructor. But it is a string-equality check, not a `MonsterKind == MonsterKind` check, so:
- Any code path that constructs an enemy with a custom name via the lower-level `Entity::enemy(...)` constructor (bypassing `Entity::monster`) and *also* sets `monster_kind` inconsistently with that custom name would silently fail to match a bounty for that kind (or match a name-only enemy that has no real `monster_kind` set at all).
- The check would be more robust as `entity's monster_kind == Some(target_kind)`, which is available (`EnemyData.monster_kind`) but unused here.
- This is a real behavioral gotcha to know about if adding renamed/elite/unique variants of existing monsters in the future — giving a `Rat` a custom display name like `"Elite Rat"` while keeping `monster_kind: Some(MonsterKind::Rat)` would make it stop counting toward a `Rat` bounty, purely because of the name-string mismatch, even though the "real" monster kind matches.

### 8.4 `SaveData` and `Config` share no versioning or migration infrastructure

Reiterating §7.3/§7.4 as an actionable summary: this codebase's entire backward-compatibility story is per-field `#[serde(default)]` attributes, applied inconsistently (present on some structs' newer fields, absent — because unnecessary so far — everywhere else). There is no `schema_version: u32` field on `SaveData` or `Config`, no migration function, and no build-number/game-version stamp saved alongside the data. Before making any of the following changes, add an explicit migration step (even a manual `serde_json::Value` patch-up in `load_game`, following the existing pattern in `list_slots`) rather than relying on serde defaults alone:
- Removing or renaming any field.
- Removing, renaming, or reordering any enum variant listed in §7.3 (especially `PotionKind`, which has an additional positional-array dependency beyond serde itself).
- Changing a field's type (e.g. `u32` → `u64` for `xp`/`turn` is safe via JSON's untyped number representation, but `u32` → `i32` or similar signedness/representation changes are not guaranteed safe with `serde_json`'s number handling in all cases).

### 8.5 `entities` accumulates indefinitely within a floor; save files grow with it

Since dead entities (§2.2) and looted chests are never removed, a save made after a long, combat-heavy floor visit contains every corpse and every emptied chest that ever existed there, serialized in full (`EntityKind`, position, name string, etc. per entry). This is not a correctness bug — `alive: false` entries are filtered out everywhere they matter — but it does mean save file size scales with "how much happened on the current floor," not with "how much is currently present," and a pathological case (killing hundreds of summoned `RatQueen` minions, say) could bloat a save noticeably relative to a freshly generated floor of the same kind.

### 8.6 `messages` log has no persisted cap

`SaveData.messages: Vec<(String, SerColor)>` is saved and restored in full; nothing in `state.rs`/`save.rs` truncates it. If the in-game UI layer caps the *displayed* log length but doesn't correspondingly truncate the underlying `Vec` (not verified here — out of scope), a very long play session could accumulate an ever-growing message log inside every subsequent save. Worth checking the drawing/UI code before assuming this is bounded.

### 8.7 Player has no `Entity` — anything iterating `entities` to "find all combatants" must special-case the player

Because the player is tracked via loose `GameState` fields rather than an `Entity`, any new feature that wants a uniform "all combat participants" view (e.g. an AoE effect, a global status-effect system, a minimap of all creatures) must remember to combine `entities.iter().filter(|e| e.alive)` with the player's own `player_x/y/hp` fields explicitly — there is no single collection that already includes both.
