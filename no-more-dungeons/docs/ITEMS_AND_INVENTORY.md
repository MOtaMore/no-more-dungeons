# Items, Equipment & Inventory

## 1. Purpose & Scope

This document describes the item, equipment, and inventory systems as implemented in:

- `src/game/item.rs` — the `Item` model, weapon stats, `Material`, `Status` (rarity), and weapon/loot generation.
- `src/game/armor.rs` — the armor model (`ArmorStats`, `ArmorClass`, `ArmorSlot`) and armor loot generation.
- `src/game/consumable.rs` — the effect handlers for potions and scrolls (what actually happens when one is used).
- `src/game/potion.rs` — the `PotionKind`/`ScrollKind` enums, the potion color-disguise mechanic, and consumable loot generation.
- `src/game/inventory.rs` — the `Inventory` struct: backpack storage and equip/unequip logic for weapons and armor.

It is written directly from the current source (not from older design docs) and is intended as a reference for a developer resuming work on this codebase. Where the implementation has quirks, duplication, or unfinished paths, they are called out explicitly in section 7 ("Gotchas") and inline where relevant, rather than silently smoothed over.

Related but out of scope here: combat resolution (`src/game/combat.rs`), which *consumes* `WeaponStats`/`ArmorStats` to compute hit outcomes, and shop/crafting systems that reference `Material::is_repairable()` and durability — these are mentioned only where they clarify how the item model is used.

---

## 2. The `Item` Model (`item.rs`)

### 2.1 Struct shape

```rust
pub struct Item {
    pub name: String,
    pub description: String,
    pub glyph: char,
    pub color: Color,
    pub weapon: Option<WeaponStats>,
    pub armor: Option<ArmorStats>,
    pub consumable: Option<Consumable>,
}
```

(`item.rs:346-355`)

`Item` is **not** a sum type / tagged enum over "kind of item." Instead it is a single struct carrying three independent `Option` fields — `weapon`, `armor`, and `consumable` — plus a `Consumable` enum (`Consumable::Potion(PotionKind)` / `Consumable::Scroll(ScrollKind)`, defined in `potion.rs`) inside the `consumable` slot. Every code path that constructs an `Item` today sets **at most one** of these three fields (`make_weapon` sets only `weapon`, `make_armor` sets only `armor`, `consumable_item` sets only `consumable`), so in practice every `Item` in the game is exactly one kind.

