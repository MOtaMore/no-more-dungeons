use super::font;
use super::terminal::Terminal;

/// Re-export cell dimensions from the font module.
pub use font::{CELL_W, CELL_H};

/// Parameters controlling the CRT post-processing effect.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CrtParams {
    /// 0 = Classic, 1 = Flat (no barrel distortion), 2 = Curved (stronger barrel).
    pub crt_type: u8,
    /// Vignette corner darkening 0..=100.
    pub vignette: u8,
    /// Scanline/effect intensity 0..=100.
    pub intensity: u8,
    /// Corner curvature / barrel distortion 0..=100.
    pub curvature: u8,
}

impl Default for CrtParams {
    fn default() -> Self {
        Self { crt_type: 0, vignette: 50, intensity: 50, curvature: 50 }
    }
}

/// Renderer that converts a Terminal grid into a pixel framebuffer.
///
/// Supports configurable scale factor and optional CRT post-processing effects
/// (scanlines, vignette, barrel distortion, chromatic aberration).
pub struct Renderer {
    /// Pixel framebuffer (0x00RRGGBB per pixel).
    pixels: Vec<u32>,
    pixel_width: u32,
    pixel_height: u32,
    scale: u32,
    /// Precomputed CRT brightness LUT (0..255 per pixel): scanlines + vignette.
    crt_lut: Vec<u8>,
    /// Barrel distortion remap table: source pixel index per destination pixel.
    /// u32::MAX = out of bounds (renders black).
    crt_remap: Vec<u32>,
    /// Temporary buffer for barrel distortion pass (avoids per-frame allocation).
    crt_tmp: Vec<u32>,
    /// Chromatic aberration shift in pixels.
    crt_chroma_shift: usize,
    /// Whether barrel distortion pass is active.
    crt_barrel_enabled: bool,
    /// Cached CRT params so we only rebuild LUT when settings change.
    crt_cached_params: CrtParams,
}

impl Renderer {
    /// Create a renderer for a grid of `grid_w` × `grid_h` cells at given scale.
    pub fn new(grid_w: u32, grid_h: u32, scale: u32) -> Self {
        let scale = scale.max(1);
        let pw = grid_w * CELL_W * scale;
        let ph = grid_h * CELL_H * scale;
        let mut r = Self {
            pixels: vec![0; (pw * ph) as usize],
            pixel_width: pw,
            pixel_height: ph,
            scale,
            crt_lut: Vec::new(),
            crt_remap: Vec::new(),
            crt_tmp: Vec::new(),
            crt_chroma_shift: 2,
            crt_barrel_enabled: true,
            crt_cached_params: CrtParams::default(),
        };
        r.rebuild_crt_lut(CrtParams::default());
        r
    }

    /// Resize for a new grid dimension (preserves scale).
    pub fn resize(&mut self, grid_w: u32, grid_h: u32) {
        self.pixel_width = grid_w * CELL_W * self.scale;
        self.pixel_height = grid_h * CELL_H * self.scale;
        self.pixels
            .resize((self.pixel_width * self.pixel_height) as usize, 0);
        self.rebuild_crt_lut(self.crt_cached_params);
    }

    pub fn pixels(&self) -> &[u32] {
        &self.pixels
    }

    pub fn pixel_width(&self) -> u32 {
        self.pixel_width
    }

    pub fn pixel_height(&self) -> u32 {
        self.pixel_height
    }

    pub fn scale(&self) -> u32 {
        self.scale
    }

