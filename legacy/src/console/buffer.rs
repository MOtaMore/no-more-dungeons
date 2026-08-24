use super::cell::Cell;
use super::color::Color;
use super::rect::Rect;

/// Los caracteres de caja para dibujar bordes (estilo single-line).
pub mod box_chars {
    pub const TOP_LEFT: char = '┌';
    pub const TOP_RIGHT: char = '┐';
    pub const BOTTOM_LEFT: char = '└';
    pub const BOTTOM_RIGHT: char = '┘';
    pub const HORIZONTAL: char = '─';
    pub const VERTICAL: char = '│';
}

/// Los caracteres de caja doble para bordes más gruesos.
pub mod double_box {
    pub const TOP_LEFT: char = '╔';
    pub const TOP_RIGHT: char = '╗';
    pub const BOTTOM_LEFT: char = '╚';
    pub const BOTTOM_RIGHT: char = '╝';
    pub const HORIZONTAL: char = '═';
    pub const VERTICAL: char = '║';
}

/// Buffer de celdas 2D — el "lienzo" principal donde se dibuja todo.
pub struct Buffer {
    width: u16,
    height: u16,
    cells: Vec<Cell>,
}

impl Buffer {
    /// Crea un buffer vacío (todo espacios con fondo negro).
    pub fn new(width: u16, height: u16) -> Self {
        let size = (width as usize) * (height as usize);
        Self {
            width,
            height,
            cells: vec![Cell::empty(); size],
        }
    }

    pub fn width(&self) -> u16 {
        self.width
    }

    pub fn height(&self) -> u16 {
        self.height
    }

    /// Redimensiona el buffer, limpiándolo.
    pub fn resize(&mut self, width: u16, height: u16) {
        self.width = width;
        self.height = height;
        let size = (width as usize) * (height as usize);
        self.cells = vec![Cell::empty(); size];
    }

    /// Índice en el vector lineal.
    fn index(&self, x: u16, y: u16) -> Option<usize> {
        if x < self.width && y < self.height {
            Some((y as usize) * (self.width as usize) + (x as usize))
        } else {
            None
        }
    }

    /// Obtiene una celda mutable.
    pub fn get_mut(&mut self, x: u16, y: u16) -> Option<&mut Cell> {
        self.index(x, y).map(|i| &mut self.cells[i])
    }

    /// Establece una celda.
    pub fn set(&mut self, x: u16, y: u16, cell: Cell) {
        if let Some(i) = self.index(x, y) {
            self.cells[i] = cell;
        }
    }

    /// Limpia todo el buffer.
    pub fn clear(&mut self) {
        for cell in &mut self.cells {
            *cell = Cell::empty();
        }
    }

    /// Rellena una región con un carácter y colores.
    pub fn fill_rect(&mut self, rect: Rect, glyph: char, fg: Color, bg: Color) {
        let cell = Cell::new(glyph, fg, bg);
        for y in rect.y..rect.bottom() {
            for x in rect.x..rect.right() {
                self.set(x, y, cell);
            }
        }
    }

    /// Escribe texto en una posición, sin word-wrap.
    /// Retorna cuántos caracteres se escribieron.
    pub fn print(&mut self, x: u16, y: u16, text: &str, fg: Color, bg: Color) -> u16 {
        let mut cx = x;
        for ch in text.chars() {
            if cx >= self.width {
                break;
            }
            self.set(cx, y, Cell::new(ch, fg, bg));
            cx += 1;
        }
        cx - x
    }

    /// Escribe texto centrado horizontalmente en una fila.
    pub fn print_centered(&mut self, y: u16, text: &str, fg: Color, bg: Color) {
        let len = text.chars().count() as u16;
        let x = if len >= self.width {
            0
        } else {
            (self.width - len) / 2
        };
        self.print(x, y, text, fg, bg);
    }

    /// Escribe texto dentro de un rectángulo con word-wrap.
    /// Retorna cuántas líneas se usaron.
    pub fn print_wrap(&mut self, rect: Rect, text: &str, fg: Color, bg: Color) -> u16 {
        let mut cx = rect.x;
        let mut cy = rect.y;

        for word in text.split_whitespace() {
            let word_len = word.chars().count() as u16;

            // Si la palabra no cabe en la línea actual, ir a la siguiente.
            if cx > rect.x && cx + word_len > rect.right() {
                cx = rect.x;
                cy += 1;
                if cy >= rect.bottom() {
                    break;
                }
            }

            // Si la palabra es más larga que el ancho del rect, cortarla.
            for ch in word.chars() {
                if cx >= rect.right() {
                    cx = rect.x;
                    cy += 1;
                    if cy >= rect.bottom() {
                        return cy - rect.y;
                    }
                }
                self.set(cx, cy, Cell::new(ch, fg, bg));
                cx += 1;
            }

            // Espacio después de la palabra.
            if cx < rect.right() {
                cx += 1;
            }
        }

        (cy - rect.y) + 1
    }

