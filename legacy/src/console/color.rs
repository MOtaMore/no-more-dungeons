/// Colores disponibles para la consola.
/// Soporta los 16 colores clásicos de terminal y RGB completo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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
    /// Convierte a u32 en formato 0x00RRGGBB (para softbuffer).
    pub fn to_rgb_u32(self) -> u32 {
        let (r, g, b) = match self {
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
        };
        (r as u32) << 16 | (g as u32) << 8 | (b as u32)
    }
}

impl Default for Color {
    fn default() -> Self {
        Color::White
    }
}
