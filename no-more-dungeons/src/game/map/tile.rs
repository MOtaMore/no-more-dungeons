use serde::{Serialize, Deserialize};
use crate::engine::{Color, Glyph, STYLE_DIM, STYLE_NONE};

/// The kind of terrain a tile represents.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum TileKind {
    /// Solid wall — blocks movement and sight.
    Wall,
    /// Open floor — walkable.
    Floor,
    /// Door — walkable, may block sight when closed.
    Door,
    /// Water — walkable (slow) or blocking depending on depth.
    Water,
    /// Shallow water — purely decorative, walkable.
    ShallowWater,
    /// Grass / vegetation — walkable, decorative.
    Grass,
    /// Bone-covered floor (Necropolis decoration).
    Bone,
    /// Gravel floor (Mines decoration).
    Gravel,
    /// Moss-covered floor (Mines decoration).
    Moss,
    /// Stairs going down to the next level.
    StairsDown,
    /// Stairs going up to the previous level.
    StairsUp,
    /// Blacksmith anvil (NPC location).
    Anvil,
    /// Shop counter (Merchant NPC location).
    ShopCounter,
    /// Seamstress loom (NPC location).
    Loom,
    /// Hunter post (NPC location).
    HunterPost,
    /// Void / out of bounds — nothing here.
    Void,
}

impl TileKind {
    /// Which texture-pack sprite replaces this tile, if any. `Void` has no
    /// sprite — it's empty space and stays blank.
    pub fn sprite(self) -> Option<crate::game::texturepack::SpriteKind> {
        use crate::game::texturepack::SpriteKind as S;
        Some(match self {
            TileKind::Wall => S::Wall,
            TileKind::Floor => S::Floor,
            TileKind::Door => S::Door,
            TileKind::Water => S::Water,
            TileKind::ShallowWater => S::ShallowWater,
            TileKind::Grass => S::Grass,
            TileKind::Bone => S::Bone,
            TileKind::Gravel => S::Gravel,
            TileKind::Moss => S::Moss,
            TileKind::StairsDown => S::StairsDown,
            TileKind::StairsUp => S::StairsUp,
            TileKind::Anvil => S::Anvil,
            TileKind::ShopCounter => S::ShopCounter,
            TileKind::Loom => S::Loom,
            TileKind::HunterPost => S::HunterPost,
            TileKind::Void => return None,
        })
    }

    /// Whether this tile blocks movement by default.
    pub fn is_solid(&self) -> bool {
        matches!(self, TileKind::Wall | TileKind::Void)
    }

    /// Whether this tile blocks line of sight by default.
    pub fn is_opaque(&self) -> bool {
        matches!(self, TileKind::Wall | TileKind::Void)
    }
}

/// A single map tile with its type, visual representation, and physical
/// properties.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Tile {
    pub kind: TileKind,
    pub glyph: Glyph,
    /// Explicit solid override (if `None`, inferred from `kind`).
    pub solid: Option<bool>,
    /// Explicit opaque override (if `None`, inferred from `kind`/solid).
    pub opaque: Option<bool>,
}

impl Tile {
    pub fn new(kind: TileKind, ch: char, fg: Color, bg: Color) -> Self {
        Self {
            kind,
            glyph: Glyph::new(ch, fg, bg),
            solid: None,
            opaque: None,
        }
    }

    pub fn styled(kind: TileKind, ch: char, fg: Color, bg: Color, style: u8) -> Self {
        Self {
            kind,
            glyph: Glyph::styled(ch, fg, bg, style),
            solid: None,
            opaque: None,
        }
    }

    /// Whether this tile blocks movement.
    pub fn is_solid(&self) -> bool {
        self.solid.unwrap_or_else(|| self.kind.is_solid())
    }

    /// Whether this tile blocks line of sight.
    pub fn is_opaque(&self) -> bool {
        self.opaque.unwrap_or_else(|| self.is_solid())
    }

    pub fn wall() -> Self {
        Self::styled(TileKind::Wall, '#', Color::DarkGray, Color::Black, STYLE_DIM)
    }