    /// Dibuja un borde de caja simple alrededor de un rectángulo.
    pub fn draw_box(&mut self, rect: Rect, fg: Color, bg: Color) {
        if rect.width < 2 || rect.height < 2 {
            return;
        }

        let x1 = rect.x;
        let y1 = rect.y;
        let x2 = rect.right() - 1;
        let y2 = rect.bottom() - 1;

        // Esquinas
        self.set(x1, y1, Cell::new(box_chars::TOP_LEFT, fg, bg));
        self.set(x2, y1, Cell::new(box_chars::TOP_RIGHT, fg, bg));
        self.set(x1, y2, Cell::new(box_chars::BOTTOM_LEFT, fg, bg));
        self.set(x2, y2, Cell::new(box_chars::BOTTOM_RIGHT, fg, bg));

        // Horizontales
        for x in (x1 + 1)..x2 {
            self.set(x, y1, Cell::new(box_chars::HORIZONTAL, fg, bg));
            self.set(x, y2, Cell::new(box_chars::HORIZONTAL, fg, bg));
        }

        // Verticales
        for y in (y1 + 1)..y2 {
            self.set(x1, y, Cell::new(box_chars::VERTICAL, fg, bg));
            self.set(x2, y, Cell::new(box_chars::VERTICAL, fg, bg));
        }
    }

    /// Dibuja un borde de caja doble.
    pub fn draw_double_box(&mut self, rect: Rect, fg: Color, bg: Color) {
        if rect.width < 2 || rect.height < 2 {
            return;
        }

        let x1 = rect.x;
        let y1 = rect.y;
        let x2 = rect.right() - 1;
        let y2 = rect.bottom() - 1;

        self.set(x1, y1, Cell::new(double_box::TOP_LEFT, fg, bg));
        self.set(x2, y1, Cell::new(double_box::TOP_RIGHT, fg, bg));
        self.set(x1, y2, Cell::new(double_box::BOTTOM_LEFT, fg, bg));
        self.set(x2, y2, Cell::new(double_box::BOTTOM_RIGHT, fg, bg));

        for x in (x1 + 1)..x2 {
            self.set(x, y1, Cell::new(double_box::HORIZONTAL, fg, bg));
            self.set(x, y2, Cell::new(double_box::HORIZONTAL, fg, bg));
        }

        for y in (y1 + 1)..y2 {
            self.set(x1, y, Cell::new(double_box::VERTICAL, fg, bg));
            self.set(x2, y, Cell::new(double_box::VERTICAL, fg, bg));
        }
    }

    /// Dibuja un título centrado en el borde superior de un rectángulo.
    pub fn draw_box_title(&mut self, rect: Rect, title: &str, fg: Color, bg: Color) {
        if rect.width < 4 {
            return;
        }
        let max_len = (rect.width - 4) as usize;
        let title_display: String = if title.len() > max_len {
            title.chars().take(max_len).collect()
        } else {
            title.to_string()
        };
        let formatted = format!(" {} ", title_display);
        let len = formatted.chars().count() as u16;
        let x = rect.x + (rect.width.saturating_sub(len)) / 2;
        self.print(x, rect.y, &formatted, fg, bg);
    }

    /// Dibuja una barra de progreso horizontal.
    pub fn draw_progress_bar(
        &mut self,
        x: u16,
        y: u16,
        width: u16,
        progress: f32,
        fg: Color,
        bg: Color,
        fill_bg: Color,
    ) {
        let filled = ((progress.clamp(0.0, 1.0)) * width as f32) as u16;
        for i in 0..width {
            if i < filled {
                self.set(x + i, y, Cell::new('█', fg, fill_bg));
            } else {
                self.set(x + i, y, Cell::new('░', fg, bg));
            }
        }
    }

    /// Acceso directo al slice completo de celdas.
    pub fn cells(&self) -> &[Cell] {
        &self.cells
    }
}
