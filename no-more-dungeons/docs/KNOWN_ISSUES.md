# Known Issues & Audit Status

This tracks the state of the full code audit performed on 2026-08-18, split into
what's fixed, what's queued as a separate task, and what's still open design debt.
It exists so future work doesn't rediscover the same findings from scratch. For deep
detail on any open item, follow the link into the relevant subsystem doc.

## Fixed in this pass

All eight verified against `cargo check --lib` on both the native and
`wasm32-unknown-unknown` targets.

| # | Issue | Where |
|---|---|---|
| 1 | Barbarian special attack (WarHammer/DualAxe/Mace) called `enemy_turn` itself *and* let the generic post-key `if gs.turn > old_turn` check call it again, giving enemies two turns per player turn. | `src/app.rs` (`handle_special_attack_q`), `src/game/combat.rs` (`execute_barbarian_sweep`) |
| 2 | `tick_projectile` incremented `gs.projectile.step` before checking wall-collision/arrow-interception, so the tile immediately next to the shooter (`path[0]`) was never checked — projectiles could pass through an adjacent wall or ignore an adjacent enemy for interception. | `src/game/combat.rs` (`tick_projectile`) |
| 3 | `Inventory::equip_main` pushed the displaced main-hand (and off-hand, on a two-handed swap) item(s) back into the backpack with no capacity check, unlike every other equip/unequip method — could push the backpack one slot over `backpack_cap` and soft-lock item pickup until manually fixed. Now returns `bool` and refuses the swap (no state change) if it would overflow. | `src/game/inventory.rs` (`equip_main`), call site in `src/app.rs` |
| 4 | Custom-class stat allocation floored decrements at `val > 4`, but `Stats::base()` starts every stat at 2 — a point spent raising a stat from 2→3 or 3→4 could never be undone. Floor corrected to `val > 2` (both the logic and the arrow-hint rendering). **Superseded 2026-08-23**: `Class::Custom` and the whole interactive Stats step were removed outright (see "Removed" section below), so this code path no longer exists — kept here only as a historical record. | `src/game/chargen/state.rs` (`handle_stats`), `src/game/chargen/draw.rs` |
| 5 | The WASM build's `AudioContext` was created suspended (per browser autoplay policy) and the click handler meant to resume it was a no-op — music/SFX likely never played in Chrome/Edge. Added `AudioEngine::resume()` and wired it into the click listener. | `src/engine/web_audio.rs`, `src/web.rs` |
| 6 | `web.rs`'s `start_game` never set `gs.active_slot` when loading a save (native's equivalent path did), so "Save & Quit" after loading slot 2/3 in the browser would silently overwrite slot 1 instead. `start_game` now takes `Option<(usize, SaveData)>` and sets `active_slot`, mirroring native. | `src/web.rs` |
| 7 | `fire_projectile`'s broken-weapon check ran *after* the Cleric Staff self-heal branch, so a broken Staff could still self-heal for free indefinitely, bypassing the Blacksmith repair economy. The broken-weapon check now runs first. | `src/game/combat.rs` (`fire_projectile`) |
| 8 | `execute_barbarian_sweep` never checked `w.is_broken()`, unlike every other melee attack path (`execute_melee_attack`, which `execute_knight_line`/`execute_assassin_triple` both route through) and unlike the ranged/magic path (issue #7) — a broken WarHammer/DualAxe/Mace could still be used for a full-damage sweep. Added the same broken-weapon guard `execute_melee_attack` uses. | `src/game/combat.rs` (`execute_barbarian_sweep`) |

## Fixed in a follow-up pass

Verified correctness bugs pulled out of the design-debt list below (as opposed to
the refactors/architecture items, which are intentionally left alone). Also verified
against `cargo check --lib` on both targets.

| # | Issue | Where |
|---|---|---|
| 9 | `xp_next` grew via `(xp_next * 3) / 2` with no cap — could overflow `u32` (panic in debug, wrap in release) after enough level-ups in one very long run. Now uses `saturating_mul`. | `src/game/state.rs` (`award_xp`) |
| 10 | Falling debris printed "Debris hits {}!" for an enemy standing on the tile but never actually damaged it — only the player took real damage. Debris now damages the enemy the same way it damages the player (flat, no defense mitigation) and routes through the normal kill/XP/gold/boss-death handling on death. | `src/game/ai.rs` (`tick_debris`, now takes `character`/`audio` to do this) |
| 11 | `entity_blocks` was bounded by `entity_count`, a snapshot taken at the start of `enemy_turn` — so entities summoned mid-turn (e.g. the Rat King's rats) were invisible to that turn's remaining movement/blocking checks and could end up sharing a tile with another mover. `entity_blocks` now always checks against the live `gs.entities.len()`; the outer per-turn action loop still uses the snapshot (intentionally — freshly summoned entities shouldn't also get to act the turn they spawn). | `src/game/ai.rs` (`entity_blocks` and its call sites) |
| 12 | `PotionKind::Decay` always degraded the equipped *weapon* specifically, never armor, never random, despite being documented as damaging "a random equipment piece." It now picks uniformly at random among whichever equipment pieces (main-hand weapon, or any of the 4 armor slots) are actually equipped. Separately, `Item.name`/`Item.color` were never regenerated after a status-mutating effect like this, so a corroded item's displayed name/rarity could drift from its real stats — added `Item::refresh_name()` (rebuilds name/color from current material+status, mirroring `make_weapon`/`make_armor`'s own logic) and call it after Decay's status change. | `src/game/consumable.rs` (`use_potion`, `PotionKind::Decay`), `src/game/item.rs` (new `Item::refresh_name`) |
| 13 | Bounty-kill completion compared `entity.name() != target_kind.name()` (display-name strings) instead of comparing `MonsterKind` directly — worked only because names happen to be derived mechanically from the enum today, and would silently stop matching the moment any per-instance naming (elites, uniques, localization) was added. Now compares `ed.monster_kind == Some(target_kind)` directly. | `src/game/state.rs` (`check_bounty_kill`) |
| 14 | Discord Rich Presence's "Level" field was hardcoded to `1` at all three call sites (game start on both platforms, and on every zone transition) instead of reflecting `gs.level`. | `src/app.rs`, `src/web.rs`, `src/game/action.rs` |
| 15 | `ArmorStats::take_wear` re-reported "just broke" (`true`) on every subsequent hit to an already-broken piece (even for `amount == 0`), unlike `WeaponStats::take_wear`, which already guarded against this. Added the same early-return guard. | `src/game/armor.rs` (`take_wear`) |

## Removed features (deliberate, not bugs)

- **`Class::Custom` and interactive stat allocation, removed 2026-08-23.**
  Character creation is now Class → Subclass → Talent only; every character's
  stats come from the chosen subclass's recommended spread
  (`Subclass::recommended_stats`). Removed along with it: `Step::Stats`,
  `ChargenState::handle_stats`/`draw_stats`, `stat_cursor`, `remaining_points()`,
  `Stats::total_bonus()`, and the `BONUS_POINTS` constant. See
  [`docs/UI_AND_MENUS.md`](UI_AND_MENUS.md#31-flow-overview) for the current flow.
  **Save compatibility:** `Class` is `Serialize`/`Deserialize` and stored in
  `SaveData` with no schema version (see the architectural item below) — any
  existing save with a `Class::Custom` character will now fail to deserialize
  outright rather than load with a wrong/default class. There is no migration
  for this, consistent with every other save-breaking enum change in this
  project.

## Investigated and found to be a non-issue

- **`equip_armor`'s missing capacity precheck** (originally flagged alongside issue
  #3 as looking like the same bug). On closer inspection this one doesn't actually
  reproduce: `equip_armor` always removes exactly one item from the backpack and,
  at most, pushes back exactly one displaced item (the armor previously in that
  same slot — there's only one slot involved, unlike `equip_main`'s two-handed case
  which could displace both a main-hand *and* an off-hand item after removing only
  one). The net length change is always `0` or `-1`, so it cannot push the backpack
  past `backpack_cap` regardless of how full it already is. No fix was needed or
  applied. See [`docs/ITEMS_AND_INVENTORY.md`](ITEMS_AND_INVENTORY.md) if this
  reasoning needs to be re-verified after future changes to `equip_armor`.

## Still open — architectural decisions (not simple fixes)

- **Two disconnected dungeon-generation systems.** `game/dungeon.rs` is what the
  live game actually uses; `game/map/{procgen,loader,definition}.rs` is a
  hand-authored PNG/JSON map pipeline with zero callers anywhere in the running
  game — confirmed dead code, not just unused-but-reachable. Its `Tile.interaction`
  and `Tile.material` fields are populated by the (dead) loader but never read by
  any gameplay code; stairs, NPCs, etc. are detected via direct `TileKind` matching
  instead. Decide whether to finish wiring the loader in (and if so, connect
  `Interaction` to gameplay) or delete the subsystem outright before building
  further on either model — otherwise future map/tile work risks being split across
  two incompatible systems. Full detail, including the specific bugs already present
  in the dormant pipeline (a `u32` underflow in room placement, no guaranteed-spawn
  fallback), is in [`docs/MAP_AND_DUNGEON.md`](MAP_AND_DUNGEON.md).
  `MAP_FORMAT.md` at the repo root now carries a banner pointing here.
- **Native and web orchestration loops are hand-duplicated.** `app.rs` and `web.rs`
  independently implement the same phase flow (menu → chargen → game), and the
  splash screen exists only on native. This isn't wrong, but every future change to
  the phase flow has to be made twice, and the two just-fixed web-only bugs (#5, #6
  above) are a direct symptom of that duplication. See the parity table in
  [`docs/APP_AND_MAIN_LOOP.md`](APP_AND_MAIN_LOOP.md#native-vs-wasm-parity).

## Still open — design debt (lower urgency, documented for awareness)

Grouped by subsystem doc. None of these are actively breaking gameplay today; they're
the things most likely to cost time once new features start landing nearby.

**Engine** ([`docs/ENGINE.md`](ENGINE.md)): CRT LUT is rebuilt on every resize event
(can stutter during a resize-drag); window/surface creation failures are swallowed
silently with no diagnostic; `KeyMap`/`Action` types exist but aren't actually wired
into the running input path.

**App orchestration** ([`docs/APP_AND_MAIN_LOOP.md`](APP_AND_MAIN_LOOP.md)):
`handle_game_key` is a single ~650-line function covering all `GameMode` variants;
the death-check-after-`enemy_turn` pattern is duplicated at every call site instead
of centralized; `MeleeGrid` and `SpecialMeleeGrid` cursor-clamping logic is
duplicated with the special-grid version hardcoding a range of `1` instead of
reusing `gs.melee_range`.

**Game state & saves** ([`docs/GAME_STATE_AND_SAVES.md`](GAME_STATE_AND_SAVES.md)):
no schema-version field in `SaveData` — any future rename/removal of a
save-relevant enum variant breaks old saves with no migration path; a corrupted
save is indistinguishable from an empty slot in the load-game UI.

**Combat & AI** ([`docs/COMBAT_AND_AI.md`](COMBAT_AND_AI.md)): the Rat Queen's AI
goes permanently inert if no living Rat King is found via linear scan (a coupling
between two monster kinds that's easy to break while editing either); the
Necromancer's ranged attack applies damage directly, bypassing the dodge/defense
pipeline every other attack uses; an O(n²) self-index lookup is used just to
exclude a projectile's own target from arrow-interception checks; balance constants
(crit chances, dodge cap, debris damage range, etc.) are inlined as magic numbers
rather than centralized — worth gathering before the "new combat system" rewrite
implied by recent commit history.

**Items & inventory** ([`docs/ITEMS_AND_INVENTORY.md`](ITEMS_AND_INVENTORY.md)):
`Item` models weapon/armor/consumable as three independent `Option` fields rather
than a sum type, so nothing prevents constructing an item with more than one kind
set; `scaling_stat` is an untyped `usize` index into a character's 6 stats rather
than an enum; `floor_to_material_tier`/rarity-roll logic is duplicated near-verbatim
between `item.rs` and `armor.rs`; `off_hand` has no equip/unequip path anywhere in
the code (dead field, or an unfinished shields/dual-wield feature); there's no
item-stacking model, so every consumable takes a full backpack slot.

**Maps & dungeons** ([`docs/MAP_AND_DUNGEON.md`](MAP_AND_DUNGEON.md)): beyond the
two-systems issue above, the *live* generator's room-placement subtraction has the
same shape of `u32` underflow risk if a future zone preset uses a smaller map width
or larger max room size than today's hardcoded values; solidity/opacity logic is
implemented twice (once against `TileKind`, once against the dormant `TileDef`);
an unrecognized tile-kind string in loaded JSON silently falls back to `Void`
instead of erroring.

**UI & menus** ([`docs/UI_AND_MENUS.md`](UI_AND_MENUS.md)): scroll-window math for
lists is implemented three times (`draw_scrolled_rows` plus two hand-rolled copies);
the "broken/durability" display format is duplicated across four draw functions;
there's no shared row/list widget across the menu/chargen/game draw modules, so
every new screen re-derives its own layout constants; the animation system's
sentinel-coordinate marker cells (`BossEntrance`/`ZoneTransition`) are dead
computation — the actual boss/zone banner text is drawn through a separate,
unrelated code path.
