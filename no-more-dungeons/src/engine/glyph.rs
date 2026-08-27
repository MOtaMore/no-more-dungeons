use serde::{Serialize, Deserialize};
use super::color::Color;

/// Style flags for glyph rendering. Combine with bitwise OR.
pub const STYLE_NONE: u8 = 0;
pub const STYLE_BOLD: u8 = 1;    // Brighten foreground
pub const STYLE_DIM: u8 = 2;     // Dim foreground
pub const STYLE_REVERSE: u8 = 4; // Swap fg/bg when rendering

/// A single cell in the terminal grid: one character with colors and style.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Glyph {
    pub ch: char,
    pub fg: Color,
    pub bg: Color,
    pub style: u8,
    /// Texture-pack sprite id, or 0 for "none". When a pack is loaded and it
    /// defines this id, the renderer draws the sprite instead of `ch`; every
    /// other cell (all the UI text) keeps using the bitmap font.
    ///
    /// `serde(default)` matters: `GameMap` — and therefore every `Glyph` in
    /// it — is written into save files, so saves made before this field
    /// existed must still load.
    #[serde(default)]
    pub sprite: u16,
    /// How far this cell is darkened, 0 = untouched, 255 = black.
    ///
    /// Field-of-view dimming works by darkening `fg`/`bg`, which a sprite
    /// doesn't read — without this a texture pack would render the whole
    /// level at full brightness with no fog of war. The renderer applies it
    /// to sprite pixels so both paths dim together.
    #[serde(default)]
    pub shade: u8,
}

impl Glyph {
    pub fn new(ch: char, fg: Color, bg: Color) -> Self {
        Self {
            ch,
            fg,
            bg,
            style: STYLE_NONE,
            sprite: 0,
            shade: 0,
        }
    }

    pub fn styled(ch: char, fg: Color, bg: Color, style: u8) -> Self {
        Self { ch, fg, bg, style, sprite: 0, shade: 0 }
    }

    /// Same glyph, tagged with a texture-pack sprite id.
    pub fn with_sprite(mut self, sprite: u16) -> Self {
        self.sprite = sprite;
        self
    }

    /// Empty cell (space on black background).
    pub fn empty() -> Self {
        Self {
            ch: ' ',
            fg: Color::White,
            bg: Color::Black,
            style: STYLE_NONE,
            sprite: 0,
            shade: 0,
        }
    }

    /// Resolve effective fg/bg considering style flags.
    pub fn effective_colors(&self) -> (Color, Color) {
        let mut fg = self.fg;
        let mut bg = self.bg;

        if self.style & STYLE_REVERSE != 0 {
            std::mem::swap(&mut fg, &mut bg);
        }
        if self.style & STYLE_BOLD != 0 {
            fg = fg.lighten(0.3);
        }
        if self.style & STYLE_DIM != 0 {
            fg = fg.darken(0.4);
        }

        (fg, bg)
    }
}

impl Default for Glyph {
    fn default() -> Self {
        Self::empty()
    }
}
