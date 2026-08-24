use super::buffer::Buffer;
use super::font;

/// Tamaño de cada celda de la fuente en píxeles.
pub const CELL_W: u32 = 8;
pub const CELL_H: u32 = 8;

/// Factor de escala (cada píxel de fuente se agranda NxN).
pub const SCALE: u32 = 2;

/// Renderer que convierte el buffer de celdas a un framebuffer de píxeles.
pub struct Renderer {
    /// Framebuffer de píxeles (u32, formato 0x00RRGGBB).
    pub pixels: Vec<u32>,
    pub pixel_width: u32,
    pub pixel_height: u32,
    /// LUT precomputada: factor de oscurecimiento CRT (0..255) por píxel.
    /// Combina scanlines + viñeta. Se recalcula solo al cambiar de tamaño.
    crt_lut: Vec<u8>,
    /// LUT de remapeo barrel distortion: índice fuente por cada píxel destino.
    /// u32::MAX = fuera de pantalla (negro).
    crt_remap: Vec<u32>,
    /// Buffer temporal para barrel distortion (evita alloc por frame).
    crt_tmp: Vec<u32>,
}

impl Renderer {
    /// Crea un renderer para una grilla de `gw` × `gh` celdas.
    pub fn new(gw: u16, gh: u16) -> Self {
        let pw = gw as u32 * CELL_W * SCALE;
        let ph = gh as u32 * CELL_H * SCALE;
        let mut r = Self {
            pixels: vec![0; (pw * ph) as usize],
            pixel_width: pw,
            pixel_height: ph,
            crt_lut: Vec::new(),
            crt_remap: Vec::new(),
            crt_tmp: Vec::new(),
        };
        r.rebuild_crt_lut();
        r
    }

    /// Redimensiona el framebuffer para una nueva grilla.
    pub fn resize(&mut self, gw: u16, gh: u16) {
        self.pixel_width = gw as u32 * CELL_W * SCALE;
        self.pixel_height = gh as u32 * CELL_H * SCALE;
        self.pixels.resize((self.pixel_width * self.pixel_height) as usize, 0);
        self.rebuild_crt_lut();
    }

    /// Precomputa la tabla de factores scanline + viñeta y el remap barrel.
    fn rebuild_crt_lut(&mut self) {
        let w = self.pixel_width as usize;
        let h = self.pixel_height as usize;
        let n = w * h;
        self.crt_lut.resize(n, 255);
        self.crt_remap.resize(n, u32::MAX);
        self.crt_tmp.resize(n, 0);

        let cx = w as f32 * 0.5;
        let cy = h as f32 * 0.5;
        let max_dist_sq = cx * cx + cy * cy;

        // Coeficiente de barrel distortion (curvatura del vidrio CRT).
        let k: f32 = 0.15;

        for y in 0..h {
            let scanline: f32 = if y % 3 == 2 { 0.55 } else { 1.0 };
            let dy = y as f32 - cy;
            let dy2 = dy * dy;
            let row_off = y * w;

            // Coordenada normalizada Y (-1..1).
            let ny = dy / cy;

            for x in 0..w {
                let dx = x as f32 - cx;
                let idx = row_off + x;

                // ── Viñeta ──
                let ratio = (dx * dx + dy2) / max_dist_sq;
                let vig = 1.0 - 0.4 * ratio;
                self.crt_lut[idx] = (scanline * vig * 255.0) as u8;

                // ── Barrel distortion ──
                let nx = dx / cx; // normalizado (-1..1)
                let r2 = nx * nx + ny * ny;
                let distort = 1.0 + k * r2;
                let sx = nx * distort * cx + cx;
                let sy = ny * distort * cy + cy;
                let sxi = sx as isize;
                let syi = sy as isize;
                if sxi >= 0 && sxi < w as isize && syi >= 0 && syi < h as isize {
                    self.crt_remap[idx] = (syi as usize * w + sxi as usize) as u32;
                } else {
                    self.crt_remap[idx] = u32::MAX;
                }
            }
        }
    }

    /// Renderiza el buffer de celdas al framebuffer de píxeles.
    pub fn render(&mut self, buffer: &Buffer) {
        let gw = buffer.width() as u32;
        let cells = buffer.cells();
        let pw = self.pixel_width;

        for (idx, cell) in cells.iter().enumerate() {
            let cx = (idx as u32) % gw;
            let cy = (idx as u32) / gw;

            let bitmap = font::glyph_bitmap(cell.glyph);
            let fg = cell.fg.to_rgb_u32();
            let bg = cell.bg.to_rgb_u32();

            let base_px = cx * CELL_W * SCALE;
            let base_py = cy * CELL_H * SCALE;

            for gy in 0..CELL_H {
                let row = bitmap[gy as usize];
                for gx in 0..CELL_W {
                    let bit = (row >> gx) & 1;
                    let color = if bit != 0 { fg } else { bg };

                    // Escalar el píxel.
                    for sy in 0..SCALE {
                        let py = base_py + gy * SCALE + sy;
                        let row_offset = py * pw;
                        for sx in 0..SCALE {
                            let px = base_px + gx * SCALE + sx;
                            self.pixels[(row_offset + px) as usize] = color;
                        }
                    }
                }
            }
        }
    }

    /// Aplica efecto CRT sobre el framebuffer ya renderizado.
    /// Usa LUTs precomputadas — solo indirección + aritmética entera por frame.
    pub fn apply_crt(&mut self) {
        let w = self.pixel_width as usize;
        let h = self.pixel_height as usize;
        if w == 0 || h == 0 { return; }
        let n = w * h;

        // ── Barrel distortion via remap LUT ──
        // Copiar framebuffer a tmp, luego reasignar según remap.
        self.crt_tmp[..n].copy_from_slice(&self.pixels[..n]);
        for (dst, &src_idx) in self.pixels.iter_mut().zip(self.crt_remap.iter()) {
            if src_idx == u32::MAX {
                *dst = 0; // fuera del vidrio CRT → negro
            } else {
                *dst = self.crt_tmp[src_idx as usize];
            }
        }

        // ── Aberración cromática: desplazar canal rojo 2px a la derecha ──
        let shift = 2usize;
        for y in 0..h {
            let row = y * w;
            for x in (shift..w).rev() {
                let src_r = self.pixels[row + x - shift] & 0x00FF0000;
                self.pixels[row + x] = (self.pixels[row + x] & 0x0000FFFF) | src_r;
            }
        }

        // ── Scanlines + viñeta via LUT (enteros, sin sqrt) ──
        let lut = &self.crt_lut;
        for (pixel, &factor) in self.pixels.iter_mut().zip(lut.iter()) {
            let f = factor as u32;
            let r = ((*pixel >> 16) & 0xFF) * f / 255;
            let g = ((*pixel >> 8) & 0xFF) * f / 255;
            let b = (*pixel & 0xFF) * f / 255;
            *pixel = (r << 16) | (g << 8) | b;
        }
    }
}
