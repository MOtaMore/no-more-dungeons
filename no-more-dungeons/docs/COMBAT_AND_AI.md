# Combat, Targeting & Enemy AI

## 1. Purpose & scope

This document is a from-source reference for the three modules that make up
No More Dungeons' combat layer:

- `src/game/combat.rs` — melee attacks, ranged/magic projectile firing and
  resolution, class special attacks, boss-death effects, target cycling.
- `src/game/ai.rs` — the enemy turn loop (`enemy_turn`), per-`MonsterKind`
  behavior, the shared attack-resolution function, and the debris hazard tick.
- `src/game/targeting.rs` — the aiming cursor, Bresenham line drawing, hit
  chance math, and the projectile path builder.
- `src/game/action.rs` — movement, stairs, and the generic "interact with
  adjacent entity" (`E`) dispatcher, which is where melee attacks against a
  bumped enemy also originate.

It also touches `src/app.rs` (the input/turn dispatcher) and `src/game/state.rs`
(`GameState` helper methods called by combat code) wherever needed to explain
control flow that spans files, and `src/game/entity.rs` / `src/game/item.rs`
for the data shapes combat operates on.

**Context for anyone resuming work here:** the repository history contains a
commit titled *"Pre New Combat System"*, which indicates the current melee/
ranged/AI implementation is a known candidate for a rewrite. Nothing below
should be read as "this is how it must stay" — it is a snapshot of what
`main` actually does today, including the balance constants and structural
quirks a rewrite would need to either preserve or deliberately change. Two
bugs in this area were fixed shortly before this document was written; the
sections below describe the corrected behavior and call out the fix
explicitly where it matters.

