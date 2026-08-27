//! Generates the bundled demo texture pack (`texturepacks/demo/`).
//!
//! Run with `cargo run --example gen_demo_pack`. Creature sprites are drawn
//! from shared 16×16 silhouettes recoloured per creature, so a handful of
//! shapes covers the whole bestiary; terrain is generated procedurally.
//! The point is a pack that loads, reads clearly, and doubles as a template —
//! not finished production art.

use image::{Rgba, RgbaImage};

const T: u32 = 16; // tile size
const COLS: u32 = 8;

// Palette slots used by the silhouettes:
//   '1' outline / shadow   '2' body   '3' highlight   '4' accent (eyes, teeth)
//   '.' transparent
type Shape = [&'static str; 16];

// ── Creature silhouettes ────────────────────────────────────────────

const HUMANOID: Shape = [
    "................",
    "................",
    ".....111111.....",
    "....13222231....",
    "....12333321....",
    "....14222241....",
    "....12222221....",
    ".....122221.....",
    "...1112222111...",
    "..131222222131..",
    "..121222222121..",
    ".....122221.....",
    ".....12..21.....",
    ".....12..21.....",
    "....111..111....",
    "................",
];

const CROWNED_HUMANOID: Shape = [
    "................",
    "....4.4.4.4.....",
    "....4444444.....",
    "....13222231....",
    "....12333321....",
    "....14222241....",
    "....12222221....",
    ".....122221.....",
    "...1112222111...",
    "..131222222131..",
    "..121222222121..",
    ".....122221.....",
    ".....12..21.....",
    ".....12..21.....",
    "....111..111....",
    "................",
];

const BIG_HUMANOID: Shape = [
    "................",
    "....11111111....",
    "...1322222231...",
    "...1233333321...",
    "...1422222241...",
    "...1223333221...",
    "....12222221....",
    "..111222222111..",
    ".131222222222131",
    ".121222222222121",
    ".11.12222221.11.",
    "....12222221....",
    "....12....21....",
    "....12....21....",
    "...111....111...",
    "................",
];

const QUADRUPED: Shape = [
    "................",
    "................",
    "................",
    "..........1111..",
    ".111111111322231",
    "132222222242231.",
    "12333333322231..",
    "12222222222231..",
    ".111111111111...",
    "..12..12..12....",
    "..12..12..12....",
    "..11..11..11....",
    "................",
    "................",
    "................",
    "................",
];

const SERPENT: Shape = [
    "................",
    "................",
    "......11111.....",
    ".....1322231....",
    ".....1242231....",
    "......122231....",
    "....11122231....",
    "...13222231.....",
    "...1223311......",
    "...1221.........",
    "..11221.........",
    "..13221.........",
    "..12221.........",
    "..112211........",
    "...122222211....",
    "....11111111....",
];

const BLOB: Shape = [
    "................",
    "................",
    "................",
    "......1111......",
    "....11333311....",
    "...1332222331...",
    "..133224422331..",
    "..132222222231..",
    ".13222222222231.",
    ".12222222222221.",
    ".12222222222221.",
    ".13222222222231.",
    "..133222222331..",
    "...1133333311...",
    ".....111111.....",
    "................",
];

const BUG: Shape = [
    "................",
    "................",
    "..1..........1..",
    "..11........11..",
    "...11.1111.11...",
    "....11322311....",
    "...11422411.....",
    "..1112222211....",
    ".11.1322231.11..",
    "1...12222221...1",
    "....13222231....",
    "...111222111....",
    "..11.111111.11..",
    "..1...1..1...1..",
    "................",
    "................",
];

const FLYER: Shape = [
    "................",
    "................",
    "..11........11..",
    ".1321......1231.",
    "13221.1111.12231",
    "1322113223112231",
    "1222212442122221",
    "1322112222112231",
    ".1321.122221.131",
    "..11..122221..1.",
    "......112211....",
    ".......1221.....",
    ".......1111.....",
    "................",
    "................",
    "................",
];

const SKELETON: Shape = [
    "................",
    "................",
    ".....111111.....",
    "....13333331....",
    "....14133141....",
    "....13333331....",
    ".....131131.....",
    "......1331......",
    "...1113333111...",
    "...1313333131...",
    "...1.133331.1...",
    "......13331.....",
    ".....131.131....",
    ".....131.131....",
    "....111...111...",
    "................",
];

const GHOST: Shape = [
    "................",
    "................",
    ".....111111.....",
    "....13333331....",
    "...1334114331...",
    "...1334114331...",
    "...1333333331...",
    "...1332222331...",
    "..133222222331..",
    "..132222222231..",
    "..122222222221..",
    "..122222222221..",
    "..121221221221..",
    "..11.11.11.11...",
    "................",
    "................",
];

const ROBED: Shape = [
    "................",
    "................",
    "......1111......",
    ".....133331.....",
    ".....141141.....",
    ".....133331.....",
    "....11322311....",
    "...1332222331...",
    "..133222222331..",
    "..132222222231..",
    ".13222222222231.",
    ".12222222222221.",
    ".12222222222231.",
    ".13222222222221.",
    ".11111111111111.",
    "................",
];

const CROWNED: Shape = [
    "................",
    "..........4.4...",
    "..........444...",
    "..........1111..",
    ".111111111322231",
    "132222222242231.",
    "12333333322231..",
    "12222222222231..",
    ".111111111111...",
    "..12..12..12....",
    "..12..12..12....",
    "..11..11..11....",
    "................",
    "................",
    "................",
    "................",
];

const PLAYER: Shape = [
    "................",
    "......1111......",
    ".....133331.....",
    ".....141141.....",
    ".....133331.....",
    "...111222111....",
    "..132222222231..",
    "..132222222231..",
    "..13.122221.31..",
    "..11.122221.11..",
    ".....122221.....",
    ".....12..21.....",
    ".....12..21.....",
    "....131..131....",
    "....111..111....",
    "................",
];

const IMP: Shape = [
    "................",
    "................",
    "....1......1....",
    "....11....11....",
    ".....111111.....",
    "....13322331....",
    "....14211241....",
    "....13322331....",
    "...1112222111...",
    "...1322222231...",
    "...1.122221.1...",
    ".....12..21.....",
    "....111..111....",
    "................",
    "................",
    "................",
];

/// Blend `c` toward black (`f` < 1) or white (`f` > 1).
fn shade(c: (u8, u8, u8), f: f32) -> Rgba<u8> {
    let ch = |v: u8| -> u8 {
        if f <= 1.0 {
            (v as f32 * f).round().clamp(0.0, 255.0) as u8
        } else {
            let t = f - 1.0;
            (v as f32 + (255.0 - v as f32) * t).round().clamp(0.0, 255.0) as u8
        }
    };
    Rgba([ch(c.0), ch(c.1), ch(c.2), 255])
}

/// Stamp a silhouette at a sheet cell, recoloured from a base colour.
fn draw_shape(img: &mut RgbaImage, col: u32, row: u32, shape: &Shape, base: (u8, u8, u8), accent: Rgba<u8>) {
    let p1 = shade(base, 0.45);
    let p2 = shade(base, 1.0);
    let p3 = shade(base, 1.35);
    let ox = col * T;
    let oy = row * T;
    for (y, line) in shape.iter().enumerate() {
        for (x, chr) in line.chars().enumerate() {
            if x as u32 >= T || y as u32 >= T {
                continue;
            }
            let px = match chr {
                '1' => p1,
                '2' => p2,
                '3' => p3,
                '4' => accent,
                _ => continue, // '.' and stray spaces stay transparent
            };
            img.put_pixel(ox + x as u32, oy + y as u32, px);
        }
    }
}

/// Deterministic per-pixel jitter so terrain doesn't look flat.
fn noise(x: u32, y: u32, seed: u32) -> u32 {
    let mut n = x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263) ^ seed.wrapping_mul(2_246_822_519);
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    n ^ (n >> 16)
}

