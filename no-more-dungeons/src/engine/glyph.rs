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
}

impl Glyph {
    pub fn new(ch: char, fg: Color, bg: Color) -> Self {
        Self {
            ch,
            fg,
            bg,
            style: STYLE_NONE,
        }
    }

    pub fn styled(ch: char, fg: Color, bg: Color, style: u8) -> Self {
        Self { ch, fg, bg, style }
    }

    /// Empty cell (space on black background).
    pub fn empty() -> Self {
        Self {
            ch: ' ',
            fg: Color::White,
            bg: Color::Black,
            style: STYLE_NONE,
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
