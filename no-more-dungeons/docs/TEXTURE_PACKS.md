# Texture Packs

A texture pack replaces the game's ASCII characters with real sprites. Packs are
a **desktop-only** feature — the browser build has no filesystem to read them
from and always renders in ASCII.

Nothing about a pack is compiled in: it's a folder you drop next to the game,
and the game picks it up on the next launch (or immediately, from the settings
screen).

## 1. Where packs live

```
no-more-dungeons.exe
saves/
texturepacks/
  demo/
    pack.txt
    tiles.png
  my-pack/
    pack.txt
    sheet.png
```

`texturepacks/` sits **next to the executable**, not next to the project source.
If you're running from a build tree that's `target/release/texturepacks/`.

Any folder containing a `pack.txt` shows up in **Settings → Textures**. Pick it
there with `A`/`D`; the change applies right away and is remembered.

A bundled `demo` pack ships with the game — it's deliberately plain, and is
meant to be read as a working example as much as played with.

## 2. `pack.txt`

The manifest is plain text. Lines starting with `#` are comments. Settings come
first as `key = value`, then a `[layout]` section describing the sheet.

```text
name      = My Pack
author    = You
tile_size = 16x16
sheet     = tiles.png

[layout]
wall,  floor, door,  water, shallow_water, grass, bone, gravel
moss,  stairs_down, stairs_up, anvil, shop_counter, loom, hunter_post, player
rat,   centipede, slime, toad, crocodile, snake, goblin, kobold
```

### Settings

| Key | Required | Meaning |
|---|---|---|
| `name` | no | Shown in the settings screen. Defaults to "Unnamed pack". |
| `author` | no | Credit line. Not displayed yet, but parsed. |
| `tile_size` | **yes** | Sprite size as `WIDTHxHEIGHT`, e.g. `16x16`. |
| `sheet` | **yes** | Image file, relative to the pack folder. PNG with alpha. |

### `[layout]`

Each line is one **row** of the sprite sheet; each comma-separated name is one
**column**, left to right. The text mirrors the image, so what you read is what
you see.

Use a dot (`.`) for a cell you want to leave empty:

```text
[layout]
wall, floor, ., door
```

Names are case-insensitive, and `-` and `_` are interchangeable, so
`Dark-Knight` and `dark_knight` both work.

## 3. Tile size

The pack's `tile_size` **becomes the game's cell size**. A 16×16 pack makes
every grid cell 16×16 pixels — including the cells holding UI text, where the
bitmap font glyph is centred inside the larger cell.

Two consequences worth knowing:

- **Bigger tiles mean fewer cells in the same window.** The window is resizable
  and the grid re-flows, so maximise it if a pack feels cramped.
- **The zoom halves for tiles 16px or larger**, so a 16×16 pack doesn't demand a
  2900px-wide window for the standard 90-column grid.

Sizes from 4×4 to 64×64 are accepted. Square tiles look best; the game doesn't
stretch sprites, so a non-square `tile_size` simply gives non-square cells.

## 4. Transparency and colour

Sprites are drawn **over the cell's background colour** with proper alpha
blending, so semi-transparent edges work. A fully transparent pixel leaves the
background showing through.

Sprites do **not** get recoloured by the game's foreground colour — what you
paint is what appears. They *are* darkened by field-of-view dimming, so distant
and remembered-but-unseen tiles fade exactly like the ASCII rendering does.

## 5. Partial packs are fine

Anything you don't provide keeps rendering as its original ASCII character:

- a name you never list in `[layout]`
- a cell you marked `.`
- rows you simply omit

So a pack that only replaces terrain is perfectly valid, and you can build up
coverage over time without ever shipping something broken.

## 6. Sprite names

47 sprites in total. This is also the order the demo pack lays them out.

### Terrain (15)

`wall` · `floor` · `door` · `water` · `shallow_water` · `grass` · `bone` ·
`gravel` · `moss` · `stairs_down` · `stairs_up` · `anvil` · `shop_counter` ·
`loom` · `hunter_post`

### Player (1)

`player`

### Monsters (24)

The Royal Sewer — `rat` · `centipede` · `slime` · `toad` · `crocodile` · `snake`

The Putrid Mines — `goblin` · `kobold` · `spider` · `bat` · `hobgoblin` ·
`orc` · `troll`

The Necro Limbo — `skeleton` · `zombie` · `wraith` · `ghoul` · `specter` ·
`lich` · `dark_knight`

Bosses and minions — `rat_king` · `hobgoblin_king` · `cursed_necromancer` ·
`rat_queen`

### Shopkeepers (4)

`npc_blacksmith` · `npc_seamstress` · `npc_merchant` · `npc_hunter`

> `npc_hunter` is the bounty-giving shopkeeper. It is **not** the Archer
> subclass also called Hunter — the player is always drawn as `player`,
> whatever their class.

### Objects and summons (3)

`chest` · `chest_open` · `imp`

## 7. What a pack can't change (yet)

- **UI text.** Menus, the stats panel and the message log always use the bitmap
  font. Only map cells carry sprites.
- **Per-zone variants.** `wall` is one sprite everywhere; the Sewer and the
  Necropolis share it. Zone-specific terrain would need a format extension.
- **Items lying on the floor and projectiles**, which still render as
  characters.
- **Animation.** One static sprite per id.

## 8. Errors

A pack that fails to load is reported on stderr, the setting is cleared, and the
game falls back to ASCII rather than refusing to start. Manifest errors name the
line:

```
texture pack `my-pack` could not be loaded: line 7: unknown sprite name `ratking`
```

Common causes: a typo in a sprite name (it's `rat_king`), a `tile_size` that
doesn't divide the sheet evenly, or a `[layout]` with more rows or columns than
the sheet actually holds.

## 9. Regenerating the demo pack

The demo pack is generated, not hand-drawn:

```bash
cargo run --example gen_demo_pack
```

This writes `texturepacks/demo/tiles.png` and `pack.txt` at the project root.
Copy that folder next to the executable to use it.