/// Fill a cell using a closure over local tile coordinates.
fn draw_tile<F: Fn(u32, u32) -> Rgba<u8>>(img: &mut RgbaImage, col: u32, row: u32, f: F) {
    for y in 0..T {
        for x in 0..T {
            img.put_pixel(col * T + x, row * T + y, f(x, y));
        }
    }
}

fn main() {
    // 47 sprites over 8 columns → 6 rows.
    let rows = 6;
    let mut img = RgbaImage::new(COLS * T, rows * T);

    // ── Row 0: terrain ──
    // wall — stone blocks with mortar joints
    draw_tile(&mut img, 0, 0, |x, y| {
        let course = y / 8;
        let brick_x = if course % 2 == 0 { x } else { (x + 8) % 16 };
        if y % 8 == 0 || brick_x % 8 == 0 {
            Rgba([44, 42, 48, 255]) // mortar
        } else {
            let v = 92 + (noise(x, y, 1) % 22) as u8;
            Rgba([v, v.saturating_sub(6), v.saturating_sub(16), 255])
        }
    });
    // floor — dark ground with grit
    draw_tile(&mut img, 1, 0, |x, y| {
        let n = noise(x, y, 2) % 100;
        let v = if n < 8 { 60 } else { 38 + (n % 10) as u8 };
        Rgba([v, v.saturating_sub(2), v.saturating_sub(6), 255])
    });
    // door — planks with iron bands
    draw_tile(&mut img, 2, 0, |x, y| {
        if x < 2 || x > 13 { return Rgba([40, 34, 28, 255]); }
        if y == 4 || y == 11 { return Rgba([70, 70, 78, 255]); }
        let v = if x % 4 == 0 { 88 } else { 116 + (noise(x, y, 3) % 12) as u8 };
        Rgba([v, (v as f32 * 0.65) as u8, (v as f32 * 0.38) as u8, 255])
    });
    // water — deep, with wave banding
    draw_tile(&mut img, 3, 0, |x, y| {
        let wave = ((x as f32 * 0.8 + y as f32 * 1.9).sin() * 3.0) as i32;
        let v = (58 + wave * 8).clamp(30, 120) as u8;
        Rgba([v / 4, v / 2, v.saturating_add(70), 255])
    });
    // shallow water — lighter, sandier bed
    draw_tile(&mut img, 4, 0, |x, y| {
        let wave = ((x as f32 * 1.1 + y as f32 * 1.4).sin() * 3.0) as i32;
        let v = (96 + wave * 7).clamp(60, 160) as u8;
        Rgba([v / 3, (v as u32 * 3 / 4) as u8, v.saturating_add(50), 255])
    });
    // grass — tufts over dark soil
    draw_tile(&mut img, 5, 0, |x, y| {
        let n = noise(x, y, 5) % 100;
        if n < 26 { Rgba([46, 96 + (n % 30) as u8, 40, 255]) } else { Rgba([32, 44, 30, 255]) }
    });
    // bone — pale shards
    draw_tile(&mut img, 6, 0, |x, y| {
        let n = noise(x, y, 6) % 100;
        if n < 20 { Rgba([196, 190, 168, 255]) } else if n < 30 { Rgba([150, 144, 126, 255]) } else { Rgba([40, 38, 40, 255]) }
    });
    // gravel — loose stone
    draw_tile(&mut img, 7, 0, |x, y| {
        let n = noise(x, y, 7) % 100;
        let v = if n < 30 { 96 } else if n < 55 { 72 } else { 50 };
        Rgba([v, v, (v as f32 * 0.9) as u8, 255])
    });

    // ── Row 1: terrain continued + player ──
    // moss
    draw_tile(&mut img, 0, 1, |x, y| {
        let n = noise(x, y, 8) % 100;
        if n < 40 { Rgba([54, 84 + (n % 24) as u8, 46, 255]) } else { Rgba([38, 46, 36, 255]) }
    });
    // stairs down — receding steps
    draw_tile(&mut img, 1, 1, |x, y| {
        let step = y / 4;
        let inset = step * 2;
        if x < inset || x >= 16 - inset { return Rgba([26, 24, 26, 255]); }
        let v = (150u32).saturating_sub(step as u32 * 34) as u8;
        if y % 4 == 0 { Rgba([v / 2, v / 2, v / 2, 255]) } else { Rgba([v, v, v.saturating_sub(8), 255]) }
    });
    // stairs up — ascending steps
    draw_tile(&mut img, 2, 1, |x, y| {
        let step = (15 - y) / 4;
        let inset = step * 2;
        if x < inset || x >= 16 - inset { return Rgba([26, 24, 26, 255]); }
        let v = (150u32).saturating_sub(step as u32 * 34) as u8;
        if y % 4 == 3 { Rgba([v / 2, v / 2, v / 2, 255]) } else { Rgba([v, v, v.saturating_sub(8), 255]) }
    });
    // anvil
    draw_tile(&mut img, 3, 1, |x, y| {
        let body = (y >= 5 && y <= 7 && x >= 2 && x <= 13)
            || (y >= 8 && y <= 9 && x >= 5 && x <= 10)
            || (y >= 10 && y <= 12 && x >= 3 && x <= 12);
        if body { Rgba([84, 84, 92, 255]) } else if y >= 13 && x >= 2 && x <= 13 { Rgba([48, 40, 32, 255]) } else { Rgba([0, 0, 0, 0]) }
    });
    // shop counter
    draw_tile(&mut img, 4, 1, |x, y| {
        if y >= 6 && y <= 8 { Rgba([150, 108, 60, 255]) }
        else if y > 8 && y <= 14 && (x % 5 != 0) { Rgba([104, 74, 42, 255]) }
        else if y > 8 && y <= 14 { Rgba([70, 50, 28, 255]) }
        else { Rgba([0, 0, 0, 0]) }
    });
    // loom
    draw_tile(&mut img, 5, 1, |x, y| {
        let frame = x == 2 || x == 13 || y == 2 || y == 13;
        let thread = (x > 2 && x < 13 && y > 2 && y < 13) && (x % 3 == 0);
        if frame { Rgba([120, 86, 48, 255]) } else if thread { Rgba([190, 170, 210, 255]) } else { Rgba([0, 0, 0, 0]) }
    });
    // hunter post — notice board
    draw_tile(&mut img, 6, 1, |x, y| {
        if x >= 7 && x <= 8 && y >= 8 { Rgba([90, 66, 38, 255]) }
        else if y >= 2 && y <= 9 && x >= 2 && x <= 13 {
            if y == 2 || y == 9 || x == 2 || x == 13 { Rgba([110, 82, 46, 255]) } else { Rgba([206, 196, 168, 255]) }
        } else { Rgba([0, 0, 0, 0]) }
    });
    draw_shape(&mut img, 7, 1, &PLAYER, (232, 196, 92), Rgba([40, 30, 20, 255]));

    // ── Rows 2–4: monsters ──
    let eyes = Rgba([224, 64, 56, 255]);
    let dark_eyes = Rgba([30, 26, 30, 255]);
    let monsters: &[(&Shape, (u8, u8, u8), Rgba<u8>)] = &[
        (&QUADRUPED, (140, 100, 60), eyes),        // rat
        (&SERPENT, (160, 80, 40), eyes),           // centipede
        (&BLOB, (85, 200, 85), dark_eyes),         // slime
        (&QUADRUPED, (60, 140, 60), dark_eyes),    // toad
        (&QUADRUPED, (50, 120, 50), eyes),         // crocodile
        (&SERPENT, (80, 160, 40), eyes),           // snake
        (&HUMANOID, (100, 180, 60), eyes),         // goblin
        (&HUMANOID, (180, 120, 60), eyes),         // kobold
        (&BUG, (110, 80, 110), eyes),              // spider
        (&FLYER, (120, 96, 140), eyes),            // bat
        (&HUMANOID, (120, 160, 40), eyes),         // hobgoblin
        (&BIG_HUMANOID, (60, 140, 60), eyes),      // orc
        (&BIG_HUMANOID, (96, 132, 96), eyes),      // troll
        (&SKELETON, (226, 222, 208), dark_eyes),   // skeleton
        (&HUMANOID, (100, 140, 80), dark_eyes),    // zombie
        (&GHOST, (150, 150, 210), Rgba([120, 220, 255, 255])), // wraith
        (&HUMANOID, (130, 108, 150), eyes),        // ghoul
        (&GHOST, (190, 190, 228), Rgba([160, 240, 255, 255])), // specter
        (&ROBED, (200, 160, 255), Rgba([120, 255, 200, 255])), // lich
        (&BIG_HUMANOID, (92, 92, 132), Rgba([255, 90, 60, 255])), // dark knight
        (&CROWNED, (190, 150, 60), eyes),          // rat king
        (&CROWNED_HUMANOID, (214, 84, 72), eyes),  // hobgoblin king
        (&ROBED, (222, 90, 222), Rgba([120, 255, 160, 255])), // cursed necromancer
        (&CROWNED, (180, 130, 80), eyes),          // rat queen
    ];
    for (i, (shape, base, accent)) in monsters.iter().enumerate() {
        let slot = 16 + i as u32; // continues after row 1's 8 cells
        draw_shape(&mut img, slot % COLS, slot / COLS, shape, *base, *accent);
    }

    // ── Row 5: NPCs, chests, imp ──
    let npc_base = (196, 150, 74);
    for (i, accent) in [
        Rgba([120, 120, 132, 255]), // blacksmith — iron
        Rgba([190, 170, 210, 255]), // seamstress — thread
        Rgba([230, 200, 90, 255]),  // merchant — coin
        Rgba([120, 180, 90, 255]),  // hunter — leaf
    ]
    .iter()
    .enumerate()
    {
        draw_shape(&mut img, i as u32, 5, &HUMANOID, npc_base, *accent);
    }
    // chest (closed)
    draw_tile(&mut img, 4, 5, |x, y| {
        if y < 3 || y > 13 || x < 2 || x > 13 { return Rgba([0, 0, 0, 0]); }
        if y <= 5 { return Rgba([140, 98, 50, 255]); }
        if y == 6 || y == 7 { return Rgba([176, 142, 62, 255]); }
        if x >= 7 && x <= 8 && y >= 6 && y <= 9 { return Rgba([232, 200, 96, 255]); }
        Rgba([112, 78, 40, 255])
    });
    // chest (open) — lid tipped back, empty interior showing
    draw_tile(&mut img, 5, 5, |x, y| {
        if x < 2 || x > 13 { return Rgba([0, 0, 0, 0]); }
        if y >= 1 && y <= 3 { return Rgba([96, 66, 34, 255]); }    // raised lid
        if y == 4 { return Rgba([150, 118, 54, 255]); }            // lid rim
        if y >= 6 && y <= 13 {
            // dark interior with a lit front wall
            if y >= 11 { return Rgba([120, 84, 44, 255]); }
            if x == 2 || x == 13 { return Rgba([96, 66, 34, 255]); }
            return Rgba([46, 32, 18, 255]);
        }
        Rgba([0, 0, 0, 0])
    });
    draw_shape(&mut img, 6, 5, &IMP, (190, 70, 210), Rgba([255, 220, 120, 255]));

    // ── Write the pack ──
    let dir = std::path::Path::new("texturepacks/demo");
    std::fs::create_dir_all(dir).expect("create pack dir");
    img.save(dir.join("tiles.png")).expect("save sheet");

    let manifest = "\
# ══════════════════════════════════════════════════════════════
#  No More Dungeons — texture pack manifest
# ══════════════════════════════════════════════════════════════
#
#  Lines starting with '#' are comments and are ignored.
#
#  Settings come first as `key = value`, then a [layout] section
#  that mirrors the sprite sheet: one line per row of the image,
#  names separated by commas, left to right.
#
#  Use a dot (.) for a cell you want to leave empty. Any sprite
#  you don't list keeps rendering as its original ASCII letter,
#  so you can ship a pack that only replaces part of the game.

name      = Demo Pack
author    = No More Dungeons
tile_size = 16x16
sheet     = tiles.png

[layout]
# Terrain
wall,  floor, door,  water, shallow_water, grass, bone, gravel
moss,  stairs_down, stairs_up, anvil, shop_counter, loom, hunter_post, player

# Monsters — The Royal Sewer, then The Putrid Mines
rat,   centipede, slime, toad, crocodile, snake, goblin, kobold
spider, bat, hobgoblin, orc, troll, skeleton, zombie, wraith

# Monsters — The Necro Limbo, then bosses
ghoul, specter, lich, dark_knight, rat_king, hobgoblin_king, cursed_necromancer, rat_queen

# Shopkeepers, containers and summons
npc_blacksmith, npc_seamstress, npc_merchant, npc_hunter, chest, chest_open, imp, .
";
    std::fs::write(dir.join("pack.txt"), manifest).expect("write manifest");

    println!("wrote {}/tiles.png ({}x{}) and pack.txt", dir.display(), COLS * T, rows * T);
}