    pub fn floor() -> Self {
        Self::new(TileKind::Floor, '.', Color::Gray, Color::Black)
    }

    pub fn door() -> Self {
        Self::new(TileKind::Door, '+', Color::DarkYellow, Color::Black)
    }

    pub fn water() -> Self {
        Self::new(TileKind::Water, '~', Color::DarkBlue, Color::Black)
    }

    pub fn shallow_water() -> Self {
        Self::new(TileKind::ShallowWater, '~', Color::DarkCyan, Color::Black)
    }

    pub fn grass() -> Self {
        Self::new(TileKind::Grass, '"', Color::DarkGreen, Color::Black)
    }

    pub fn bone() -> Self {
        Self::new(TileKind::Bone, ',', Color::Rgb(180, 160, 130), Color::Black)
    }

    pub fn gravel() -> Self {
        Self::new(TileKind::Gravel, ':', Color::Rgb(140, 120, 90), Color::Black)
    }

    pub fn moss() -> Self {
        Self::new(TileKind::Moss, '"', Color::Rgb(60, 120, 50), Color::Black)
    }

    pub fn stairs_down() -> Self {
        Self::new(TileKind::StairsDown, '>', Color::White, Color::Black)
    }

    pub fn stairs_up() -> Self {
        Self::new(TileKind::StairsUp, '<', Color::White, Color::Black)
    }

    pub fn anvil() -> Self {
        Self::new(TileKind::Anvil, '&', Color::DarkYellow, Color::Black)
    }

    pub fn shop_counter() -> Self {
        Self::new(TileKind::ShopCounter, '$', Color::DarkYellow, Color::Black)
    }

    pub fn loom() -> Self {
        Self::new(TileKind::Loom, '%', Color::Magenta, Color::Black)
    }

    pub fn hunter_post() -> Self {
        Self::new(TileKind::HunterPost, '!', Color::DarkGreen, Color::Black)
    }

    pub fn void() -> Self {
        Self::styled(TileKind::Void, ' ', Color::Black, Color::Black, STYLE_NONE)
    }
}

/// A 2D game map composed of tiles.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GameMap {
    /// Human-readable name from the map definition.
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub tiles: Vec<Tile>,
    /// Optional spawn point for the player.
    pub spawn: Option<(u32, u32)>,
    /// Per-tile visibility for the current turn (cleared each FOV compute).
    #[serde(skip)]
    pub visible: Vec<bool>,
    /// Per-tile exploration memory (once seen, stays true forever on this floor).
    pub explored: Vec<bool>,
}

impl GameMap {
    pub fn new(width: u32, height: u32) -> Self {
        let n = (width * height) as usize;
        Self {
            name: String::new(),
            width,
            height,
            tiles: vec![Tile::wall(); n],
            spawn: None,
            visible: vec![false; n],
            explored: vec![false; n],
        }
    }

    pub fn get(&self, x: u32, y: u32) -> &Tile {
        if x < self.width && y < self.height {
            &self.tiles[(y * self.width + x) as usize]
        } else {
            // Return a static void tile for out-of-bounds
            static VOID: Tile = Tile {
                kind: TileKind::Void,
                glyph: Glyph { ch: ' ', fg: Color::Black, bg: Color::Black, style: 0, sprite: 0, shade: 0 },
                solid: None,
                opaque: None,
            };
            &VOID
        }
    }

    pub fn set(&mut self, x: u32, y: u32, tile: Tile) {
        if x < self.width && y < self.height {
            self.tiles[(y * self.width + x) as usize] = tile;
        }
    }

    /// Convert to a glyph buffer for blitting onto a terminal.
    pub fn to_glyphs(&self) -> Vec<Glyph> {
        // Tag each cell with its texture-pack sprite here rather than in the
        // ~20 `Tile` constructors: the kind is the single source of truth and
        // this is the one place tiles become renderable glyphs.
        self.tiles
            .iter()
            .map(|t| match t.kind.sprite() {
                Some(s) => t.glyph.with_sprite(s.id()),
                None => t.glyph,
            })
            .collect()
    }

