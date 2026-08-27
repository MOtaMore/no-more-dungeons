# No More Dungeons — Documentation

Technical reference documentation for the codebase, written directly from reading
the current source. Ignore the sibling `legacy/` directory; it's an old,
unrelated version of the project.

> **2026-08-27:** the dormant hand-authored PNG/JSON map pipeline this set of
> docs used to describe as "dead but present" (`game/map/{procgen,loader,
> definition}.rs`, and the root-level `MAP_FORMAT.md` that documented its
> format) has been deleted outright — see
> [`KNOWN_ISSUES.md`](KNOWN_ISSUES.md). `MAP_AND_DUNGEON.md` below is kept
> as-is for historical reference; treat its §4/§5 material on that pipeline as
> describing code that no longer exists.

Start here if you're new to this codebase:

1. **[ARCHITECTURE.md](ARCHITECTURE.md)** — how the pieces fit together: crate
   shape, the three layers (orchestration / game logic / engine), one turn's data
   flow end to end, and the two structural things worth knowing before you write
   code (the dead map-generation system, and the native/web loop duplication).
2. **[BUILD_AND_RUN.md](BUILD_AND_RUN.md)** — toolchain requirements, native build,
   WASM build (including the `wasm-bindgen-cli` version-matching gotcha), local
   serving, where save files live, and how to code-sign the `.exe` so Windows
   SmartScreen/Defender stops flagging it.
3. **[KNOWN_ISSUES.md](KNOWN_ISSUES.md)** — full status of the 2026-08-18 audit:
   what's fixed, what's queued as follow-up tasks, and what's open design debt —
   organized by subsystem with links into the docs below.
4. **[LORE.md](LORE.md)** *(en español)* — a full game-content recap: classes/
   subclasses/talents, the bestiary, NPCs & shops, zones & dungeon progression,
   items/equipment, and core mechanics (turn system, combat formulas, leveling,
   economy, saves). Written in Spanish for the developer's own reference; also
   flags places where an in-game description text doesn't match what the code
   actually does.

## Subsystem references

| Doc | Covers |
|---|---|
| [ENGINE.md](ENGINE.md) | Glyph/color/viewport/font primitives, the `Terminal` + `Renderer` (incl. CRT post-processing), native (`winit`/`softbuffer`) vs. web (`canvas`) windowing, native (`rodio`) vs. web (Web Audio API) audio backends, input/keymap. |
| [APP_AND_MAIN_LOOP.md](APP_AND_MAIN_LOOP.md) | Program entry points, the native splash→menu→chargen→game loop, the web `Phase` state machine, `GameMode` and key dispatch, native/web parity table. |
| [GAME_STATE_AND_SAVES.md](GAME_STATE_AND_SAVES.md) | `GameState`, the entity model (`Entity`, `EntityKind`, `MonsterKind`, NPCs), spawning, RNG, config persistence, and the full `SaveData` schema. |
| [COMBAT_AND_AI.md](COMBAT_AND_AI.md) | Turn flow, melee/ranged/magic combat and class specials, targeting, per-monster-kind enemy AI, balance constants. |
| [ITEMS_AND_INVENTORY.md](ITEMS_AND_INVENTORY.md) | The `Item`/`WeaponStats`/`ArmorStats` model, materials/rarity/durability, potions/scrolls, the `Inventory` equip/unequip API. |
| [MAP_AND_DUNGEON.md](MAP_AND_DUNGEON.md) | The tile model, the live BSP dungeon generator, and the dormant hand-authored PNG/JSON map pipeline. |
| [UI_AND_MENUS.md](UI_AND_MENUS.md) | Main menu & settings, character creation flow, in-game HUD/overlays, the animation queue, Discord Rich Presence. |

## Keeping these current

These docs describe the codebase as of the bug-fix pass on 2026-08-18 (see
`KNOWN_ISSUES.md` for exactly what changed that day). They are not auto-generated
and will drift as the code changes — when you make a change that contradicts
something written here, update the relevant doc in the same change rather than
leaving it stale (this project already has one cautionary tale of that: the old
root-level `.md` files this documentation set replaces).
