use super::tile::{GameMap, Tile};
use crate::engine::{Color, STYLE_DIM};

/// Minimal xorshift64 RNG.
struct SimpleRng(u64);

impl SimpleRng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn range(&mut self, min: i32, max: i32) -> i32 {
        if min >= max {
            return min;
        }
        let span = (max - min + 1) as u64;
        min + (self.next() % span) as i32
    }
}

/// Generate a procedural dungeon map using BSP-like room placement.
pub fn generate_procedural(width: u32, height: u32, seed: u64) -> GameMap {
    let mut map = GameMap::new(width, height);
    let mut rng = SimpleRng(seed);

    // Generate rooms
    let mut rooms: Vec<(u32, u32, u32, u32)> = Vec::new();
    for _ in 0..50 {
        let rw = rng.range(5, 15) as u32;
        let rh = rng.range(4, 10) as u32;
        let rx = rng.range(1, (width - rw - 1) as i32) as u32;
        let ry = rng.range(1, (height - rh - 1) as i32) as u32;

        let overlaps = rooms.iter().any(|&(ox, oy, ow, oh)| {
            rx < ox + ow + 2 && rx + rw + 2 > ox && ry < oy + oh + 2 && ry + rh + 2 > oy
        });

        if !overlaps {
            for row in ry..ry + rh {
                for col in rx..rx + rw {
                    let tile = if rng.range(0, 10) == 0 {
                        Tile::new(
                            super::tile::TileKind::Grass,
                            ',',
                            Color::DarkGreen,
                            Color::Black,
                        )
                    } else {
                        Tile::floor()
                    };
                    map.set(col, row, tile);
                }
            }
            rooms.push((rx, ry, rw, rh));
        }
    }

    // Connect rooms with corridors
    for i in 1..rooms.len() {
        let (ax, ay, aw, ah) = rooms[i - 1];
        let (bx, by, bw, bh) = rooms[i];
        let cx1 = ax + aw / 2;
        let cy1 = ay + ah / 2;
        let cx2 = bx + bw / 2;
        let cy2 = by + bh / 2;

        let (x_start, x_end) = if cx1 < cx2 { (cx1, cx2) } else { (cx2, cx1) };
        for col in x_start..=x_end {
            if map.get(col, cy1).kind.is_solid() {
                map.set(
                    col,
                    cy1,
                    Tile::new(super::tile::TileKind::Floor, '.', Color::DarkGray, Color::Black),
                );
            }
        }
        let (y_start, y_end) = if cy1 < cy2 { (cy1, cy2) } else { (cy2, cy1) };
        for row in y_start..=y_end {
            if map.get(cx2, row).kind.is_solid() {
                map.set(
                    cx2,
                    row,
                    Tile::new(super::tile::TileKind::Floor, '.', Color::DarkGray, Color::Black),
                );
            }
        }
    }

    // Decorations
    for _ in 0..200 {
        let x = rng.range(1, width as i32 - 1) as u32;
        let y = rng.range(1, height as i32 - 1) as u32;
        if map.get(x, y).kind == super::tile::TileKind::Floor && map.get(x, y).glyph.ch == '.' {
            let tile = match rng.range(0, 8) {
                0 => Tile::water(),
                1 => Tile::grass(),
                2 => Tile::new(super::tile::TileKind::Floor, '%', Color::DarkYellow, Color::Black),
                3 => Tile::new(super::tile::TileKind::Floor, '*', Color::DarkCyan, Color::Black),
                4 => Tile::door(),
                5 => Tile::stairs_down(),
                6 => Tile::stairs_up(),
                _ => Tile::new(super::tile::TileKind::Grass, ';', Color::DarkGreen, Color::Black),
            };
            map.set(x, y, tile);
        }
    }

    // Wall variations
    for y in 0..height {
        for x in 0..width {
            if map.get(x, y).kind == super::tile::TileKind::Wall {
                let variant = match ((x * 7 + y * 13) % 5) as u8 {
                    0 => Color::Rgb(60, 60, 70),
                    1 => Color::Rgb(50, 50, 60),
                    2 => Color::Rgb(70, 65, 60),
                    _ => Color::DarkGray,
                };
                map.set(x, y, Tile::styled(super::tile::TileKind::Wall, '#', variant, Color::Black, STYLE_DIM));
            }
        }
    }

    // Spawn in center of first room
    if let Some((rx, ry, rw, rh)) = rooms.first() {
        let sx = rx + rw / 2;
        let sy = ry + rh / 2;
        map.spawn = Some((sx, sy));
        map.set(sx, sy, Tile::floor());
    }

    map
}
