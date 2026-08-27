//! Texture pack storage.
//!
//! This module only holds decoded sprite data and knows nothing about what a
//! sprite *means* — the mapping from `wall` / `rat` / `player` to a numeric id
//! lives in `game::texturepack`, which is what builds a `TexturePack` from a
//! pack folder on disk. Keeping the meaning out of here is what stops the
//! engine from depending on the game.

/// One decoded sprite: `tile_w * tile_h` pixels in `0xAARRGGBB`.
pub struct Sprite {
    pub pixels: Vec<u32>,
}

/// A loaded texture pack: sprites indexed by their numeric id.
pub struct TexturePack {
    pub name: String,
    pub tile_w: u32,
    pub tile_h: u32,
    /// Indexed by sprite id. Id 0 is always `None` (it means "no sprite"),
    /// and ids a pack chose not to draw stay `None` so the renderer can fall
    /// back to the bitmap font for them.
    sprites: Vec<Option<Sprite>>,
}

impl TexturePack {
    pub fn new(name: String, tile_w: u32, tile_h: u32, sprites: Vec<Option<Sprite>>) -> Self {
        Self { name, tile_w, tile_h, sprites }
    }

    /// Look up a sprite by id. Returns `None` for id 0, for ids past the end
    /// of the table, and for ids this pack left undefined.
    pub fn get(&self, id: u16) -> Option<&Sprite> {
        if id == 0 {
            return None;
        }
        self.sprites.get(id as usize).and_then(|s| s.as_ref())
    }

    /// How many sprites this pack actually defines — shown in the settings
    /// screen so a half-finished pack is obvious at a glance.
    pub fn defined_count(&self) -> usize {
        self.sprites.iter().filter(|s| s.is_some()).count()
    }
}