**What this means in practice:** nothing in the type system enforces that invariant. There is no constructor-time check, no `debug_assert!`, and no validation anywhere that rejects an `Item` with e.g. both `weapon` and `armor` set (a "sword that is also a helmet"), or with all three fields `None` (a completely inert item with a name and glyph but no behavior). Any code that reads `item.weapon.is_some()` to decide "is this a weapon" will silently treat such a malformed item as a weapon and ignore its `armor`/`consumable` payload (or vice versa depending on which field is checked first). This is a modeling choice already in place — refactoring it into a proper enum (`ItemKind::Weapon(WeaponStats) | Armor(ArmorStats) | Consumable(Consumable)`) is a reasonable future cleanup, but is not something this document assumes should happen; it's flagged here so a future contributor doesn't assume the type system is protecting them from constructing an invalid item, and knows to add explicit validation if third-party or save-file-loaded items become a concern (all of `Item`'s fields derive `Serialize`/`Deserialize`, so a hand-edited or corrupted save file could produce exactly this kind of malformed item).

### 2.2 `Material` — class-specific quality tiers

`Material` (`item.rs:157-183`) is a flat 20-variant enum, organized into five groups of four tiers each (T1→T4):

| Group | T1 | T2 | T3 | T4 | Used by |
|---|---|---|---|---|---|
| Warrior (metal) | `Copper` | `Bronze` | `Iron` | `Steel` | Melee weapons **and** Plate armor |
| Archer weapon (wood) | `Manzano` | `Roble` | `Pino` | `Abeto` | Ranged weapons |
| Archer armor (leather) | `CueroOveja` | `CueroCapra` | `CueroVaca` | `CueroOso` | Leather armor |
| Mage weapon (script) | `PapelTrapos` | `Pergamino` | `Vitrela` | `Papiro` | Magic weapons |
| Mage armor (fabric) | `Lana` | `Lino` | `Seda` | `Terciopelo` | Cloth armor |

Note that the *warrior* group is shared between melee weapons and Plate armor — there's no separate "Plate T1..T4" material set; `Material::Iron` means the same enum variant whether it's on a sword or a breastplate. The other four groups are each used by exactly one equipment category.

Each `Material` exposes:

- `tier() -> usize` — 0..3, looked up by matching the variant (`item.rs:187-201`). This is the *only* place tier membership is encoded; there is no `#[repr]` trick or numeric backing, so adding a new material means manually slotting it into this match (and the two similar multiplier matches below).
- `damage_mult() -> f32` — T1=1.0, T2=1.5, T3=2.0, T4=2.7 (`item.rs:204-211`). Despite the name, this multiplier is reused for armor *defense* too (see §4).
- `durability_mult() -> f32` — T1=1.0, T2=1.6, T3=2.4, T4=3.2 (`item.rs:213-221`).
- `price_mult() -> f32` — T1=1.0, T2=2.5, T3=6.0, T4=15.0 (`item.rs:223-231`).
- `name() -> &'static str` — display name (English, despite the Spanish variant names like `Manzano`, `CueroOveja`; the doc comment above the enum calls this a "Spanish display name" but the strings returned are English, e.g. `Material::Manzano => "Apple Wood"`).
- `is_repairable() -> bool` — `tier() >= 2`, i.e. T3/T4 materials are repairable, T1/T2 are not (`item.rs:259-262`). See §7 for where this is actually consulted (it is *not* dead code, despite looking disconnected from the rest of `item.rs`).
- `is_warrior()` / `is_magical()` — convenience predicates used for class-affinity checks (e.g. `WeaponStats::class_affinity` checks `material.is_magical()` for the Cleric subclass at `item.rs:481`).

### 2.3 `Status` — rarity

`Status` (`item.rs:280-289`) is a 4-value rarity enum: `Common`, `Rare`, `Handcrafted`, `Unique`. It carries its own independent multiplier set, applied *on top of* the material multipliers:

| Status | damage_mult | durability_mult | price_mult | color |
|---|---|---|---|---|
| Common | 1.0 | 1.0 | 1.0 | Gray |
| Rare | 1.15 | 1.2 | 2.0 | Cyan |
| Handcrafted | 1.25 | 1.6 | 3.5 | DarkYellow |
| Unique | 1.5 | 2.0 | 10.0 | Magenta |

(`item.rs:310-329`). `Status::from_name(&str)` (`item.rs:331-339`) does case-insensitive parsing from a string, used presumably by debug/dev tooling or save-file migration; there's no corresponding `Material::from_name`.

### 2.4 Durability / wear mechanics

Both `WeaponStats` and `ArmorStats` carry a `current_durability: u16` field, separate from the computed `durability()`/`max_durability()` (which is derived fresh from material/status/kind every call, not cached). The general pattern:

- `is_broken()` → `current_durability == 0`.
- `take_wear(amount: u16) -> bool` → subtracts wear, returns `true` if the item just reached (or already was at) zero. **The exact semantics differ between weapons and armor at the boundary case — see §7.**
- `repair()` → resets `current_durability` to `max_durability()`. Nothing in these two files calls `repair()`; it's presumably invoked from a shop/blacksmith system elsewhere.

Newly-constructed weapons and armor start at full durability: `make_weapon` builds a `WeaponStats` with `current_durability: 0` and then immediately overwrites it via `ws.current_durability = ws.durability();` (`item.rs:546-554`) — the `0` in the struct literal is just a placeholder before the real value is computed, not an intentional "new items start broken" behavior. `make_armor` does the analogous two-step (`armor.rs:284-293`).

### 2.5 Procedural generation and floor depth

`random_weapon(rng: &mut Rng, depth: i32) -> Item` (`item.rs:759-787`) is the loot entry point. It:

1. Calls `floor_to_material_tier(depth, rng)` to pick a tier 0..3.
2. Calls `random_status(rng)` to pick rarity.
3. Rolls `rng.range(0, 20)` (21 equally-weighted outcomes) to pick one of the 21 `WeaponType` constructor functions (`sword`, `spear`, ... `staff`), passing the tier-appropriate `Material` (via `melee_material`, `ranged_material`, or `magic_material` depending on which weapon-kind bucket the roll landed in) and the rolled `Status`.

`floor_to_material_tier` (`item.rs:706-718`) — **not `pub`**, i.e. private to `item.rs` — implements a depth-banded weighted roll:

| Depth | T1 chance | T2 chance | T3 chance | T4 chance |
|---|---|---|---|---|
| ≤2 | 100% | — | — | — |
| 3 | 70% | 30% | — | — |
| 4 | 55% | 45% | — | — |
| 5 | 30% | 70% | — | — |
| 6–7 | — | 60% | 40% | — |
| 8–9 | — | 25% | 75% | — |
| 10–12 | — | — | 65% | 35% |
| 13+ | — | — | 20% | 80% |

Note the discontinuity: tiers are strictly increasing in *which two tiers are in play* as depth bands advance (e.g. depth 6-7 rolls only between T2/T3, never T1 or T4) — there's no smooth blend across more than two adjacent tiers at any given depth.

`random_status` (`item.rs:750-756`) is depth-independent: flat 70% Common / 20% Rare / 8% Handcrafted / 2% Unique regardless of floor.

`chest_weapons()` (`item.rs:681-696`) is a separate, hand-authored (non-random) list of one representative weapon per subclass with fixed material/status — used for a "showcase chest" feature (likely a starting vault or debug/preview screen), not part of the random loot path.

---

## 3. Weapons

### 3.1 `WeaponType` and `WeaponKind`

21 `WeaponType` variants (`item.rs:48-77`), grouped 3-per-subclass for the 6 non-mage subclasses (Knight/Barbarian/Assassin/Hunter/RoyalCrossbowman/Ranger) plus one each for the 3 mage subclasses (Sorcerer/Warlock/Cleric):

- Knight: `Sword`, `Spear`, `Scimitar`
- Barbarian: `WarHammer`, `DualAxe`, `Mace`
- Assassin: `Dagger`, `Poniard`, `Estoc`
- Hunter: `StealthBow`, `Bow`, `HuntingBow`
- RoyalCrossbowman: `LightCrossbow`, `Crossbow`, `MechCrossbow`
- Ranger: `RoyalBow`, `Longbow`, `HeavyBow`
- Mages: `Wand` (Sorcerer), `MagicBook` (Warlock), `Staff` (Cleric)

Each `WeaponType` has:

- `kind() -> WeaponKind` — one of `Melee`, `Ranged`, `Magic` (`item.rs:81-96`). This is a static mapping from weapon type, not stored redundantly on `WeaponStats` by choice — except that it *is* also stored redundantly: `WeaponStats.kind` is set once at construction from `weapon_type.kind()` (`item.rs:534, 548`) and never re-derived. If a `WeaponStats.weapon_type` were ever mutated after construction (nothing currently does this), `kind` would go stale.
- `specialist() -> Subclass` — the subclass that gets a specialty bonus for this weapon type (`item.rs:99-117`).
- `base_name() -> &'static str` — English display name fragment, e.g. `"War Hammer"`, `"Mech Crossbow"` (`item.rs:120-144`).

### 3.2 `Grip` — one- vs two-handed

`Grip::OneHand` / `Grip::TwoHands` (`item.rs:25-37`). This is the field `WeaponStats.grip`, set per-weapon-constructor (not derived from `WeaponType`). Looking at the constructors: all ranged weapons (bows, crossbows) and most heavy melee (WarHammer, DualAxe) are `TwoHands`; swords, scimitars, daggers, poniards, estocs, maces, and the Wand are `OneHand`; the two mage two-handers are `MagicBook` and `Staff`. `Grip` is what `Inventory::equip_main` inspects to decide whether equipping this item must also clear the off-hand (see §6).

### 3.3 `scaling_stat` — an untyped stat index

```rust
/// Primary stat index that scales this weapon (0=STR…5=LCK).
pub scaling_stat: usize,
```

(`item.rs:368-369`). This is a raw `usize` used as an index into `Stats::get(idx: usize) -> u8` (`src/game/chargen/data.rs`), where the six stats are ordered `strength=0, dexterity=1, intelligence=2, perception=3, charisma=4, luck=5`. Combat code calls `character.stats.get(w.scaling_stat)` (`combat.rs:198`, `state.rs:444`, `app.rs:1215`) to fetch the raw stat value used in `WeaponStats::effective_damage`.

**This is a footgun**: there is no `enum StatKind { Strength, Dexterity, ... }` — adding a weapon means hand-writing a magic number (`0`, `1`, or `2` for existing weapons; see the constructor calls in §3.5) with no compiler check that it's in range or that it means what the author intended. `Stats::get` silently returns `0` for any out-of-range index (`data.rs:35-45`, `_ => 0` fallback) rather than panicking, so a typo'd `scaling_stat: 6` would quietly zero out the weapon's stat scaling instead of failing loudly. If new weapons or new stats are added, converting `scaling_stat` to a small enum (with a `From<StatKind> for usize` or a direct `Stats::get_typed`) would remove this class of bug.

### 3.4 Damage, durability, and price formulas

All three are computed live from `base_damage`/`kind`/`material`/`status` — nothing is cached beyond `current_durability`:

```rust
damage()      = round(base_damage * material.damage_mult() * status.damage_mult()).max(1)
durability()  = round(kind_base_durability * material.durability_mult() * status.durability_mult()).max(1)
price()       = round(kind_base_price * material.price_mult() * status.price_mult()).max(1)
```

where `kind_base_durability` is `80.0` (Melee) / `60.0` (Ranged) / `50.0` (Magic), and `kind_base_price` is `20.0` (Melee) / `30.0` (Ranged) / `40.0` (Magic) (`item.rs:388-411`).

`effective_damage(stat_value: u8, subclass: Option<Subclass>) -> i32` (`item.rs:491-496`) is the number combat actually uses:

```rust
stat_bonus = max(0.0, (stat_value - 2.0) * 0.5)   // +0.5 dmg per stat point above the base value of 2
affinity   = class_affinity(subclass)              // see below
effective_damage = round((damage() + stat_bonus) * affinity)
```

`class_affinity(subclass) -> f32` (`item.rs:429-488`) is a per-subclass table of multipliers keyed by `WeaponKind` (each subclass has a "native" kind at ~1.15-1.35x and off-kind penalties down to 0.5-0.9x), with an additional flat **+15% multiplicative** bonus (`base * 1.15`) if `is_specialty()` is true, i.e. if the weapon's `WeaponType::specialist()` matches the wielding character's subclass exactly (not just kind match — e.g. a Knight wielding a `Spear` gets the specialty bonus, but a Knight wielding a `Sword` — also a Knight weapon — also gets it, since all three Knight weapon types return `Subclass::Knight` from `specialist()`).

`can_equip(_subclass) -> bool` always returns `true` (`item.rs:424-426`) — the doc comment states the design intent explicitly: "Any character can equip any weapon; affinity handles the balance penalty." There is no hard class-lock; mismatched equips are just numerically worse via `class_affinity`.

### 3.5 Weapon constructor catalogue

All 21 constructors funnel through the private `make_weapon(...)` helper (`item.rs:521-559`), which:
- derives `kind` from `weapon_type.kind()`,
- derives `color` from `status.color()`,
- builds the display name as `"{Material} {WeaponBaseName}"` for Common, or `"{Material} {WeaponBaseName} ({Status})"` otherwise (`item.rs:536-540`),
- sets `current_durability` to the freshly computed max.

The 21 public constructor functions (`sword`, `spear`, `scimitar`, `war_hammer`, `dual_axe`, `mace`, `dagger`, `poniard`, `estoc`, `stealth_bow`, `bow`, `hunting_bow`, `light_crossbow`, `crossbow`, `mech_crossbow`, `royal_bow`, `longbow`, `heavy_bow`, `wand`, `magic_book`, `staff`, at `item.rs:562-678`) each hard-code base stats (glyph, grip, base_damage, range, projectile char/color, scaling_stat). Base damage ranges 2 (Dagger/Poniard/Wand) to 5 (WarHammer/MechCrossbow); range spans 1 (all melee) to 14 (HeavyBow). Their Spanish-language `description` strings describe special attack behavior (e.g. WarHammer "barrido devastador sobre todos los enemigos adyacentes" — sweeping AoE) that is presumably implemented in `combat.rs`, not in this file — `item.rs` only carries the flavor text, not the mechanic.

Full base-stat catalogue (all values are pre-material/pre-status; see §3.4 for how they scale up), `scaling_stat` given by name for clarity (0=STR, 1=DEX, 2=INT):

| Constructor | Subclass | Grip | base_damage | range | scaling_stat |
|---|---|---|---|---|---|
| `sword` | Knight | OneHand | 3 | 1 | STR |
| `spear` | Knight | TwoHands | 3 | 2 | STR |
| `scimitar` | Knight | OneHand | 3 | 1 | STR |
| `war_hammer` | Barbarian | TwoHands | 5 | 1 | STR |
| `dual_axe` | Barbarian | TwoHands | 4 | 1 | STR |
| `mace` | Barbarian | OneHand | 4 | 1 | STR |
| `dagger` | Assassin | OneHand | 2 | 1 | DEX |
| `poniard` | Assassin | OneHand | 2 | 1 | DEX |
| `estoc` | Assassin | OneHand | 3 | 1 | DEX |
| `stealth_bow` | Hunter | TwoHands | 3 | 7 | DEX |
| `bow` | Hunter | TwoHands | 3 | 8 | DEX |
| `hunting_bow` | Hunter | TwoHands | 3 | 9 | DEX |
| `light_crossbow` | RoyalCrossbowman | TwoHands | 3 | 6 | DEX |
| `crossbow` | RoyalCrossbowman | TwoHands | 4 | 7 | DEX |
| `mech_crossbow` | RoyalCrossbowman | TwoHands | 5 | 8 | DEX |
| `royal_bow` | Ranger | TwoHands | 3 | 10 | DEX |
| `longbow` | Ranger | TwoHands | 3 | 12 | DEX |
| `heavy_bow` | Ranger | TwoHands | 4 | 14 | DEX |
| `wand` | Sorcerer | OneHand | 2 | 6 | INT |
| `magic_book` | Warlock | TwoHands | 4 | 10 | INT |
| `staff` | Cleric | TwoHands | 4 | 9 | INT |

Two things worth noticing in this table: every melee weapon (Knight/Barbarian/Assassin groups) scales off a stat matching its class's "native" attribute pairing (STR for the heavy classes, DEX for Assassin) rather than uniformly off STR — and every ranged/ammo weapon (Hunter/RoyalCrossbowman/Ranger) also scales off DEX rather than, say, PER despite `perception` conceptually being the "aim" stat elsewhere in games of this genre. Whether that's intentional design (DEX as the universal "weapon skill" stat outside of magic) or an oversight is not resolvable from `item.rs` alone, but it's consistent across all 15 non-magic weapons, so it reads as deliberate rather than a per-weapon typo.

### 3.6 `floor_to_material_tier`

Covered in §2.5. Its private, `item.rs`-local twin in `armor.rs` is discussed in §4 and flagged again in §7.

---

## 4. Armor (`armor.rs`)

### 4.1 `ArmorClass` and the class/armor/material triangle

Three `ArmorClass` variants, each tied to one of the three base classes and to one of the material groups from §2.2:

| ArmorClass | Subclasses | base_defense | weight | bonus_stat | base_stat_bonus | Upgraded by |
|---|---|---|---|---|---|---|
| `Plate` | Knight, Barbarian, Assassin | 8.0 | 3.0 | STR (0) | 1 | Blacksmith |
| `Leather` | Hunter, RoyalCrossbowman, Ranger | 5.0 | 1.5 | DEX (1) | 1 | Seamstress |
| `Cloth` | Sorcerer, Warlock, Cleric | 3.0 | 0.5 | INT (2) | 2 | Seamstress |

(`armor.rs:37-70`). `bonus_stat()` returns a `usize` in the same "0=STR/1=DEX/2=INT" convention as weapons' `scaling_stat`, but note it's a *different, narrower* implicit convention (only 3 possible values here, vs. 6 for weapons) — another place where a typed enum would remove ambiguity. `weight()` is stored but not consumed anywhere in `armor.rs`/`inventory.rs`/`item.rs` — the doc comment says "affects movement (higher = slower when injured)," implying it's read by a movement/status-effect system elsewhere; this doc does not trace that (out of scope per file list above), but a reader chasing a "why is armor weight not doing anything" bug should look there first, not here.

`matches_subclass(sub) -> bool` is what backs the class-affinity check (§4.3) and the "wrong class, -15% defense" message in `app.rs` (`app.rs:609-619`). `upgradeable_by_blacksmith()` / `upgradeable_by_seamstress()` are simple predicates presumably consulted by a shop/crafting screen not covered by this document's file list.

### 4.2 `ArmorSlot`

Four slots — `Head`, `Body`, `Legs`, `Feet` — each with a `defense_mult()`: Body is the baseline at 1.0, Head 0.6, Legs 0.7, Feet 0.4 (`armor.rs:160-167`). `class_name(&ArmorClass) -> &'static str` produces the class-flavored slot name shown to the player (e.g. Plate Body = "Breastplate", Leather Body = "Jacket", Cloth Body = "Robe") — this is the string actually used in item names via `make_armor` (§4.4), while `name()` (plain "Head"/"Body"/"Legs"/"Feet") appears to be an internal/fallback label not used in the display name path.

### 4.3 `ArmorStats` and `effective_defense`

```rust
pub struct ArmorStats {
    pub armor_class: ArmorClass,
    pub slot: ArmorSlot,
    pub material: Material,
    pub status: Status,
    pub current_durability: u16,
}
```

(`armor.rs:174-182`). Computed stats, structurally identical in shape to `WeaponStats`'s (same multiplier philosophy, different base numbers):

```rust
defense()       = round(armor_class.base_defense() * slot.defense_mult() * material.damage_mult() * status.damage_mult()).max(1)
max_durability()= round(kind_base_durability * slot.defense_mult() * material.durability_mult() * status.durability_mult()).max(1)
price()         = round(kind_base_price * slot.defense_mult() * material.price_mult() * status.price_mult()).max(1)
```

with `kind_base_durability` = 50.0 (Plate) / 30.0 (Leather) / 18.0 (Cloth), `kind_base_price` = 25.0 / 18.0 / 15.0 (`armor.rs:186-220`).

Note `defense()` reuses `Material::damage_mult()` and `Status::damage_mult()` — the same multiplier functions weapons use for offense — rather than having their own "defense_mult" methods. This works numerically (same tables apply) but means the names on `Material`/`Status` are weapon-centric; a reader skimming `Material` in isolation would not guess it's also the source of armor's defense scaling.

`class_affinity(subclass) -> f32` (`armor.rs:244-250`): 1.2x if the armor's class matches the subclass, 0.85x if the subclass is known but doesn't match, 1.0x if `subclass` is `None`. `effective_defense(subclass) -> i32` (`armor.rs:253-257`) returns `0` outright if `is_broken()`, otherwise `round(defense() * class_affinity(subclass))`. `Inventory::total_defense` (§6) sums `effective_defense(...).max(0)` across all four slots.

### 4.4 `make_armor` and loot generation

`make_armor(armor_class, slot, material, status) -> Item` (`armor.rs:267-304`) is the armor analogue of `make_weapon`: builds the display name as `"{Material} {ClassSlotName}"` (Common) or with `"({Status})"` appended otherwise, builds a description sentence, and sets `current_durability` to the computed max via the same two-step "construct then overwrite" pattern as weapons.

`random_armor(rng, depth) -> Item` (`armor.rs:351-368`):
1. Picks `ArmorClass` uniformly via `rng.range(0, 2)` (Plate/Leather/Cloth, equal weight).
2. Picks `ArmorSlot` uniformly via `rng.choose(&ArmorSlot::ALL)`.
3. Picks tier via `floor_to_armor_material_tier(depth, rng)`.
4. Resolves the class+tier to a concrete `Material` via `armor_material_for_class(class, tier)` (a `pub` function, unlike its weapon-side analogues `melee_material`/`ranged_material`/`magic_material` in `item.rs`, which are private).
5. Rolls status inline with a **hand-copied** 70/20/8/2 distribution — this is the same distribution as `item.rs`'s `random_status`, but re-implemented as inline code (`armor.rs:360-366`) rather than calling a shared function.

### 4.5 Duplication with `item.rs` — flag for future balance passes

`armor.rs` contains its own private `floor_to_armor_material_tier(depth, rng) -> usize` (`armor.rs:311-323`) which is **line-for-line identical** to `item.rs`'s private `floor_to_material_tier` (`item.rs:706-718`) — same depth bands, same roll thresholds, same tier outputs. They are two separate functions maintained in two separate files with no shared implementation.

**Practical consequence:** if someone rebalances loot-tier-by-depth (e.g. to make T4 gear appear earlier), and only edits one of the two copies, weapons and armor will silently drift out of sync in their depth scaling. Any future balance pass touching floor-depth-to-tier weighting must update **both** `item.rs::floor_to_material_tier` and `armor.rs::floor_to_armor_material_tier`. The same applies to the inline rarity roll in `random_armor` (`armor.rs:360-366`) vs. `item.rs::random_status` (`item.rs:750-756`) — currently identical thresholds, no shared function.

The durability/wear *functions* (`take_wear`, `is_broken`, `repair`, `max_durability`) are conceptually duplicated between `WeaponStats` and `ArmorStats` too (same names, same intent), but their bodies are not identical — see §7 for the one meaningful behavioral divergence between them.

---

## 5. Consumables (`consumable.rs`, `potion.rs`)

### 5.1 `Consumable`, `PotionKind`, `ScrollKind`

`Consumable` (`potion.rs:178-181`) is a 2-variant enum: `Potion(PotionKind)` or `Scroll(ScrollKind)`. This is the one place in the item system that *does* use a proper sum type (contrast with `Item` itself in §2.1) — appropriate here since potions and scrolls are mutually exclusive by construction and there's no need for an item to be "both."

`PotionKind` — 8 variants (`potion.rs:15-24`):

| Variant | Effect (from `consumable.rs::use_potion`) |
|---|---|
| `Healing` | Heals `max_hp/3 + 5` HP, capped at `max_hp`. |
| `Strength` | `STR += 1`; recomputes `max_hp = 15 + STR*3` and adds the HP gained to current HP. |
| `Speed` | `DEX += 1`. No other mechanical effect visible in `consumable.rs` (no speed/turn-order field is touched here). |
| `Luck` | `LCK += 1`. |
| `Poison` | Deals `max(3, max_hp/5)` damage immediately (single hit, not damage-over-time despite the enum comment `"Deals damage over time"` at `potion.rs:20` — the actual handler in `consumable.rs:50-56` applies the damage once, synchronously, with no DoT/status-effect registration). |
| `Weakness` | `STR -= 1` (floored at 1); recomputes `max_hp` down and clamps current HP to the new max. |
| `Blindness` | `PER -= 1` (floored at 1); comment says "Reduces FOV for N turns" but the handler only permanently decrements `perception` — there is no timed/reverting effect and no direct FOV-radius write in this handler (FOV presumably derives from `perception` elsewhere, in which case the "for N turns" language is misleading — the stat change here is permanent, matching `Weakness`'s permanence). |
| `Decay` | See §5.2 — **the behavior does not match its doc comment.** |

`ScrollKind` — 6 variants (`potion.rs:61-68`), each with a full effect implemented in `consumable.rs::use_scroll` / `use_scroll_on_item` / `use_scroll_at_pos`: `Identify` (reveal a potion's true kind, or print out full weapon/armor stats if targeted at a backpack item), `Fireball` (AoE `INT*3` damage in Manhattan radius 4), `Teleport` (random walkable tile, or a player-chosen tile if targeted), `MagicMap` (reveals the whole floor), `Lightning` (single-target `INT*4` damage to nearest/targeted enemy), `Enchant` (`+2` to the equipped weapon's `base_damage`, or a targeted backpack weapon's `base_damage` if used via `use_scroll_on_item`).

Note the "targeted use" scroll paths (`use_scroll_on_item`, `use_scroll_at_pos`) are gated elsewhere by an INT threshold check (`app.rs:653-668`: INT ≤ 3 can't read scrolls at all, INT ≥ 5 unlocks targeting) — that gating logic lives in `app.rs`, not in `consumable.rs`/`potion.rs`, so a reader looking only at these two files won't see where "some scrolls require INT 5+ to target" is enforced.

### 5.2 `PotionKind::Decay` — behavior/description mismatch

The enum comment states:

```rust
Decay,      // Damages a random equipment piece
```

(`potion.rs:23`). The actual handler, `use_potion`'s `PotionKind::Decay` arm (`consumable.rs:71-87`), does something narrower and different:

```rust
PotionKind::Decay => {
    if let Some(ref mut item) = gs.inventory.main_hand {
        if let Some(ref mut ws) = item.weapon {
            ws.status = match ws.status {
                item::Status::Unique => item::Status::Handcrafted,
                item::Status::Handcrafted => item::Status::Rare,
                _ => item::Status::Common,
            };
            gs.messages.push(("...corrodes!"...));
        } else { /* "nothing happens" */ }
    } else { /* "nothing happens" */ }
}
```

It only ever touches `gs.inventory.main_hand` — **not** a random piece from the full equipment set (which would include armor slots and, notionally, off-hand). It does not touch durability (`current_durability`) at all. Instead it degrades the weapon's **rarity tier by one step** (`Unique→Handcrafted→Rare→Common`, and `Rare`/`Common` both collapse to `Common` since the `_ =>` catch-all covers them). If no weapon is equipped, or the main-hand item is somehow not a weapon, it's a no-op with a flavor message ("a foul taste, but nothing happens").

**Document this explicitly as a known behavior quirk**: the name/comment promise "damages a random equipment piece" (implying durability damage, and implying any equipped slot — weapon, armor, or otherwise), but the shipped behavior is "demote the equipped main-hand weapon's rarity by one `Status` tier, or no-op if nothing is equipped there." Anyone tuning potion balance or writing player-facing tooltips from the enum comment alone will describe the wrong effect.

### 5.3 `Item.name` does not track later stat mutations

`Item.name: String` (`item.rs:348`) is computed once, at construction time, inside `make_weapon`/`make_armor`/`consumable_item`, by formatting the material/weapon-type/status (or, for consumables, the current potion-disguise state) that were true *at that moment*. It is a plain owned `String`, not a computed property, and nothing regenerates it later.

Concretely: `PotionKind::Decay` mutates `ws.status` in place (§5.2) but never touches `item.name`. `ScrollKind::Enchant` mutates `ws.base_damage` in place (`consumable.rs:202`, `274`) and also never touches `item.name`. The result: a weapon whose display name says e.g. `"Iron Sword (Unique)"` can, after a Decay hit, actually have `status == Status::Handcrafted` while still displaying the word "Unique" everywhere its `.name` field is shown (inventory screen, pickup messages, etc.) — the name and the real stats have drifted apart, and only the *numbers* (via `w.status.label()`, as used correctly in `use_scroll_on_item`'s `Identify` handler at `consumable.rs:242-244`) reflect the current truth.

**Flag this explicitly for UI accuracy**: any screen that renders `item.name` as the source of truth for an item's rarity/status word will show stale/wrong information after a Decay hit (or, in principle, after any future mutation of `status`/`material`/`weapon_type` that doesn't also rebuild `name`). The `Identify` scroll's item-inspection code already works around this correctly by re-deriving a fresh stat line from the live fields rather than trusting `.name` — that pattern (rebuild a display string from current fields, don't trust the cached `name`) is the one to follow if extending inventory UI.

---

## 6. Inventory (`inventory.rs`)

### 6.1 Struct shape

```rust
pub struct Inventory {
    pub backpack: Vec<Item>,
    pub backpack_cap: usize,
    pub main_hand: Option<Item>,
    pub off_hand: Option<Item>,
    pub armor: [Option<Item>; 4],
}
```

(`inventory.rs:18-31`). `backpack_cap` defaults to `INVENTORY_CAP = 20` (`inventory.rs:7`) and can be raised via `upgrade_backpack(amount)` (`inventory.rs:124-126`, presumably called by a Seamstress/shop upgrade elsewhere). The `armor` array is fixed at 4 slots indexed `[Head, Body, Legs, Feet]` per the comment (`inventory.rs:29`) — this ordering must match `ArmorSlot as usize` casts used elsewhere (`equip_armor` casts `item.armor.slot as usize` directly as the array index, so `ArmorSlot`'s declaration order — `Head=0, Body=1, Legs=2, Feet=3` — and `Inventory.armor`'s comment order must stay in lockstep; there is no named-field alternative here, just a raw enum-cast into a fixed-size array).

There is **no stacking model**: the backpack is `Vec<Item>`, one entry per physical item, with no "count" or "quantity" field anywhere on `Item`. Picking up three identical Healing Potions occupies three separate backpack slots (`backpack_cap` counts individual items, not distinct types). This matters for future consumable design: adding more potion/scroll types is easy (extend `PotionKind`/`ScrollKind`), but adding a *stacking* UI (showing "Potion of Healing x3" in one row) would require either a new `count: u32` field on `Item`/`Consumable`, or a presentation-layer grouping pass over `backpack` — nothing in the current model supports it structurally.

### 6.2 `equip_main` — the fixed capacity check

```rust
pub fn equip_main(&mut self, index: usize) -> bool {
    if index >= self.backpack.len() {
        return false;
    }
    let is_two_handed = self.backpack[index]
        .weapon.as_ref()
        .map(|w| w.grip == super::item::Grip::TwoHands)
        .unwrap_or(false);

    let returning = self.main_hand.is_some() as usize
        + if is_two_handed { self.off_hand.is_some() as usize } else { 0 };

    if self.backpack.len() - 1 + returning > self.backpack_cap {
        return false;
    }

    let item = self.backpack.remove(index);
    if let Some(old) = self.main_hand.take() {
        self.backpack.push(old);
    }
    if is_two_handed {
        if let Some(off) = self.off_hand.take() {
            self.backpack.push(off);
        }
    }
    self.main_hand = Some(item);
    true
}
```

(`inventory.rs:58-92`). **This is the fixed version** — `equip_main` now returns `bool` (previously it returned nothing/`()`). The fix adds a capacity precheck before any mutation happens:

- It counts how many items will be *displaced back into the backpack* as a result of this equip: the current `main_hand` item (if any) always returns to the backpack, and additionally the current `off_hand` item (if any) returns too, but **only if** the item being equipped is two-handed (equipping a one-handed weapon leaves the off-hand slot untouched).
- It computes the backpack size *after* removing the item being equipped but *before* anything is pushed back (`self.backpack.len() - 1`), adds the `returning` count, and compares against `backpack_cap`. If that would exceed capacity, it returns `false` immediately with **no mutation at all** — the backpack, main_hand, and off_hand are left exactly as they were.
- Only if the check passes does it actually remove the item from the backpack, push back the displaced item(s), and set `main_hand`.

This mirrors the pre-existing pattern in `unequip_main`/`unequip_armor` (check-then-act, refuse cleanly on overflow) — before the fix, `equip_main` had no such check and (per the task history) could silently overflow the backpack past `backpack_cap` when swapping a two-handed weapon back in with the off-hand occupied, or otherwise lose/duplicate items in the displaced-item bookkeeping.

**Call site** (`app.rs:591-604`, inside the `InventoryScreen` mode's `Enter` key handler): the caller now checks the boolean return and, on `false`, pushes `("Backpack is full!".into(), Color::Red)` to the message log — the same string and color already used by the `unequip_main` (`app.rs:624-631`) and `unequip_armor` (`app.rs:640-647`) failure paths, so all four equip/unequip failure cases now present a consistent user-facing message.

### 6.3 `unequip_main`, `equip_armor`, `unequip_armor`

- `unequip_main() -> bool` (`inventory.rs:95-103`): refuses (returns `false`, no mutation) only if there *is* a main-hand item **and** the backpack is already at `backpack_cap`. If `main_hand` is `None`, it returns `true` trivially (nothing to do) — calling it on an empty main-hand slot is a harmless no-op success, not an error.
- `equip_armor(index) -> Option<usize>` (`inventory.rs:130-142`): looks up the target backpack item's `ArmorStats.slot` to determine which of the 4 armor slots to use (the caller doesn't choose the slot — it's derived from the item itself), removes it from the backpack, pushes the old occupant of that slot (if any) back to the backpack, and returns `Some(slot_idx)` on success. **Unlike `equip_main`, this function has no capacity precheck at all** — if the displaced armor piece can't fit, `self.backpack.push(old)` still executes unconditionally, silently growing the backpack past `backpack_cap`. This is the same class of bug `equip_main` was just fixed for, left unaddressed on the armor path — worth flagging for a follow-up fix (see §7). Returns `None` only if `index` is out of range or (via the `?` on `item.armor.as_ref()?.slot`) if the target item isn't armor at all.
- `unequip_armor(slot_idx) -> bool` (`inventory.rs:145-155`): same guarded pattern as `unequip_main` — refuses only if the slot is occupied *and* the backpack is full; a call with `slot_idx >= 4` or an already-empty slot both return `true` (no-op success) rather than an error.

### 6.4 `off_hand` — present in the struct, unreachable in practice

`Inventory.off_hand: Option<Item>` exists as a field, is initialized to `None` in `Inventory::new()`, is read/cleared by `equip_main`'s two-handed-weapon logic (it gets pushed back to the backpack when a two-handed weapon is equipped), and is counted in `total_items()`. **A grep across `src/` for `off_hand` turns up exactly those `inventory.rs`-internal references — no `equip_off_hand`, `unequip_off_hand`, or any UI/key-binding path anywhere in `app.rs` ever *writes* `Some(item)` into `off_hand`.** The field is therefore permanently `None` in every reachable game state today; it can only ever be *cleared* (by the two-handed-equip path), never *set*.

This reads as one of two things, and the codebase gives no signal which: (a) a half-built dual-wield/shield feature whose "put something into the off-hand" entry point was never wired up to a key binding or menu action, or (b) dead scaffolding kept in case that feature gets built later. Either way, **do not assume off-hand equipping is a live, working feature** — if a future task references "the player's shield" or "dual wielding," the data model has a slot for it but zero code path populates it, and that code (an `equip_off_hand(index)` analogous to `equip_main`, plus a key binding in `app.rs`'s `InventoryScreen` handler, plus presumably combat-side logic to actually use an off-hand weapon/shield) does not exist yet.

### 6.5 `total_defense` and other read helpers

`equipped_weapon()` / `equipped_weapon_mut()` (`inventory.rs:106-113`) thread through `main_hand.as_ref()/.as_mut()` to `Option<&WeaponStats>`/`Option<&mut WeaponStats>` — the standard accessor combat code uses (`state.rs::apply_weapon_wear` uses the `_mut` variant). `total_items()` (`inventory.rs:116-121`) sums backpack length plus 1 for each occupied equip slot (main hand, off hand, and each of the 4 armor slots that's `Some`) — used presumably for capacity/UI display, not for any cap enforcement itself. `total_defense(subclass)` (`inventory.rs:158-165`) sums `effective_defense(subclass).max(0)` across all 4 armor slots, skipping any that are `None` or don't have `.armor` set (defensive against the "malformed item" case from §2.1, though in practice everything in the `armor` array should have `.armor: Some(...)` since only `equip_armor` — which requires `item.armor.is_some()` — ever populates it).

---

## 7. Gotchas

A consolidated list of the cross-cutting issues surfaced above, for quick reference:

1. **Duplicated material-tier and rarity-roll functions between `item.rs` and `armor.rs`.** `item.rs::floor_to_material_tier` and `armor.rs::floor_to_armor_material_tier` are separately-maintained, currently-identical copies of the same depth-band roll (§4.5). The inline 70/20/8/2 rarity roll in `armor.rs::random_armor` duplicates `item.rs::random_status` the same way. **Any depth/rarity balance change must be applied in both files, or weapons and armor will drift apart.**

2. **`scaling_stat` (weapons) and `bonus_stat` (armor) are untyped `usize` stat indices**, not a typed `StatKind` enum, indexing into `Stats::get`/`Stats` fields by hard-coded position (0=STR, 1=DEX, 2=INT, 3=PER, 4=CHA, 5=LCK). Out-of-range indices silently resolve to `0` rather than panicking (`Stats::get`'s `_ => 0` fallback), so a mistyped index fails silently instead of loudly. Adding new weapons means hand-writing these numbers at each of the 21 constructor call sites in `item.rs`.

3. **The max-HP formula `15 + STR*3` is duplicated three times**, all within reach of this document's file list: `consumable.rs:33` (`Strength` potion) and `consumable.rs:59` (`Weakness` potion) both re-derive it inline, and `state.rs:203` has the presumed canonical version (character initialization). There is no shared `fn max_hp_for(strength: u8) -> i32` function; all three call sites must be kept in sync by hand if this formula ever changes. (Cross-checked against `state.rs` directly — confirmed present there too, so this is a three-way duplication, not just within `consumable.rs`.)

4. **`Material::is_repairable()` is *not* dead code** (worth confirming explicitly since it's easy to assume otherwise from `item.rs`/`armor.rs` alone) — it's consulted from outside both files, in `state.rs::apply_weapon_wear` (`state.rs:489`, weapon break-vs-shatter branch) and `ai.rs`'s armor-hit handler (`ai.rs:262`, armor break-vs-shatter branch). Both call sites use it identically: on `take_wear` returning `true`, check `material.is_repairable()` — if `false`, the item is removed from its slot entirely with a "shattered beyond repair!" message; if `true`, the item is *kept* (still in slot, at 0 durability) with a milder "broke!"/"has broken!" message. See point 5 for why that "kept, still equipped, still at 0 durability" state behaves differently for weapons vs. armor on the *next* hit.

5. **`take_wear` behavioral difference between weapons and armor when called again on an already-broken item.** Weapon version (`item.rs:502-506`):
   ```rust
   pub fn take_wear(&mut self, amount: u16) -> bool {
       if self.current_durability == 0 { return false; }
       self.current_durability = self.current_durability.saturating_sub(amount);
       self.current_durability == 0
   }
   ```
   guards with an early `return false` if `current_durability` is already `0` — so once a repairable-but-broken weapon is hit again, `take_wear` reports "did not just break" (correctly — it broke previously, not now) and applies no further change. Armor's version (`armor.rs:228-236`):
   ```rust
   pub fn take_wear(&mut self, amount: u16) -> bool {
       if self.current_durability <= amount {
           self.current_durability = 0;
           true
       } else {
           self.current_durability -= amount;
           false
       }
   }
   ```
   has no such guard: if `current_durability` is already `0`, the condition `0 <= amount` is true for *any* `amount` (including `0`), so it returns `true` — "just broke" — again, every time. Concretely, a repairable armor piece that has already broken and been left equipped (per point 4) will re-print its "broke!" message on every subsequent hit that calls `take_wear`, indefinitely, until it's manually repaired or unequipped — whereas the equivalent already-broken-but-kept weapon goes silent after the first break. This is a real, player-visible message-spam difference between the two systems, not just a theoretical one, given that `ai.rs`'s armor-wear path runs on every hit taken while any armor is equipped (`ai.rs:252-273`).

6. **`equip_armor` has no capacity precheck**, unlike the now-fixed `equip_main` (§6.2/§6.3). `Inventory::equip_armor` (`inventory.rs:130-142`) unconditionally pushes the displaced armor piece back into the backpack with no check against `backpack_cap`, so it can overflow the backpack past its cap the same way `equip_main` used to before its fix. This was not part of the `equip_main` fix and remains open — worth a follow-up patch for consistency (mirroring the same "count what's coming back, refuse if it doesn't fit" check `equip_main` now has, and updating its `app.rs` call site — `app.rs:605-623` — to handle a capacity-failure case, which it currently doesn't since `equip_armor`'s only failure mode today is `None`-on-bad-index/non-armor).

7. **`off_hand` has no equip entry point anywhere in the codebase** (§6.4) — confirmed by grep, not just by reading `inventory.rs` in isolation. Treat it as inert until an `equip_off_hand`/UI path is added; don't assume dual-wield or shields are live features.

8. **`Item` models "kind" as three independent `Option` fields rather than an enum** (§2.1) — nothing prevents constructing an item with, say, both `weapon` and `armor` set, or none of the three set. No current constructor does this, but there's also no validation guarding against it (e.g. from a hand-edited save file), and any code that checks one field to infer "this is a weapon" without checking the others could silently misbehave on such an item.

9. **`PotionKind::Decay`'s doc comment ("Damages a random equipment piece") does not match its implementation** (degrades the equipped main-hand weapon's `Status` rarity by one tier, or no-ops if no weapon is equipped) — see §5.2. Anyone balancing potions or writing tooltips from the comment/name alone will get the effect wrong.

10. **`Item.name` is fixed at construction and does not track later mutation of `status`/`base_damage`/etc.** (§5.3) — `Decay` and `Enchant` both mutate live stats without touching `.name`, so displayed name and actual stats can silently diverge. UI code should prefer re-deriving display strings from live fields (as the `Identify` scroll handler already does) rather than trusting `.name` as a source of truth for anything that can change post-construction.