    /// Render the terminal grid to the pixel framebuffer.
    pub fn render(&mut self, terminal: &Terminal) {
        let gw = terminal.width();
        let cells = terminal.cells();
        let pw = self.pixel_width;
        let ph = self.pixel_height;
        let scale = self.scale;
        let len = self.pixels.len() as u32;

        for (idx, cell) in cells.iter().enumerate() {
            let cx = (idx as u32) % gw;
            let cy = (idx as u32) / gw;

            let (fg_color, bg_color) = cell.effective_colors();
            let fg = fg_color.to_u32();
            let bg = bg_color.to_u32();

            let base_px = cx * CELL_W * scale;
            let base_py = cy * CELL_H * scale;

            // Skip cells that would overflow the pixel buffer.
            if base_px + CELL_W * scale > pw || base_py + CELL_H * scale > ph {
                continue;
            }

            // Get the glyph bitmap (variable width, CELL_H rows)
            if let Some((glyph_width, bitmap)) = font::glyph_bitmap(cell.ch) {
                let glyph_width = glyph_width.min(CELL_W);  // Clamp to cell width

                for gy in 0..CELL_H {
                    let row = bitmap[gy as usize];
                    for gx in 0..glyph_width {
                        let bit = (row >> gx) & 1;
                        let color = if bit != 0 { fg } else { bg };

                        for sy in 0..scale {
                            let py = base_py + gy * scale + sy;
                            let row_offset = py * pw;
                            for sx in 0..scale {
                                let px = base_px + gx * scale + sx;
                                let i = row_offset + px;
                                if i < len {
                                    self.pixels[i as usize] = color;
                                }
                            }
                        }
                    }

                    // Fill the rest of the cell with background
                    for gx in glyph_width..CELL_W {
                        for sy in 0..scale {
                            let py = base_py + gy * scale + sy;
                            let row_offset = py * pw;
                            for sx in 0..scale {
                                let px = base_px + gx * scale + sx;
                                let i = row_offset + px;
                                if i < len {
                                    self.pixels[i as usize] = bg;
                                }
                            }
                        }
                    }
                }
            } else {
                // Glyph not found, fill cell with background
                for gy in 0..CELL_H {
                    for gx in 0..CELL_W {
                        for sy in 0..scale {
                            let py = base_py + gy * scale + sy;
                            let row_offset = py * pw;
                            for sx in 0..scale {
                                let px = base_px + gx * scale + sx;
                                let i = row_offset + px;
                                if i < len {
                                    self.pixels[i as usize] = bg;
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    /// Update CRT parameters and rebuild LUTs if they changed.
    pub fn update_crt_params(&mut self, params: CrtParams) {
        if params != self.crt_cached_params {
            self.rebuild_crt_lut(params);
        }
    }

    /// Apply CRT post-processing effects over the already-rendered framebuffer.
    pub fn apply_crt(&mut self) {
        let w = self.pixel_width as usize;
        let h = self.pixel_height as usize;
        if w == 0 || h == 0 {
            return;
        }
        let n = w * h;

        // Barrel distortion via remap LUT (skipped for Flat type).
        if self.crt_barrel_enabled {
            self.crt_tmp[..n].copy_from_slice(&self.pixels[..n]);
            for (dst, &src_idx) in self.pixels.iter_mut().zip(self.crt_remap.iter()) {
                if src_idx == u32::MAX {
                    *dst = 0;
                } else {
                    *dst = self.crt_tmp[src_idx as usize];
                }
            }
        }

        // Chromatic aberration: shift red channel right.
        let shift = self.crt_chroma_shift;
        if shift > 0 {
            for y in 0..h {
                let row = y * w;
                for x in (shift..w).rev() {
                    let src_r = self.pixels[row + x - shift] & 0x00FF_0000;
                    self.pixels[row + x] = (self.pixels[row + x] & 0x0000_FFFF) | src_r;
                }
            }
        }

        // Scanlines + vignette via precomputed LUT.
        for (pixel, &factor) in self.pixels.iter_mut().zip(self.crt_lut.iter()) {
            let f = factor as u32;
            let r = ((*pixel >> 16) & 0xFF) * f / 255;
            let g = ((*pixel >> 8) & 0xFF) * f / 255;
            let b = (*pixel & 0xFF) * f / 255;
            *pixel = (r << 16) | (g << 8) | b;
        }
    }

    /// Precompute CRT effect lookup tables.
    fn rebuild_crt_lut(&mut self, params: CrtParams) {
        self.crt_cached_params = params;

        let w = self.pixel_width as usize;
        let h = self.pixel_height as usize;
        let n = w * h;
        self.crt_lut.resize(n, 255);
        self.crt_remap.resize(n, u32::MAX);
        self.crt_tmp.resize(n, 0);

        if w == 0 || h == 0 {
            return;
        }

        // Derive effect parameters from config.
        // Barrel distortion: curvature slider 0..100 maps to k = 0.0 .. 0.40.
        // CRT type provides a base multiplier: Classic=1.0, Flat=0.0, Curved=1.5.
        let type_mult: f32 = match params.crt_type {
            1 => 0.0,   // Flat — no barrel regardless of curvature
            2 => 1.5,   // Curved — amplify curvature slider
            _ => 1.0,   // Classic
        };
        let k = (params.curvature as f32 / 100.0) * 0.40 * type_mult;
        let barrel_on = k > 0.001;
        self.crt_barrel_enabled = barrel_on;

        // Chromatic aberration: Classic=2, Flat=1, Curved=3
        self.crt_chroma_shift = match params.crt_type {
            1 => 1,
            2 => 3,
            _ => 2,
        };

        // Vignette strength: 0..100 mapped to 0.0..0.8
        let vig_strength = params.vignette as f32 / 100.0 * 0.8;

        // Scanline darkness: intensity 0..100 mapped to 0.85..0.30
        // (lower factor = darker scanlines = more visible)
        let scanline_dark = 0.85 - (params.intensity as f32 / 100.0) * 0.55;

        // Scanline frequency: Classic=every 3rd, Flat=every 2nd, Curved=every 3rd
        let scanline_period: usize = if params.crt_type == 1 { 2 } else { 3 };

        let cx = w as f32 * 0.5;
        let cy = h as f32 * 0.5;
        let max_dist_sq = cx * cx + cy * cy;

        for y in 0..h {
            let is_scanline = y % scanline_period == (scanline_period - 1);
            let scanline: f32 = if is_scanline { scanline_dark } else { 1.0 };
            let dy = y as f32 - cy;
            let dy2 = dy * dy;
            let row_off = y * w;
            let ny = dy / cy;

            for x in 0..w {
                let dx = x as f32 - cx;
                let idx = row_off + x;

                // Vignette
                let ratio = (dx * dx + dy2) / max_dist_sq;
                let vig = 1.0 - vig_strength * ratio;
                self.crt_lut[idx] = (scanline * vig * 255.0).clamp(0.0, 255.0) as u8;

                // Barrel distortion
                if barrel_on {
                    let nx = dx / cx;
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
                } else {
                    self.crt_remap[idx] = idx as u32;
                }
            }
        }
    }
}