    /// Check if a position is walkable.
    pub fn is_walkable(&self, x: i32, y: i32) -> bool {
        if x < 0 || y < 0 || x as u32 >= self.width || y as u32 >= self.height {
            return false;
        }
        !self.get(x as u32, y as u32).is_solid()
    }

    // ── FOV (Recursive Shadowcasting) ────────────────────────────

    /// Whether a tile blocks line of sight.
    pub fn is_transparent(&self, x: i32, y: i32) -> bool {
        if x < 0 || y < 0 || x as u32 >= self.width || y as u32 >= self.height {
            return false;
        }
        !self.tiles[(y as u32 * self.width + x as u32) as usize].is_opaque()
    }

    /// Mark a tile as visible (and explored).
    fn reveal(&mut self, x: i32, y: i32) {
        if x < 0 || y < 0 || x as u32 >= self.width || y as u32 >= self.height {
            return;
        }
        let idx = (y as u32 * self.width + x as u32) as usize;
        self.visible[idx] = true;
        self.explored[idx] = true;
    }

    /// Clear all per-turn visibility flags.
    pub fn clear_visible(&mut self) {
        self.visible.fill(false);
    }

    /// Mark all tiles as explored (for Magic Map scroll).
    pub fn reveal_all(&mut self) {
        self.explored.fill(true);
    }

    /// Check if a tile is currently visible.
    pub fn is_visible(&self, x: i32, y: i32) -> bool {
        if x < 0 || y < 0 || x as u32 >= self.width || y as u32 >= self.height {
            return false;
        }
        self.visible[(y as u32 * self.width + x as u32) as usize]
    }

    /// Check if a tile has been explored (seen at least once).
    pub fn is_explored(&self, x: i32, y: i32) -> bool {
        if x < 0 || y < 0 || x as u32 >= self.width || y as u32 >= self.height {
            return false;
        }
        self.explored[(y as u32 * self.width + x as u32) as usize]
    }

    /// Compute FOV from origin using recursive shadowcasting (8 octants).
    pub fn compute_fov(&mut self, ox: i32, oy: i32, radius: i32) {
        self.clear_visible();
        self.reveal(ox, oy);
        for octant in 0..8u8 {
            Self::cast_light(self, ox, oy, radius, 1, 1.0, 0.0, octant);
        }
    }

    fn transform_octant(octant: u8, row: i32, col: i32) -> (i32, i32) {
        match octant {
            0 => (col, -row),
            1 => (row, -col),
            2 => (row, col),
            3 => (col, row),
            4 => (-col, row),
            5 => (-row, col),
            6 => (-row, -col),
            7 => (-col, -row),
            _ => unreachable!(),
        }
    }

    fn cast_light(
        map: &mut GameMap, ox: i32, oy: i32, radius: i32,
        start_row: i32, mut start_slope: f64, end_slope: f64, octant: u8,
    ) {
        if start_slope < end_slope { return; }
        let radius_sq = (radius * radius) as f64;

        for row in start_row..=radius {
            let mut dx = -row - 1;
            let dy = -row;
            let mut blocked = false;
            let mut new_start_slope = start_slope;

            while dx <= 0 {
                dx += 1;
                let (map_dx, map_dy) = Self::transform_octant(octant, dx, dy);
                let mx = ox + map_dx;
                let my = oy + map_dy;

                let l_slope = (dx as f64 - 0.5) / (dy as f64 + 0.5);
                let r_slope = (dx as f64 + 0.5) / (dy as f64 - 0.5);

                if start_slope < r_slope { continue; }
                if end_slope > l_slope { break; }

                let dist_sq = (dx * dx + dy * dy) as f64;
                if dist_sq <= radius_sq {
                    map.reveal(mx, my);
                }

                if blocked {
                    if !map.is_transparent(mx, my) {
                        new_start_slope = r_slope;
                        continue;
                    } else {
                        blocked = false;
                        start_slope = new_start_slope;
                    }
                } else if !map.is_transparent(mx, my) && row < radius {
                    blocked = true;
                    Self::cast_light(map, ox, oy, radius, row + 1, start_slope, l_slope, octant);
                    new_start_slope = r_slope;
                }
            }

            if blocked { break; }
        }
    }
}
