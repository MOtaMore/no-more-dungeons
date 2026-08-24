use serde::{Serialize, Deserialize};

/// Color representation supporting 16 ANSI terminal colors and 24-bit RGB.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Serialize, Deserialize)]
pub enum Color {
    Black,
    DarkRed,
    DarkGreen,
    DarkYellow,
    DarkBlue,
    DarkMagenta,
    DarkCyan,
    Gray,
    DarkGray,
    Red,
    Green,
    Yellow,
    Blue,
    Magenta,
    Cyan,
    White,
    Rgb(u8, u8, u8),
}

impl Color {
    /// Convert to (R, G, B) tuple.
    pub fn to_rgb(self) -> (u8, u8, u8) {
        match self {
            Color::Black => (0, 0, 0),
            Color::DarkRed => (170, 0, 0),
            Color::DarkGreen => (0, 170, 0),
            Color::DarkYellow => (170, 85, 0),
            Color::DarkBlue => (0, 0, 170),
            Color::DarkMagenta => (170, 0, 170),
            Color::DarkCyan => (0, 170, 170),
            Color::Gray => (170, 170, 170),
            Color::DarkGray => (85, 85, 85),
            Color::Red => (255, 85, 85),
            Color::Green => (85, 255, 85),
            Color::Yellow => (255, 255, 85),
            Color::Blue => (85, 85, 255),
            Color::Magenta => (255, 85, 255),
            Color::Cyan => (85, 255, 255),
            Color::White => (255, 255, 255),
            Color::Rgb(r, g, b) => (r, g, b),
        }
    }

    /// Convert to packed 0x00RRGGBB format.
    pub fn to_u32(self) -> u32 {
        let (r, g, b) = self.to_rgb();
        (r as u32) << 16 | (g as u32) << 8 | b as u32
    }

    /// Darken by factor (0.0 = unchanged, 1.0 = black).
    pub fn darken(self, factor: f32) -> Self {
        let inv = 1.0 - factor.clamp(0.0, 1.0);
        let (r, g, b) = self.to_rgb();
        Color::Rgb(
            (r as f32 * inv) as u8,
            (g as f32 * inv) as u8,
            (b as f32 * inv) as u8,
        )
    }

    /// Lighten by factor (0.0 = unchanged, 1.0 = white).
    pub fn lighten(self, factor: f32) -> Self {
        let f = factor.clamp(0.0, 1.0);
        let (r, g, b) = self.to_rgb();
        Color::Rgb(
            (r as f32 + (255.0 - r as f32) * f) as u8,
            (g as f32 + (255.0 - g as f32) * f) as u8,
            (b as f32 + (255.0 - b as f32) * f) as u8,
        )
    }

    /// Linear interpolation between two colors. t=0 returns self, t=1 returns other.
    pub fn lerp(self, other: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        let inv = 1.0 - t;
        let (r1, g1, b1) = self.to_rgb();
        let (r2, g2, b2) = other.to_rgb();
        Color::Rgb(
            (r1 as f32 * inv + r2 as f32 * t) as u8,
            (g1 as f32 * inv + g2 as f32 * t) as u8,
            (b1 as f32 * inv + b2 as f32 * t) as u8,
        )
    }

    /// Multiply two colors component-wise (for tinting/lighting).
    pub fn multiply(self, other: Self) -> Self {
        let (r1, g1, b1) = self.to_rgb();
        let (r2, g2, b2) = other.to_rgb();
        Color::Rgb(
            ((r1 as u16 * r2 as u16) / 255) as u8,
            ((g1 as u16 * g2 as u16) / 255) as u8,
            ((b1 as u16 * b2 as u16) / 255) as u8,
        )
    }
}

impl Default for Color {
    fn default() -> Self {
        Color::Black
    }
}