**2026-08-23 additions not yet folded into the sections below:** Ranger and
Warlock gained real Q special attacks (previously they had none), and the
Cleric Staff self-heal became Cleric-exclusive (previously any subclass could
use it). See [`docs/LORE.md`](LORE.md#ataques-especiales-tecla-q) (Spanish)
for the player-facing mechanics — Ranger's **Double Shot** fires two real
shots in one turn via `combat::resolve_projectile_turn` reopening targeting
mid-turn (`GameState::ranger_double_shot`/`ranger_shots_left`/
`ranger_second_shot_pending`), and Warlock's **Summon Imp**
(`combat::execute_warlock_summon`) spawns a new `EntityKind::Summon` ally
with its own AI in `ai::tick_summon`/`apply_summon_attack`.

This document does not cover: item/loot generation, shop/economy code,
character creation/stats beyond what combat reads, dungeon generation, or
rendering internals (beyond the targeting overlay).

---

## 2. Turn flow

### The `gs.turn` counter

`GameState::turn: u32` is a simple monotonically increasing counter. It has
no consumers that branch on its *value* inside combat/AI code — its only
purpose is to signal "a player action that costs a turn just happened,"
which is what triggers the enemy AI to act. Every code path that lets the
player spend a turn increments `gs.turn` by exactly 1 (per discrete action —
some actions, like the Assassin triple-hit, call a routine that itself hits
three times but only increments `gs.turn` once at the end).

### The `old_turn` / `enemy_turn` pattern (lives in `app.rs`)

The canonical trigger site is `handle_game_key` in `src/app.rs`, for
`GameMode::Normal` key handling:

```rust
GameMode::Normal => {
    let old_turn = gs.turn;
    match &ke.key {
        // movement, '.', 'q' (special attacks), etc. — each arm may or
        // may not increment gs.turn depending on whether the action
        // actually consumed a turn.
    }
    if gs.turn > old_turn {
        enemy_turn(gs, character, audio);
        if gs.hp <= 0 {
            gs.player_died();
            discord.set_game_over(gs.floor as i32);
        }
    }
}
```
(`src/app.rs:490-563`)

This snapshot-and-compare pattern exists because a single keypress in
`Normal` mode can resolve to many different outcomes — a wall bump (no turn
cost), a move (turn cost), opening a menu (no turn cost), or a class special
attack that may or may not fire depending on ammo/cooldown state. Rather
than have every match arm remember to call `enemy_turn` itself, the dispatcher
checks once, after the fact, whether *any* arm advanced `gs.turn`, and if so
runs exactly one enemy turn.

**This means the actual contract that `combat.rs` and `ai.rs` code must honor
is: increment `gs.turn` exactly once per player action that should cost a
turn, and do not call `enemy_turn` yourself unless you are in a context that
does not go through the `old_turn` check.** Some call sites in `app.rs` (the
`MeleeGrid`/`SpecialMeleeGrid` `Enter` handlers, the projectile-hits-something
paths, and scroll/potion consumption) are *not* gated by `old_turn` — they
call `enemy_turn` unconditionally immediately after the action, because those
modes are single-purpose (there is no other arm in that `match` that could
also have advanced the turn).

### The Barbarian sweep double-fire bug (fixed)

`handle_special_attack_q` in `app.rs` is invoked from inside the `Normal`
mode `match` — i.e. it runs *under* the `old_turn` snapshot/check described
above. Its Barbarian branch calls `execute_barbarian_sweep`, which
internally does `gs.turn += 1` (see below). Previously, that branch *also*
called `enemy_turn` directly, which combined with the outer `if gs.turn >
old_turn { enemy_turn(...) }` check meant a single sweep resolved **two**
enemy turns (the enemies moved/attacked twice for one player action). The
fix was to remove the inner call and rely solely on the outer `old_turn`
check to invoke `enemy_turn` exactly once:

```rust
// WeaponType::WarHammer | WeaponType::DualAxe | WeaponType::Mace
// execute_barbarian_sweep already advances gs.turn; the caller's
// `if gs.turn > old_turn { enemy_turn(...) }` check resolves the
// enemy turn once. Do not call enemy_turn here too.
execute_barbarian_sweep(gs, character, audio);
```
(`src/app.rs:412-418`)

If you touch `handle_special_attack_q` or any other special-attack entry
point, keep this invariant in mind: **a function that increments `gs.turn`
should not also call `enemy_turn` if its caller is inside a context that
already does the `old_turn` check** — doing both re-introduces the double
enemy turn.

### Every place `combat.rs` increments `gs.turn`

| Function | Line(s) | Notes |
|---|---|---|
| `execute_melee_grid_attack` | `combat.rs:112` | Always +1, hit or miss (called from `MeleeGrid` Enter in `app.rs`, which then unconditionally calls `enemy_turn` itself — not gated by `old_turn`). |
| `fire_projectile` (Staff self-heal branch) | `combat.rs:192` | +1 immediately; this path returns before a projectile animation starts, so there is no `tick_projectile` step for it. |
| `tick_projectile` (wall-collision branch) | `combat.rs:284` | +1, then calls `enemy_turn` itself directly (this function is driven by the animation loop in `app.rs`, not by `handle_game_key`, so it has to trigger the enemy turn on its own). |
| `tick_projectile` (arrow-interception branch) | `combat.rs:330` | +1, then calls `enemy_turn` itself. |
| `tick_projectile` (projectile reaches end of path) | `combat.rs:373` | +1, then calls `enemy_turn` itself. |
| `execute_knight_line` | `combat.rs:417` | +1 regardless of whether it hit anything (called from `SpecialMeleeGrid` Enter, which unconditionally calls `enemy_turn` afterward). |
| `execute_barbarian_sweep` | `combat.rs:469` | +1 regardless of whether it hit anything; see the double-fire fix above. |
| `execute_assassin_triple` | `combat.rs:496` | +1 total for the whole 1–3 hit sequence, not per hit. |

Note that `fire_projectile`'s *normal* (non-heal) path does **not** increment
`gs.turn` itself — firing starts the projectile animation
(`gs.projectile.animating = true`) and the turn is only consumed once
`tick_projectile` finishes resolving the shot (wall hit, interception, or
reaching the target). This is intentional: the projectile flight is a
multi-frame animation driven by the main loop (`src/app.rs:343-355`), and the
turn should not pass until that animation logically concludes.

`ai.rs` never increments `gs.turn` — it is a pure consumer, invoked once per
already-incremented turn.

---

## 3. Melee combat (`combat.rs`)

### Damage calculation

Player melee damage is computed by `GameState::calc_melee_damage` in
`src/game/state.rs:441-464` (called from `combat.rs`, not defined there, but
central to every melee attack):

1. **Base damage.** If a melee weapon (`WeaponKind::Melee`) is equipped,
   `base_dmg = weapon.effective_damage(stat_value, subclass)` where
   `stat_value` is the character's stat indexed by `weapon.scaling_stat`.
   If a non-melee weapon is equipped, melee damage falls back to
   `(weapon.damage() / 2).max(1)` (i.e. you can still throw a punch/bash with
   a bow equipped, at half its rated damage). With no weapon at all, damage
   is `(strength / 2).max(1)`.
2. **Reckless talent**: `+20%` (`base_dmg + base_dmg / 5`).
3. **Critical roll**: `effective_luck = luck + (5 if SkilledGambler talent)`;
   `crit_chance = (effective_luck * 4).min(40)` (percent, capped at 40%);
   rolled against `rng.range(0, 99)`.
4. **Crit multiplier**: on a crit, `pre_def = (base_dmg * 3 + 1) / 2` (i.e.
   ×1.5 damage, rounded up via the `+1` before integer division).
5. Returns `(pre_def_dmg, is_crit)` — defense has **not** been subtracted
   yet at this point.

`execute_melee_attack` (`combat.rs:23-90`) then:

- Refuses to attack if the equipped weapon `is_broken()` (message: *"Your
  weapon is broken! Visit a Blacksmith to repair it."*), returning before any
  damage or turn cost.
- Subtracts the target's `EnemyData::defense`: `dmg = (pre_def_dmg -
  enemy_def).max(1)` — damage is never less than 1 regardless of defense.
- Pushes slash/damage-number animations and plays the enemy's SFX
  (`play_entity_sfx`, keyed by `MonsterKind::sfx_id()`).
- Applies damage via `Entity::take_damage` (`entity.rs:467-485`), which
  handles the Necromancer's multi-life revive internally (see §6).
- On kill: calls `GameState::handle_enemy_kill` (gold drop, bounty check, XP
  award — `state.rs:468-481`) and `handle_boss_death_effects` (§3.4 / §6).
- On a boss revive (HP restored to max via `boss_lives`), shows a "revives!"
  message instead of a normal hit message.
- **Sadist talent**: on a crit, 30% chance to heal `(max_hp / 20).max(1)` HP
  ("Sadistic glee!").
- **Weapon wear**: `apply_weapon_wear(2)` on a crit, `apply_weapon_wear(1)`
  otherwise (`GameState::apply_weapon_wear`, `state.rs:484-503`, which
  handles the break/shatter message and clears `main_hand` if the material
  isn't repairable).

Note that `execute_melee_attack` does **not** itself increment `gs.turn` —
callers are responsible (see the table in §2).

### `execute_melee_grid_attack` (E-key grid melee, Ctrl+E → aim → Enter)

`combat.rs:93-113`. Looks up whichever enemy currently occupies
`(gs.melee_cursor_x, gs.melee_cursor_y)`; if found, delegates to
`execute_melee_attack`. If nothing is there, pushes a "Swing misses!"
message and a slash animation instead. Always ends with `gs.turn += 1`.

### Knight line-strike (`execute_knight_line`, `combat.rs:388-418`)

Bound to weapon types `Sword | Spear | Scimitar` via the `Q` key
(`app.rs:404-411` opens a `SpecialMeleeGrid` direction picker first). On
confirm:

- Direction is the sign of the vector from the player to the melee cursor
  (`dx = (cursor_x - player_x).signum()`, same for `dy`) — so the cursor is
  used purely to pick one of 8 directions, not a specific tile.
- Hits up to **2 tiles** in a straight line (`step in 1..=2`): `(player_x +
  dx*step, player_y + dy*step)`. Each occupied tile gets a full
  `execute_melee_attack` call (i.e. this can land 0, 1, or 2 separate melee
  attacks, each independently rolling crit/dodge/etc.).
- Empty tiles along the line still get a slash animation for visual
  feedback.
- +1 turn regardless of outcome.

### Barbarian sweep (`execute_barbarian_sweep`, `combat.rs:421-470`)

Bound to `WarHammer | DualAxe | Mace`. Unlike the other specials, this is
instant — no aim step, it just fires when `Q` is pressed
(`app.rs:412-418`).

- Damage base is computed once via `calc_melee_damage` (so it *can* crit —
  note the sweep uses the same crit-roll RNG draw as a normal attack, but the
  returned `is_crit` bool is explicitly discarded with `_is_crit`, so a
  "sweep crit" never shows the CRITICAL message or 1.5× stacks on top of the
  0.8× sweep multiplier beyond what `calc_melee_damage` already folded in).
- `sweep_base = (pre_def_dmg as f32 * 0.8).round() as i32` — 80% of normal
  pre-defense damage.
- Iterates all 8 neighboring tiles (`combat.rs:429-433`); for each occupied
  enemy tile, subtracts that enemy's own defense from `sweep_base`
  individually (`(sweep_base - enemy_def).max(1)`) and applies damage/kill
  handling inline (this duplicates most of `execute_melee_attack`'s body
  rather than calling it — crit-on-kill messaging, Sadist heal, and the
  broken-weapon pre-check are **not** re-run per target here, since the
  broken-weapon check already happened once before the loop started at the
  `Q`-key dispatch... actually note: `execute_barbarian_sweep` itself does
  **not** check `is_broken()` at all — see the Gotchas-adjacent note below).
- Empty neighbor tiles still get a slash animation.
- Weapon wear: flat `apply_weapon_wear(2)` once for the whole sweep
  (independent of how many targets were hit).
- +1 turn.

> **Note for anyone touching this:** `execute_barbarian_sweep` does not call
> the broken-weapon guard that `execute_melee_attack` and `fire_projectile`
> both have at their top. A broken weapon can currently still trigger a
> sweep (dealing `sweep_base` damage derived from `calc_melee_damage`, which
> itself doesn't check durability either). This wasn't in the reported bug
> list, but is worth confirming as intentional or not before/while touching
> this code.

### Assassin triple-hit (`execute_assassin_triple`, `combat.rs:473-497`)

Bound to `Dagger | Poniard | Estoc`, aimed via the `SpecialMeleeGrid` cursor
same as the Knight (`app.rs:944-957` looks up the enemy at the cursor tile
first — if nothing is there, it shows "Triple strike hits nothing!" and
costs a turn directly in `app.rs`, never calling into
`execute_assassin_triple` at all).

Once a target index `eidx` is resolved:

1. **Hit 1**: unconditional `execute_melee_attack`.
2. **Hit 2**: only if the target `.alive` after hit 1; 60% chance
   (`rng.range(0,99) < 60`); on failure, "Second strike misses!".
3. **Hit 3**: only if the target `.alive` after hit 2; 40% chance; on
   failure, "Third strike misses!".

Each successful hit is a fully independent `execute_melee_attack` call — it
re-rolls crit, re-checks weapon-broken, re-applies its own wear, etc. Only
one `gs.turn += 1` at the very end for the whole sequence, regardless of how
many of the up-to-3 hits actually landed.

### Weapon wear / durability interaction summary

- `WeaponStats::current_durability` decrements via `take_wear(amount)`
  (`item.rs:502-506`); reaching 0 sets `is_broken() == true`.
- All melee paths check `is_broken()` **before** attacking except the
  Barbarian sweep (see note above).
- Standard hit: 1 wear; crit: 2 wear (both melee attack and armor wear on
  the receiving side use the same 1-vs-2 pattern — see `ai.rs`
  `apply_enemy_attack`, §4/§6).
- Grid-attack "miss" does **not** wear the weapon (only `execute_melee_attack`
  wears it, and a miss on an empty tile never calls that function).
- `GameState::apply_weapon_wear` (`state.rs:484-503`) is the single place
  that turns a wear-to-zero event into a break/shatter message and clears
  `inventory.main_hand` when the material isn't repairable
  (`Material::is_repairable()`).

---

## 4. Ranged/magic combat

### `fire_projectile` (`combat.rs:166-266`)

Entered via the `F` key while a non-melee weapon is equipped, which opens
`GameMode::Targeting` (`app.rs:504-516`); pressing Enter in that mode calls
`fire_projectile`.

**Fixed-bug ordering:** the broken-weapon check now runs first, before any
weapon-specific branch:

```rust
let Some(w) = gs.inventory.equipped_weapon() else { return };

// Check if weapon is broken (before any weapon-specific behavior, so a
// broken Staff can't still be used to self-heal for free).
if w.is_broken() {
    gs.messages.push(("Your weapon is broken! Visit a Blacksmith to repair it.".into(), Color::Red));
    gs.targeting.deactivate();
    gs.mode = GameMode::Normal;
    return;
}
```
(`combat.rs:167-176`)

Previously the Cleric Staff self-heal branch (below) was checked first,
which meant a broken Staff could still be "fired" at your own tile to heal
for free, bypassing the repair requirement entirely. Now `is_broken()` short-
circuits before the self-heal branch is even reached, so a broken Staff
correctly refuses to fire *or* heal.

**Cleric Staff self-heal** (`combat.rs:178-194`): if the equipped weapon is
`WeaponType::Staff` and the targeting cursor is aimed at the player's own
tile, this branches into a heal instead of a shot:

- `min_heal = (max_hp / 50).max(1)`, `max_heal = (max_hp * 15 / 100).max(min_heal + 1)`.
- `heal = rng.range(min_heal, max_heal)`, capped so `hp` doesn't exceed `max_hp`.
- Costs 1 durability (`apply_weapon_wear(1)`) and **+1 turn**, immediately
  (no projectile animation — this branch returns before the path/step setup
  below runs at all).

**Normal shot resolution** (non-Staff-self-heal case):

1. `dist = hypot(cursor - player)`; `hit_chance(dist, weapon, stat_value)`
   (see §5) determines `chance`; `hit = rng.range(0,99) < chance`.
2. **Specialist bonus multipliers** — each requires both the matching weapon
   type *and* the matching subclass to be active:
   - **Hunter dual-shot**: `gs.hunter_dual_mode` toggled via `Q` on a Bow-family
     weapon, subclass `Hunter` → `dmg *= 2`, wear cost 4, message "Dual shot
     fired!", flag reset to `false` after firing.
   - **Crossbow multi-bolt**: `gs.crossbow_arrows_loaded > 0` (loaded via `Q`,
     which takes 2–4 turns per weapon variant to charge one arrow — see
     `app.rs:433-459`), subclass `RoyalCrossbowman` → `dmg *= crossbow_arrows_loaded`,
     wear cost equals the arrow count consumed, message "Multi-bolt fired!",
     `crossbow_arrows_loaded` reset to 0.
   - **Wand overcharge**: `gs.wand_charge > 0` (charged via `Q`, up to 3),
     subclass `Sorcerer` → `dmg *= (wand_charge + 1)` (so charge 1 = ×2,
     charge 3 = ×4), wear cost equals `wand_charge + 1`, message "Overcharged
     blast!", `wand_charge` reset to 0.
   - These three are mutually exclusive by weapon-type family, so at most one
     multiplier applies per shot.
3. Base damage before multipliers: `w.effective_damage(stat_value,
   subclass)`, plus **Reckless talent** `+20%` if applicable, applied before
   the specialist multipliers above.
4. On a miss, `damage = 0` and `target = None`; message "Missed!" — the
   projectile still animates along its full path (a miss is not "no
   projectile," it's a projectile that deals 0 damage on arrival, see
   `tick_projectile`'s arrow-interception branch which explicitly checks
   `damage > 0` before applying interception damage but still shows a
   "deflected" message on a 0-damage interception).
5. Weapon wear is applied via `apply_weapon_wear` with the mode-specific cost
   described above, and the mode flags are reset regardless of hit/miss.
6. `gs.projectile.path = projectile_path(player, cursor)` (see §5 — this
   excludes the player's own tile); `step = 0`; sets `ch`/`color` from the
   weapon; `is_ranged = (w.kind == WeaponKind::Ranged)` (this flag gates the
   arrow-interception mechanic — magic shots are never intercepted);
   `animating = true`.
7. Targeting is deactivated and mode returns to `Normal`. **No turn cost
   here** — see §2, the turn is charged when the animation resolves.

### `tick_projectile` (`combat.rs:268-380`)

Driven every animation frame from the main loop while
`gs.projectile.animating` is true (`app.rs:343-355`, ~25fps via
`poll_events(40)`).

**Fixed-bug ordering:** collision and interception are now checked against
`gs.projectile.step` *before* it is advanced, including `step == 0` (the
tile immediately adjacent to the shooter):

```rust
// Check the tile at the *current* step (including step 0, the tile right
// next to the shooter) before advancing — advancing first would skip
// collision/interception checks on that first tile every single shot.

// Wall collision.
if gs.projectile.step < gs.projectile.path.len() {
    let (wx, wy) = gs.projectile.path[gs.projectile.step];
    if !gs.game_map.is_transparent(wx, wy) { /* ... */ }
}

// Arrow interception for ranged projectiles.
if gs.projectile.is_ranged && gs.projectile.step < gs.projectile.path.len() {
    let (px, py) = gs.projectile.path[gs.projectile.step];
    /* ... */
}

gs.projectile.step += 1;
```
(`combat.rs:274-341`)

Previously `step` was advanced first and then checked, which meant the tile
right next to the shooter (`path[0]`) was never actually collision- or
interception-checked on any shot — a wall or a monster standing adjacent to
the player could never block/intercept a projectile. Now every tile in
`path`, including index 0, gets both checks before the projectile is allowed
to move past it.

Per tick, in order:

1. **Wall collision**: if `!game_map.is_transparent(path[step])`, the shot
   stops: `projectile.reset()`, "The projectile hits a wall!", `turn += 1`,
   `enemy_turn(...)` is called directly (this is one of the un-gated call
   sites — see §2), then a death check (`hp <= 0` → `player_died` +
   `discord.set_game_over`). Returns immediately — no further processing
   this tick.
2. **Arrow interception** (`gs.projectile.is_ranged` only — melee-thrown/
   magic shots skip this entirely): if some *other* living enemy (not the
   shot's own `target`) occupies `path[step]`, roll `rng.range(0,99) < 40`
   (40% interception chance). See §8 for how "not the shot's own target" is
   determined (an O(n²) self-lookup pattern worth knowing about). On a
   successful interception roll:
   - If `damage > 0`: applies the shot's damage to the interceptor instead
     of the intended target (kill handling, gold/XP, boss-death effects, all
     identical to a normal hit — messages say "Arrow intercepted!").
   - If `damage == 0` (the shot had already missed): "Arrow deflected by
     {name}!" with no damage applied.
   - Either way: `projectile.reset()`, `turn += 1`, `enemy_turn(...)`
     directly, death check. Returns immediately.
3. If neither collision nor interception fired this tick, `step += 1`.
4. **End of path**: if `step >= path.len()`, the shot has arrived.
   `animating = false`; if there's a live `target`, apply `damage` to it
   (damage-number animation, SFX, kill handling with boss-death-effects, or
   a "takes N damage" message with a hit-spark animation). `target = None`;
   `turn += 1`; `enemy_turn(...)` directly; death check.

Note that steps 1/2/4 are the only exit points that cost a turn — a tick
that neither collides, intercepts, nor reaches the end (i.e. the projectile
is still mid-flight) costs no turn and simply re-renders next frame.

### Projectile path/step/animation model

- `targeting::projectile_path(px, py, tx, ty)` (`targeting.rs:199-203`) wraps
  `bresenham_line` and **skips the first element** (`line.into_iter().skip(1)`)
  — the player's own tile is never part of the path, so `step == 0` in
  `tick_projectile` always refers to the first tile *away* from the shooter,
  not the shooter's own square.
- `ProjectileState::render_info()` (`state.rs:91-96`) clamps the render index
  to `path.len() - 1` so a `step` that has run past the end of the path
  (which shouldn't normally be observable given the animating flag is
  cleared at the same time) doesn't panic on out-of-bounds indexing.
- The projectile's glyph/color come from the equipped weapon at fire time
  (`w.projectile_char`, `w.projectile_color`), not from any fixed constant.

### Arrow interception mechanic (summary)

Only applies when `is_ranged` (physical arrows/bolts — not `WeaponKind::Magic`).
Any living enemy other than the shot's own intended target, standing on a
tile the projectile is about to pass through, has a flat **40%** chance per
tile to intercept the shot (taking the shot's damage itself, or "deflecting"
a shot that had already missed). This is a per-tile roll — a projectile
passing near multiple enemies along its line gets an independent 40% roll
against each occupied tile it steps through, in order.

### Class-specific ranged multipliers (recap table)

| Subclass | Weapon family | Trigger | Damage multiplier | Wear cost | Reset |
|---|---|---|---|---|---|
| Hunter | StealthBow / Bow / HuntingBow | `Q` toggles `hunter_dual_mode` | ×2 | 4 | flag cleared after firing |
| RoyalCrossbowman | LightCrossbow / Crossbow / MechCrossbow | `Q` loads 1 arrow over 2–4 turns (weapon-dependent), up to 3 loaded | ×`arrows_loaded` (1–3) | = arrows consumed | `crossbow_arrows_loaded = 0` |
| Sorcerer | Wand | `Q` adds 1 charge, up to 3 | ×(`wand_charge + 1`) (2×–4×) | = `wand_charge + 1` | `wand_charge = 0` |
| Cleric | Staff | aim at own tile, fire | n/a (heals instead) | 1 | n/a |

---

## 5. Targeting (`targeting.rs`)

### Cursor/aim model

`TargetingState` (`targeting.rs:13-50`) is a small piece of UI state: a
cursor position (world coordinates), an `active` flag, and an optional
`target_entity` index. `activate(px, py)` snaps the cursor to the player's
own position and clears any prior target; `move_cursor(dx, dy)` is a raw
offset with **no bounds checking or line-of-sight gating** at the state
level — `app.rs`'s `GameMode::Targeting` key handler just calls
`move_cursor` directly on WASD/arrow input (`app.rs:566-569`), so the cursor
can be moved arbitrarily far, including into walls or off any sensible
range; the only range feedback is visual (color-coded line/cursor, see
below) and the `hit_chance` falloff, not a hard clamp.

### Line drawing: Bresenham, not true LOS

`bresenham_line(x0, y0, x1, y1)` (`targeting.rs:54-80`) is a standard
integer Bresenham implementation returning every grid cell from start to end
inclusive. There is **no separate line-of-sight/FOV check** gating whether a
shot can be aimed through walls — the overlay will happily draw a line
straight through opaque terrain; the only thing that actually stops a shot
early is `tick_projectile`'s wall-collision check at fire/animate time
(`!game_map.is_transparent`). In other words: LOS is enforced reactively (the
projectile stops when it hits a wall tile) rather than proactively (the
targeting UI doesn't refuse to aim at a target behind a wall, or warn about
it beyond the color gradient in the overlay, which is purely range-based, not
occlusion-based).

### `hit_chance` (`targeting.rs:95-106`)

```rust
pub fn hit_chance(distance: f32, weapon: &WeaponStats, stat_value: u8) -> u8 {
    if distance <= 1.0 { return 95; }
    let ratio = (distance / weapon.range as f32).min(2.0);
    let base = 90.0 - 40.0 * ratio;
    let bonus = (stat_value as f32 - 4.0) * 3.0;
    (base + bonus).clamp(5.0, 95.0) as u8
}
```

- Point-blank (`distance <= 1.0`) is a flat 95%, bypassing the formula
  entirely.
- Otherwise, `ratio` is `distance / weapon.range`, capped at 2.0 (so firing
  at up to 2× a weapon's rated range still produces a finite, if bad,
  chance rather than going arbitrarily negative).
- `base` ranges from 90% (`ratio = 0`, i.e. adjacent-but-not-quite-1.0) down
  to 10% (`ratio = 2.0`, double range).
- `bonus` is ±3% per point the scaling stat is above/below 4 (so stat 4 is
  neutral, stat 10 is +18%, stat 1 is −9%).
- Final result clamped to `[5, 95]` — there is always at least a 5% chance
  and never more than 95%, regardless of stat or distance.

### Targeting overlay (`draw_targeting_overlay`, `targeting.rs:115-193`)

Purely a rendering function — draws the Bresenham line with directional box-
drawing characters (`line_char`, `targeting.rs:83-90`), colors each segment
green/yellow/red based on `distance <= range*0.6` / `<= range` / beyond, and
draws an `X` cursor plus a small HUD showing the target's name and computed
hit% (or just the hit% if no entity is under the cursor), plus a weapon info
line (grip, range, kind). No combat logic lives here — it reads
`hit_chance` and `entities` but doesn't mutate anything.

### `cycle_target` (`combat.rs:146-163`, uses `targeting` module's types)

Bound to `Tab` in Targeting mode. Builds a list of all `alive` enemies that
are currently visible (`gs.game_map.is_visible(e.x, e.y)`) — dead enemies
and enemies outside FOV are excluded entirely, not just deprioritized. Cycles
forward through that list: if the current `target_entity` is in the list,
advances to the next index (wrapping); otherwise starts at index 0. Snaps
the cursor to the chosen entity's exact tile and records it as
`target_entity`. Note that visibility is re-evaluated fresh every call — if
an enemy leaves FOV between cycles it simply drops out of the candidate list
rather than erroring.

### `projectile_path` (see §4 for the "skips the shooter's tile" detail)

Reiterated here since it lives in this file: `projectile_path(px, py, tx,
ty)` = `bresenham_line(...).skip(1)`. This is what makes `tick_projectile`'s
`step == 0` always the first tile *beyond* the player, which is the basis for
bug fix #1 in §4 (checking `step` before incrementing means that tile is now
actually checked).

---

## 6. Enemy AI (`ai.rs`)

### `enemy_turn` loop structure (`ai.rs:18-212`)

Called once per player turn (see §2). At the top of each call:

- `gs.tick_crossbow_loading()` — advances the player's crossbow charge timer
  (this lives on `GameState`, not per-enemy, but is ticked here because this
  is the "once per turn" hook).
- `total_def = gs.inventory.total_defense(character.subclass)` — computed
  once for the whole turn and reused for every enemy attack this turn (armor
  broken *during* this turn, e.g. mid-turn by one enemy's hit, does not
  retroactively affect `total_def` for other enemies acting later in the
  same turn — it's a per-turn snapshot).
- `entity_count = gs.entities.len()` — snapshotted **before** the loop
  starts; see §8 for why this matters (mid-turn summons).
- `player_dex = character.stats.dexterity as i32`.
- `tick_debris(gs)` — resolves any expired debris warnings (§6.6) before any
  enemy acts this turn.

Then it iterates `for i in 0..entity_count` (the snapshotted count, not
`gs.entities.len()` re-read each iteration):

- Skips dead entities (`!gs.entities[i].alive`).
- Skips non-enemy entities (destructures `EntityKind::Enemy`, `continue`s
  otherwise).
- Computes Chebyshev-ish `dist` as **Manhattan distance**
  (`(ex-px).abs() + (ey-py).abs()`), not Euclidean or Chebyshev.
- **Leash range**: `if dist > 8 && !is_boss { continue; }` — non-boss enemies
  more than 8 tiles away (Manhattan) do nothing this turn at all (no move,
  no attack). Bosses ignore this leash entirely and can act (and in
  particular, the Hobgoblin King's debris-hurl and the Necromancer's ranged
  cast) from any distance, subject to their own internal range checks.
- **AnimalFriend talent**: if the enemy `is_animal()` and a coin flip
  (`rng.range(0,1) == 0`, i.e. 50%) comes up true, the enemy is skipped
  entirely this turn (does not move or attack) — a passive "animals
  sometimes just don't bother you" effect.

From there, behavior branches by `MonsterKind` in strict `if` order (not a
`match`, so multiple kind-checks are tested sequentially per enemy — each
branch ends in `continue` once it applies, except the generic Rat King block
which falls through into the generic "Standard enemy AI" tail since Rat King
has no explicit `continue` in its own block — see below).

#### 6.1 Hobgoblin King (`ai.rs:51-74`)

- Increments its own `ai_state` every turn it's alive and acting (used purely
  as a turn counter here, not a phase machine with distinct states).
- If adjacent (`dist <= 1`): normal attack via `apply_enemy_attack`.
- Else if `ai_state % 3 == 0` (i.e. every 3rd turn it doesn't melee): hurls
  debris. Picks `rng.range(2,4)` debris count; for each, a random offset
  `dx, dy` in `[-6, 6]` from the King's own position; if that tile
  `is_walkable`, pushes `(tx, ty, 2)` onto `gs.debris_warnings` (2-turn fuse)
  and a warning-flash animation. Message: "The Hobgoblin King hurls debris!"
  (once, not per debris tile).
- `continue`s unconditionally after this block — the Hobgoblin King never
  falls into the generic movement AI.

#### 6.2 Cursed Necromancer (`ai.rs:77-121`)

- Increments `ai_state` every turn (again just a counter, not read
  elsewhere for this monster).
- If adjacent (`dist <= 1`): normal melee via `apply_enemy_attack`.
- Else if `dist <= 5 && game_map.is_visible(ex, ey)`: casts a ranged magic
  attack. **This is the flagged concern**: the damage is computed as
  `magic_dmg = (enemy_damage / 2).max(1)` and applied directly —
  `gs.hp -= magic_dmg` — with **no dodge roll and no defense subtraction**.
  Every other source of damage to the player (`apply_enemy_attack`, used by
  every other monster including this same Necromancer's own melee) rolls
  player dodge chance first and then subtracts `total_def`. The
  Necromancer's ranged cast skips both steps entirely, going straight from
  "half of base enemy damage" to HP loss. **Flag this as worth confirming is
  intentional** before any combat rewrite either preserves or "fixes" it —
  it could be deliberate ("this is unavoidable dark magic, dodge/armor don't
  help") or simply an oversight where the ranged branch was written without
  reusing `apply_enemy_attack`.
- Independently of the attack branches above, movement is distance-gated
  into two modes:
  - `dist <= 3`: **flees** — computes `flee_dx/dy` as the sign of
    `(enemy - player)` (i.e. away from the player) and tries three
    diagonal-then-cardinal candidate moves in order, taking the first
    walkable, non-blocked one.
  - `dist > 5`: **advances** — same pattern but toward the player
    (`(player - enemy).signum()`), also checking the destination isn't the
    player's own tile.
  - Note the gap: `3 < dist <= 5` results in **no movement** at all (neither
    fleeing nor advancing), only possibly the ranged cast from the `dist <=
    5` branch above. This "dead zone" appears to be an intentional kiting
    sweet spot (stand off at 4–5 tiles, cast, don't move) rather than a bug,
    but is worth noting since it's easy to misread as an off-by-one.
- `continue`s unconditionally after this block.

#### 6.3 Rat King (`ai.rs:124-144`)

- Reads `ai_state` and `hp_ratio = hp / max_hp`.
- At `hp_ratio <= 0.66` and `ai_state < 1`: sets `ai_state = 1`, summons up
  to 5 Rats near itself via `spawn::summon_near` (radius 3, up to 10
  placement attempts per rat — see `spawn.rs:138-160`), message + screen
  shake.
- At `hp_ratio <= 0.33` and `ai_state < 2`: sets `ai_state = 2`, summons up
  to 5 more Rats, stronger screen shake.
- **No `continue` at the end of this block** — after the summon checks (which
  may or may not have fired this turn), execution falls through into the
  generic "Standard enemy AI" tail at the bottom of the function (§6.5), so
  the Rat King also moves/attacks like a normal monster every turn using its
  own `damage`/`defense` stats, in addition to summoning at the two HP
  thresholds.
- On death, `handle_boss_death_effects` (`combat.rs:116-144`) specifically
  checks `mk == MonsterKind::RatKing` and kills all living `RatQueen`
  entities outright (`alive = false; blocks = false`), with the message "The
  Rat Queens scatter and flee!" — this is a hardcoded 1:1 coupling between
  these two `MonsterKind` variants, not a generic "minions die with their
  boss" system.

#### 6.4 Rat Queen (`ai.rs:147-169`)

This is the other half of the Rat King/Queen coupling, and it's worth
reading carefully if either monster type is ever touched independently:

```rust
if mk == Some(MonsterKind::RatQueen) {
    let king_pos = (0..gs.entities.len()).find(|&j| {
        gs.entities[j].alive && matches!(gs.entities[j].kind,
            EntityKind::Enemy(ref e) if e.monster_kind == Some(MonsterKind::RatKing))
    }).map(|j| (gs.entities[j].x, gs.entities[j].y));

    if let Some((kx, ky)) = king_pos {
        // attack player if adjacent AND within 2 tiles of the King;
        // otherwise move toward the King.
    }
    continue;
}
```

- Every Rat Queen, every turn, does a **linear scan of the entire live
  entity list** (`0..gs.entities.len()`, not the turn-start `entity_count`
  snapshot — this one re-reads the live length) looking for *any* living Rat
  King. This is O(n) per Queen per turn, so O(n·q) total if there are `q`
  Queens on the floor — not a performance concern at current entity counts,
  but worth knowing if entity counts grow substantially in a rewrite.
- **If no living Rat King is found anywhere in `gs.entities`, the Rat Queen
  does nothing at all this turn** — no movement, no attack, not even the
  generic fallback AI. The `if let Some((kx, ky)) = king_pos` has no `else`
  branch, and the block unconditionally `continue`s afterward regardless.
  This means: if a Rat Queen is somehow present without a Rat King (e.g. a
  future spawn table change, a save-file edit, or a future rewrite that
  spawns Queens independently), **that Queen becomes permanently inert** —
  it will never move or attack for the rest of that encounter. This is the
  coupling to flag before changing either monster type: Rat Queens are not
  self-sufficient AI actors, they are entirely dependent on a live Rat King
  existing somewhere in the entity list.
- When a King *is* found: `dist_to_king` is Manhattan distance from the
  Queen to the King. If the Queen is adjacent to the player (`dist <= 1`)
  *and* within 2 tiles of the King (`dist_to_king <= 2`), it attacks via
  `apply_enemy_attack`. Otherwise, if it's more than 1 tile from the King, it
  takes one step toward the King (not toward the player) using
  sign-of-difference movement, subject to walkability and
  `entity_blocks`/player-tile checks. If it's already within 1 tile of the
  King but not adjacent to the player, it simply does nothing that turn
  (stands its ground near the King).

#### 6.5 Standard enemy AI (`ai.rs:171-211`)

This is the fallback path for every `MonsterKind` not covered by a special
case above (and also what the Rat King falls through into):

- If adjacent (`dist <= 1`): `apply_enemy_attack`, then `continue`.
- Otherwise, compute `dx/dy` as sign-of-difference toward the player, and
  try a randomized order of the three "closing" moves
  (`(dx,0),(0,dy),(dx,dy)` vs. `(0,dy),(dx,0),(dx,dy)`, chosen by a coin
  flip each turn) — this randomization is purely to avoid all enemies
  visually converging via identical deterministic paths, not a stealth or
  unpredictability mechanic. Takes the first candidate that is walkable, not
  the player's own tile, and not blocked by another entity
  (`entity_blocks`, §8).
- If none of the three preferred moves worked, falls back to a single random
  wobble step: `wdx, wdy = rng.range(-1,1)` each (so also potentially `(0,0)`,
  a no-op "the monster just stands there" outcome), subject to the same
  walkability/blocking checks.

### `entity_blocks` (`ai.rs:214-216`)

```rust
pub(crate) fn entity_blocks(gs: &GameState, self_idx: usize, entity_count: usize, nx: i32, ny: i32) -> bool {
    (0..entity_count).any(|j| j != self_idx && gs.entities[j].alive
        && gs.entities[j].blocks && gs.entities[j].x == nx && gs.entities[j].y == ny)
}
```

A simple O(entity_count) scan used by every movement branch above to check
whether a candidate destination tile is occupied by another blocking entity.
Critically, it is bounded by the caller-supplied `entity_count` parameter —
always the turn-start snapshot from `enemy_turn`, **not** a fresh
`gs.entities.len()` — see §8 for the consequence of this when entities are
summoned mid-turn.

### `apply_enemy_attack` (`ai.rs:218-290`)

The shared "an enemy hits the player" resolution used by every monster kind
except the Necromancer's ranged cast (§6.2):

1. **Dodge**: `dodge_chance = (player_dex * 3).min(30)` percent; rolled
   against `rng.range(0,99)`. On a successful dodge: message "You dodge
   {name}'s attack!", cyan flash animation, **returns immediately — no
   damage, no armor wear, no SFX**.
2. **Crit**: `crit_chance = 15 if the attacker is_boss() else 8` (percent);
   rolled independently of dodge (dodge is checked first and short-circuits,
   so crit is only rolled if the attack wasn't dodged).
3. **Damage**: `attack_dmg = is_crit ? (raw_dmg*3+1)/2 : raw_dmg` (same
   ×1.5-rounded-up crit formula as player melee crits); then
   `dmg = (attack_dmg - total_def).max(1)` — again, minimum 1 regardless of
   armor.
4. **ThickSkin talent**: `dmg = (dmg - 1).max(1)` (flat −1, still floored at 1).
5. **Reckless talent**: `dmg = dmg + dmg/10` (+10% — yes, Reckless makes
   incoming damage *worse* too; it's a full glass-cannon talent, boosting
   both the player's own damage output elsewhere and damage taken here).
6. `gs.hp -= dmg`.
7. **Armor wear**: picks one random *equipped and armored* slot among the 4
   armor slots (`gs.inventory.armor[0..4]`, filtered to slots holding an item
   with `.armor.is_some()`) and applies wear to it: 2 on a crit, 1 otherwise.
   If that armor piece breaks (`take_wear` returns true) and its material
   isn't repairable, the slot is cleared entirely ("shattered beyond
   repair!"); otherwise just a "broke!" message (still equipped, presumably
   at reduced/zero effective defense from that point — defense reduction
   from a broken-but-still-equipped armor piece is handled wherever
   `effective_defense`/`total_defense` reads durability, not in this
   function). If no armor is equipped at all, this step is skipped
   entirely (empty `equipped_slots` list).
8. SFX + message (screen-shake on crit or on any hit exceeding half the
   attacker's raw damage; a colored cell-flash on the player's tile either
   way).

### Boss-death-effects hook

`handle_boss_death_effects` lives in `combat.rs` (`116-144`), not `ai.rs`,
but is the natural companion to this section since it's what fires whenever
`ai.rs`-driven combat (or player melee/ranged combat) kills a `MonsterKind`
that has boss-specific consequences:

- **Rat King** → kill all living Rat Queens (§6.3).
- **Hobgoblin King** → clear `gs.debris_warnings` entirely (any pending
  debris the King had queued up disappears with it).
- **Any boss** (`mk.is_boss()`): places a `Tile::stairs_down()` at the boss's
  death coordinates, refreshes `gs.glyphs`, screen-shake, a cell-flash on the
  new stairs tile, and a "press '>' to descend" message. This is the only
  way stairs appear on a boss floor — there is no separate stairs placement
  during boss-floor generation (confirm against `dungeon.rs` if that
  assumption needs revisiting, but nothing in `combat.rs`/`ai.rs` places
  stairs on a non-boss-kill path).

This function is called from every kill site across `combat.rs`: the end of
`execute_melee_attack`, the arrow-interception branch and the arrival branch
of `tick_projectile`, and the Barbarian sweep's per-target kill handling.

### Debris mechanics (`tick_debris`, `ai.rs:292-319`)

Debris warnings are `(x, y, turns_left: u8)` tuples stored in
`gs.debris_warnings`, seeded exclusively by the Hobgoblin King's attack
branch (§6.1) with a 2-turn fuse. `tick_debris` runs once per `enemy_turn`
call, **before** any individual enemy acts:

- Decrements `turns` for every warning; when a warning reaches exactly 0,
  it's marked expired.
- On expiry: pushes a "crash" animation at the tile, and **if the player is
  standing on that tile**, applies `rng.range(5, 12)` damage directly to
  `gs.hp` (no dodge, no defense — same direct-damage pattern as the
  Necromancer's ranged cast, though debris is presumably meant to be an
  environmental hazard rather than an "attack," so bypassing the combat
  pipeline reads as more clearly intentional here).
- **Then, separately, it iterates all living entities and checks if any
  enemy (other than a `HobgoblinKing`, which is explicitly excluded) is
  standing on the expiring debris tile — and if so, only pushes a "Debris
  hits {name}!" message. No damage is ever applied to that enemy.** This is
  the flagged "apparently unfinished" mechanic: the message implies debris
  should hurt enemies caught in the blast too, and the King itself is even
  explicitly excluded from being a valid target (presumably so it can't
  accidentally "hit itself" with its own debris), suggesting the damage
  application to enemies was intended but never written — only the
  message-and-exclusion scaffolding exists.
- Expired warnings are removed from `gs.debris_warnings` via `swap_remove`
  in reverse index order (correct pattern for removing multiple indices from
  a `Vec` without invalidating not-yet-processed indices, since `swap_remove`
  only disturbs the last element, and iterating `expired` in reverse ensures
  later original indices are removed before earlier ones shift).

---

## 7. Balance constants

If resuming the combat rewrite, these are the values currently in play and
where they live. Numbers below are as of this writing; treat this table as
the map of "everything you'd need to touch or explicitly decide to keep" for
a rebalance pass.

| Constant / formula | Value | Location |
|---|---|---|
| Player melee crit chance | `(luck*4).min(40)`%, +5 effective luck with SkilledGambler | `state.rs:457-459` (`calc_melee_damage`) |
| Player melee crit multiplier | `(dmg*3+1)/2` (~×1.5, rounds up) | `state.rs:461` |
| Reckless talent (damage dealt) | +20% (`+ dmg/5`) | `state.rs:453-455`, `combat.rs:233-234` (ranged) |
| Reckless talent (damage taken) | +10% (`+ dmg/10`) | `ai.rs:247-249` |
| Sadist talent heal-on-crit | 30% chance, `(max_hp/20).max(1)` HP | `combat.rs:80-85` |
| Melee minimum damage after defense | 1 (`(dmg - def).max(1)`) | `combat.rs:41`, `combat.rs:445` (sweep), `ai.rs:243` (enemy→player) |
| Weapon wear per melee hit | 1 normal / 2 crit | `combat.rs:88` |
| Weapon wear, Barbarian sweep | flat 2 (whole sweep) | `combat.rs:468` |
| Barbarian sweep damage | 80% of pre-defense melee damage (`* 0.8`) | `combat.rs:427` |
| Barbarian sweep radius | all 8 neighbors | `combat.rs:429-433` |
| Assassin triple-hit chances | hit 2: 60%, hit 3: 40% (both gated on target still alive) | `combat.rs:482`, `combat.rs:490` |
| Knight line-strike range | 2 tiles in the chosen direction | `combat.rs:402` |
| Hit chance, point-blank | flat 95% (`distance <= 1.0`) | `targeting.rs:96-98` |
| Hit chance, base formula | `90 - 40*min(dist/range, 2.0)`, clamped `[5,95]` | `targeting.rs:99-105` |
| Hit chance, stat bonus | `(stat - 4) * 3`% | `targeting.rs:104` |
| Hunter dual-shot | ×2 damage, 4 wear | `combat.rs:237, 253` |
| Crossbow multi-bolt | ×N damage where N = arrows loaded (max 3), wear = N | `combat.rs:238, 254` |
| Crossbow load time | LightCrossbow 2 turns / Crossbow 3 turns / MechCrossbow 4 turns, cap 3 loaded | `app.rs:433-459` |
| Wand overcharge | ×(charge+1) damage (max ×4 at charge 3), wear = charge+1, cap charge 3 | `combat.rs:239, 255`, `app.rs:461-469` |
| Cleric Staff self-heal range | `min = (max_hp/50).max(1)`, `max = (max_hp*15/100).max(min+1)` | `combat.rs:183-184` |
| Arrow interception chance | 40% per occupied tile along a ranged shot's path | `combat.rs:301-302` |
| Enemy leash range (non-boss) | 8 tiles Manhattan; bosses ignore this | `ai.rs:42` |
| AnimalFriend talent | 50% chance an "animal" `MonsterKind` skips its turn entirely | `ai.rs:44-48`, `entity.rs:275-282` for the `is_animal()` list |
| Player dodge chance | `(dex*3).min(30)`% | `ai.rs:228` |
| Enemy crit chance | 8% normal / 15% for bosses | `ai.rs:238` |
| Enemy crit multiplier | `(dmg*3+1)/2` (same formula as player) | `ai.rs:241` |
| ThickSkin talent | flat −1 damage taken, floored at 1 | `ai.rs:244-246` |
| Armor wear per hit taken | 1 normal / 2 crit, applied to one random equipped armor slot | `ai.rs:260` |
| Hobgoblin King debris cadence | every 3rd non-melee turn (`ai_state % 3 == 0`) | `ai.rs:59` |
| Hobgoblin King debris count/spread | `rng.range(2,4)` warnings, offset `[-6,6]` tiles from the King | `ai.rs:60-64` |
| Debris fuse | 2 turns from placement to detonation | `ai.rs:67` |
| Debris damage to player | `rng.range(5, 12)` | `ai.rs:300` |
| Necromancer ranged cast range | `dist <= 5` and target visible | `ai.rs:84` |
| Necromancer ranged cast damage | `(enemy_damage/2).max(1)`, applied with no dodge/defense | `ai.rs:86-87` |
| Necromancer flee/advance thresholds | flee if `dist <= 3`; advance if `dist > 5`; stand-and-cast in `4..=5` | `ai.rs:92-119` |
| Rat King summon thresholds | 66% HP and 33% HP, up to 5 rats each, radius 3 (10 placement attempts/rat) | `ai.rs:128-143`, `spawn.rs:138-160` |
| Rat Queen "protect the King" range | attacks only if `dist_to_king <= 2` (and adjacent to player) | `ai.rs:154` |
| Monster base stats / floor scaling | `(hp, dmg, def)` per `MonsterKind`, scaled by `1.0 + (floor-1)*0.08` | `entity.rs:162-196` |
| XP reward per `MonsterKind` | 3–20 for regular monsters, 100 for all 3 named bosses, 5 for Rat Queen | `entity.rs:206-233` |
| Weapon base durability | Melee 80 / Ranged 60 / Magic 50, before material/status multipliers | `item.rs:389-393` |

---

## 8. Gotchas

### The `entity_count` snapshot and mid-turn summon blindness

`enemy_turn` captures `entity_count = gs.entities.len()` once, at the very
top of the function, before any enemy has acted (`ai.rs:25`). It then loops
`for i in 0..entity_count` and passes that same fixed `entity_count` value
into every `entity_blocks(gs, i, entity_count, nx, ny)` call for the rest of
the turn.

The Rat King's summon logic (`spawn::summon_near`, called from within this
same loop at `ai.rs:130` and `ai.rs:138`) pushes brand-new `Entity` values
directly onto `gs.entities` — meaning `gs.entities.len()` grows mid-loop, but
`entity_count` does not. Two consequences:

1. **Newly summoned rats never act on the turn they're summoned.** The `for
   i in 0..entity_count` loop only ever visits indices that existed at the
   start of the turn, so a rat pushed to index `entity_count` (or beyond) is
   simply never reached this iteration. This is very likely the *intended*
   behavior (a freshly-summoned minion shouldn't get a "free" action the
   instant it's born) rather than a bug, but it's worth stating explicitly
   since it's a side effect of the snapshot rather than an explicit
   turn-order rule.
2. **Newly summoned rats are invisible to `entity_blocks` for the rest of
   this turn.** Because `entity_blocks` also bounds its scan to `0..entity_count`
   (the same stale value, passed through from `enemy_turn`), any enemy that
   acts *after* the Rat King in this same turn's iteration order can walk
   directly onto a tile a freshly-summoned rat now occupies — the collision
   check simply never sees it, since its index is out of the scanned range.
   This can produce two entities stacked on the same tile for the remainder
   of that turn (resolving itself naturally next turn once
   `enemy_turn` re-snapshots `entity_count` to include the new rats). If a
   combat rewrite changes summon timing or entity storage (e.g. a different
   collection, or in-place insertion instead of `push`), this stale-bound
   pattern is the thing to either preserve deliberately or fix consciously —
   don't let it become an accidental new bug in a different shape.

### The O(n²) self-index lookup for arrow interception

In `tick_projectile`'s interception check, excluding the projectile's own
intended target from being counted as an "interceptor" is done like this:

```rust
if let Some(intercepted) = gs.entities.iter().position(|e| {
    e.alive && e.x == px && e.y == py && matches!(e.kind, EntityKind::Enemy(_))
        && Some(gs.entities.iter().position(|ee| std::ptr::eq(ee, e)).unwrap_or(usize::MAX))
            != gs.projectile.target
}) { /* ... */ }
```
(`combat.rs:297-299`)

For every candidate entity `e` the outer `.position()` closure examines, it
runs a **second, nested** `.iter().position()` scan over the entire
`gs.entities` slice just to re-derive `e`'s own index via pointer identity
(`std::ptr::eq`), purely so it can compare that index against
`gs.projectile.target: Option<usize>`. This makes the whole exclusion check
O(n²) in the number of entities on the floor for a single tile check (and
it's invoked once per animation tick that lands on an occupied tile, not
just once per shot). At the entity counts this game currently spawns, this
is not a measurable performance problem, but it's a needlessly convoluted
way to answer "is this the same entity my projectile is already targeting?"
— the outer closure is already iterating with `.iter()`, which does not
give you an index directly, but `.iter().enumerate().position(...)` (or just
switching the outer call to `.iter().enumerate().find(...)` and comparing
`idx` directly) would get the same answer in O(n) without needing pointer
identity or a nested scan at all. Worth simplifying opportunistically if
this code is touched for other reasons, and definitely worth not copying
this pattern into new code.

### Other structural notes worth carrying into a rewrite

- **`is_broken()` checks are not uniformly applied.** `execute_melee_attack`
  and `fire_projectile` both guard on it up front; `execute_barbarian_sweep`
  does not (see §3.2's note) and neither does `calc_melee_damage` itself.
  Any rewrite that centralizes damage calculation should decide once whether
  durability gating belongs in the shared damage function or must remain a
  per-call-site responsibility, rather than continuing to split the
  difference.
- **Direct-HP-mutation bypasses of the dodge/defense pipeline** exist in
  three places: the Necromancer's ranged cast (§6.2), debris damage to the
  player (§6.6), and nowhere else — every other source of damage to the
  player routes through `apply_enemy_attack`. If a rewrite introduces a
  unified "deal damage to player" entry point, these two are the exceptions
  that would need an explicit decision (keep them raw, or fold them into the
  pipeline and accept that dodge/armor would then also mitigate magic/debris
  damage, which they currently do not).
- **`MonsterKind` behavior is dispatched with an `if`-chain of exact-match
  branches inside `enemy_turn`, not a trait or per-kind data table.** Adding
  a new boss/special monster today means adding another `if mk == Some(...)
  { ... continue; }` block near the top of the function, ahead of the
  generic tail. This works at the current scale (3 bosses + 1 boss-linked
  minion) but is the part of `ai.rs` most likely to need restructuring if
  the "new combat system" alluded to in the git history adds more bespoke
  monster behaviors.
