use super::color::Color;
use super::glyph::Glyph;

/// Single-line box-drawing characters.
pub mod box_chars {
    pub const TL: char = '┌';
    pub const TR: char = '┐';
    pub const BL: char = '└';
    pub const BR: char = '┘';
    pub const H: char = '─';
    pub const V: char = '│';
    pub const T_DOWN: char = '┬';
    pub const T_UP: char = '┴';
    pub const T_RIGHT: char = '├';
    pub const T_LEFT: char = '┤';
    pub const CROSS: char = '┼';
}

/// Double-line box-drawing characters.
pub mod double_box {
    pub const TL: char = '╔';
    pub const TR: char = '╗';
    pub const BL: char = '╚';
    pub const BR: char = '╝';
    pub const H: char = '═';
    pub const V: char = '║';
}

/// Virtual terminal grid. The primary drawing surface that gets rendered to pixels.
///
/// Supports arbitrary dimensions, rich drawing primitives, and blit operations
/// for compositing world views onto the screen.
pub struct Terminal {
    cells: Vec<Glyph>,
    width: u32,
    height: u32,
}

impl Terminal {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            cells: vec![Glyph::empty(); (width * height) as usize],
            width,
            height,
        }
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.width = width;
        self.height = height;
        self.cells.resize((width * height) as usize, Glyph::empty());
        self.clear();
    }

    pub fn clear(&mut self) {
        self.cells.fill(Glyph::empty());
    }

    pub fn cells(&self) -> &[Glyph] {
        &self.cells
    }

    fn index(&self, x: u32, y: u32) -> Option<usize> {
        if x < self.width && y < self.height {
            Some((y * self.width + x) as usize)
        } else {
            None
        }
    }

    // ── Cell access ──

    pub fn set(&mut self, x: u32, y: u32, glyph: Glyph) {
        if let Some(i) = self.index(x, y) {
            self.cells[i] = glyph;
        }
    }

    pub fn get(&self, x: u32, y: u32) -> Option<&Glyph> {
        self.index(x, y).map(|i| &self.cells[i])
    }

    pub fn get_mut(&mut self, x: u32, y: u32) -> Option<&mut Glyph> {
        self.index(x, y).map(|i| &mut self.cells[i])
    }

    // ── Drawing primitives ──

    pub fn put_char(&mut self, x: u32, y: u32, ch: char, fg: Color, bg: Color) {
        self.set(x, y, Glyph::new(ch, fg, bg));
    }

    /// Write a text string starting at (x,y). Returns number of characters written.
    pub fn print(&mut self, x: u32, y: u32, text: &str, fg: Color, bg: Color) -> u32 {
        let mut cx = x;
        for ch in text.chars() {
            if cx >= self.width {
                break;
            }
            self.set(cx, y, Glyph::new(ch, fg, bg));
            cx += 1;
        }
        cx - x
    }

    /// Write text centered horizontally on the given row.
    pub fn print_centered(&mut self, y: u32, text: &str, fg: Color, bg: Color) {
        let len = text.chars().count() as u32;
        let x = self.width.saturating_sub(len) / 2;
        self.print(x, y, text, fg, bg);
    }

    /// Word-wrap text within a rectangular region. Returns number of lines used.
    pub fn print_wrap(
        &mut self,
        x: u32,
        y: u32,
        w: u32,
        h: u32,
        text: &str,
        fg: Color,
        bg: Color,
    ) -> u32 {
        if w == 0 || h == 0 {
            return 0;
        }
        let mut line = 0u32;
        let mut col = 0u32;

        for word in text.split_whitespace() {
            let wlen = word.chars().count() as u32;

            // If word doesn't fit on current line and we're not at column 0, wrap.
            if col > 0 && col + wlen > w {
                line += 1;
                col = 0;
                if line >= h {
                    break;
                }
            }

            // Print the word character by character, wrapping mid-word if necessary.
            for ch in word.chars() {
                if col >= w {
                    line += 1;
                    col = 0;
                    if line >= h {
                        break;
                    }
                }
                self.set(x + col, y + line, Glyph::new(ch, fg, bg));
                col += 1;
            }

            if line >= h {
                break;
            }

            // Add space after word.
            if col < w {
                col += 1;
            }
        }

        line + 1
    }

    /// Fill a rectangular region with a character and colors.
    pub fn fill(&mut self, x: u32, y: u32, w: u32, h: u32, ch: char, fg: Color, bg: Color) {
        let glyph = Glyph::new(ch, fg, bg);
        for row in y..y.saturating_add(h).min(self.height) {
            for col in x..x.saturating_add(w).min(self.width) {
                self.set(col, row, glyph);
            }
        }
    }

    /// Fill only the background color of a rectangular region (preserves chars and fg).
    pub fn fill_bg(&mut self, x: u32, y: u32, w: u32, h: u32, bg: Color) {
        for row in y..y.saturating_add(h).min(self.height) {
            for col in x..x.saturating_add(w).min(self.width) {
                if let Some(g) = self.get_mut(col, row) {
                    g.bg = bg;
                }
            }
        }
    }

    /// Draw a single-line box border.
    pub fn draw_box(&mut self, x: u32, y: u32, w: u32, h: u32, fg: Color, bg: Color) {
        if w < 2 || h < 2 {
            return;
        }
        let x2 = x + w - 1;
        let y2 = y + h - 1;

        self.put_char(x, y, box_chars::TL, fg, bg);
        self.put_char(x2, y, box_chars::TR, fg, bg);
        self.put_char(x, y2, box_chars::BL, fg, bg);
        self.put_char(x2, y2, box_chars::BR, fg, bg);

        for col in (x + 1)..x2 {
            self.put_char(col, y, box_chars::H, fg, bg);
            self.put_char(col, y2, box_chars::H, fg, bg);
        }
        for row in (y + 1)..y2 {
            self.put_char(x, row, box_chars::V, fg, bg);
            self.put_char(x2, row, box_chars::V, fg, bg);
        }
        // Fill interior
        self.fill(x + 1, y + 1, w - 2, h - 2, ' ', fg, bg);
    }

    /// Draw a double-line box border.
    pub fn draw_double_box(&mut self, x: u32, y: u32, w: u32, h: u32, fg: Color, bg: Color) {
        if w < 2 || h < 2 {
            return;
        }
        let x2 = x + w - 1;
        let y2 = y + h - 1;

        self.put_char(x, y, double_box::TL, fg, bg);
        self.put_char(x2, y, double_box::TR, fg, bg);
        self.put_char(x, y2, double_box::BL, fg, bg);
        self.put_char(x2, y2, double_box::BR, fg, bg);

        for col in (x + 1)..x2 {
            self.put_char(col, y, double_box::H, fg, bg);
            self.put_char(col, y2, double_box::H, fg, bg);
        }
        for row in (y + 1)..y2 {
            self.put_char(x, row, double_box::V, fg, bg);
            self.put_char(x2, row, double_box::V, fg, bg);
        }
        self.fill(x + 1, y + 1, w - 2, h - 2, ' ', fg, bg);
    }

    /// Draw a single-line box with a centered title on the top border.
    pub fn draw_box_title(
        &mut self,
        x: u32,
        y: u32,
        w: u32,
        h: u32,
        title: &str,
        fg: Color,
        bg: Color,
    ) {
        self.draw_box(x, y, w, h, fg, bg);
        if w < 4 {
            return;
        }
        let max_len = (w - 4) as usize;
        let display: String = title.chars().take(max_len).collect();
        let title_x = x + (w.saturating_sub(display.chars().count() as u32 + 2)) / 2;
        self.put_char(title_x, y, ' ', fg, bg);
        self.print(title_x + 1, y, &display, fg, bg);
        self.put_char(title_x + 1 + display.chars().count() as u32, y, ' ', fg, bg);
    }

    /// Draw a horizontal progress bar.
    pub fn draw_hbar(
        &mut self,
        x: u32,
        y: u32,
        w: u32,
        fraction: f32,
        fg: Color,
        bg: Color,
        fill_bg: Color,
    ) {
        let filled = (w as f32 * fraction.clamp(0.0, 1.0)) as u32;
        for col in 0..w {
            if col < filled {
                self.put_char(x + col, y, '█', fg, fill_bg);
            } else {
                self.put_char(x + col, y, '░', fg, bg);
            }
        }
    }

    /// Draw a horizontal separator line (fills a row span with ─).
    pub fn draw_hsep(&mut self, x: u32, y: u32, w: u32, fg: Color, bg: Color) {
        for col in x..x.saturating_add(w).min(self.width) {
            self.put_char(col, y, box_chars::H, fg, bg);
        }
    }

    /// Blit a rectangular region from a source glyph buffer onto this terminal.
    ///
    /// `src` is a flat glyph array with `src_w` columns.
    /// Copies the sub-rect (src_x, src_y, w, h) from source
    /// onto this terminal at (dst_x, dst_y).
    pub fn blit(
        &mut self,
        src: &[Glyph],
        src_w: u32,
        src_x: u32,
        src_y: u32,
        dst_x: u32,
        dst_y: u32,
        w: u32,
        h: u32,
    ) {
        let src_h = if src_w > 0 {
            src.len() as u32 / src_w
        } else {
            return;
        };

        for row in 0..h {
            let sy = src_y + row;
            let dy = dst_y + row;
            if sy >= src_h || dy >= self.height {
                continue;
            }
            for col in 0..w {
                let sx = src_x + col;
                let dx = dst_x + col;
                if sx >= src_w || dx >= self.width {
                    continue;
                }
                let glyph = src[(sy * src_w + sx) as usize];
                self.cells[(dy * self.width + dx) as usize] = glyph;
            }
        }
    }

    /// Blit only non-space characters from source (transparent blit).
    /// Space characters in the source are skipped, preserving the destination.
    pub fn blit_transparent(
        &mut self,
        src: &[Glyph],
        src_w: u32,
        src_x: u32,
        src_y: u32,
        dst_x: u32,
        dst_y: u32,
        w: u32,
        h: u32,
    ) {
        let src_h = if src_w > 0 {
            src.len() as u32 / src_w
        } else {
            return;
        };

        for row in 0..h {
            let sy = src_y + row;
            let dy = dst_y + row;
            if sy >= src_h || dy >= self.height {
                continue;
            }
            for col in 0..w {
                let sx = src_x + col;
                let dx = dst_x + col;
                if sx >= src_w || dx >= self.width {
                    continue;
                }
                let glyph = src[(sy * src_w + sx) as usize];
                if glyph.ch != ' ' {
                    self.cells[(dy * self.width + dx) as usize] = glyph;
                }
            }
        }
    }
}
