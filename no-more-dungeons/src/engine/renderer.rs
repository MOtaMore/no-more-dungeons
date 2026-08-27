use super::font;
use super::metrics;
use super::terminal::Terminal;
use super::texture::TexturePack;

/// Re-export the live cell metrics. These are functions rather than constants
/// because a texture pack replaces the font's cell size with its own.
pub use super::metrics::{cell_h, cell_w};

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

/// Write one `scale`×`scale` block of a single colour, bounds-checked.
#[inline]
fn put_block(pixels: &mut [u32], len: u32, pw: u32, px: u32, py: u32, scale: u32, color: u32) {
    for sy in 0..scale {
        let row = (py + sy) * pw;
        for sx in 0..scale {
            let i = row + px + sx;
            if i < len {
                pixels[i as usize] = color;
            }
        }
    }
}

/// Darken an opaque colour toward black. `amount` 0 leaves it untouched,
/// 255 makes it black — the sprite-side equivalent of `Color::darken`.
#[inline]
fn darken(c: u32, amount: u8) -> u32 {
    let keep = 255 - amount as u32;
    let r = (((c >> 16) & 0xff) * keep) / 255;
    let g = (((c >> 8) & 0xff) * keep) / 255;
    let b = ((c & 0xff) * keep) / 255;
    (r << 16) | (g << 8) | b
}

/// Alpha-blend a `0xAARRGGBB` source over an opaque `0x00RRGGBB` destination.
#[inline]
fn blend(src: u32, dst: u32) -> u32 {
    let a = (src >> 24) & 0xff;
    let inv = 255 - a;
    let sr = (src >> 16) & 0xff;
    let sg = (src >> 8) & 0xff;
    let sb = src & 0xff;
    let dr = (dst >> 16) & 0xff;
    let dg = (dst >> 8) & 0xff;
    let db = dst & 0xff;
    let r = (sr * a + dr * inv) / 255;
    let g = (sg * a + dg * inv) / 255;
    let b = (sb * a + db * inv) / 255;
    (r << 16) | (g << 8) | b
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
    /// Active texture pack, if any. When absent every cell renders through
    /// the bitmap font, which is the original ASCII look.
    pack: Option<TexturePack>,
}

impl Renderer {
    /// Create a renderer for a grid of `grid_w` × `grid_h` cells at given scale.
    pub fn new(grid_w: u32, grid_h: u32, scale: u32) -> Self {
        let scale = scale.max(1);
        let pw = grid_w * cell_w() * scale;
        let ph = grid_h * cell_h() * scale;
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
            pack: None,
        };
        r.rebuild_crt_lut(CrtParams::default());
        r
    }

    /// Resize for a new grid dimension (preserves scale).
    pub fn resize(&mut self, grid_w: u32, grid_h: u32) {
        self.pixel_width = grid_w * cell_w() * self.scale;
        self.pixel_height = grid_h * cell_h() * self.scale;
        self.pixels
            .resize((self.pixel_width * self.pixel_height) as usize, 0);
        self.rebuild_crt_lut(self.crt_cached_params);
    }

    /// Swap the active texture pack. Passing `None` returns the game to the
    /// bitmap-font (ASCII) look. The cell metrics follow the pack's tile
    /// size, so the window regrids itself on the next poll.
    pub fn set_pack(&mut self, pack: Option<TexturePack>) {
        match &pack {
            Some(p) => metrics::set_cell_size(p.tile_w, p.tile_h),
            None => metrics::reset_cell_size(),
        }
        self.pack = pack;
    }

    /// Change the integer zoom. The framebuffer follows on the next resize.
    pub fn set_scale(&mut self, scale: u32) {
        self.scale = scale.max(1);
    }

    /// Name of the active pack, if one is loaded.
    pub fn pack_name(&self) -> Option<&str> {
        self.pack.as_ref().map(|p| p.name.as_str())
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
    ///
    /// Each cell is painted with its background first, then either a texture
    /// pack sprite (when the cell carries a sprite id the active pack draws)
    /// or the bitmap font glyph. Any cell the pack doesn't cover silently
    /// falls back to the font, which is what lets a partial pack ship.
    pub fn render(&mut self, terminal: &Terminal) {
        let gw = terminal.width();
        let cells = terminal.cells();
        let pw = self.pixel_width;
        let ph = self.pixel_height;
        let scale = self.scale;
        let cw = cell_w();
        let chh = cell_h();
        // Disjoint field borrows: the sprite table is read while the
        // framebuffer is written.
        let pixels = &mut self.pixels;
        let pack = self.pack.as_ref();
        let len = pixels.len() as u32;

        for (idx, cell) in cells.iter().enumerate() {
            let cx = (idx as u32) % gw;
            let cy = (idx as u32) / gw;

            let (fg_color, bg_color) = cell.effective_colors();
            let fg = fg_color.to_u32();
            let bg = bg_color.to_u32();

            let base_px = cx * cw * scale;
            let base_py = cy * chh * scale;

            // Skip cells that would overflow the pixel buffer.
            if base_px + cw * scale > pw || base_py + chh * scale > ph {
                continue;
            }

            // ── Background ──
            for gy in 0..chh {
                for gx in 0..cw {
                    put_block(pixels, len, pw, base_px + gx * scale, base_py + gy * scale, scale, bg);
                }
            }

            // ── Texture pack sprite ──
            if let Some(sprite) = pack.and_then(|p| p.get(cell.sprite)) {
                // A pack's tile size is the cell size, so this is a 1:1 copy
                // scaled by the integer `scale` factor — no resampling.
                for gy in 0..chh {
                    let src_row = (gy * cw) as usize;
                    for gx in 0..cw {
                        let src = sprite.pixels[src_row + gx as usize];
                        let a = (src >> 24) & 0xff;
                        if a == 0 {
                            continue; // fully transparent: leave the background
                        }
                        let lit = if a == 255 { src & 0x00ff_ffff } else { blend(src, bg) };
                        let color = if cell.shade == 0 { lit } else { darken(lit, cell.shade) };
                        put_block(pixels, len, pw, base_px + gx * scale, base_py + gy * scale, scale, color);
                    }
                }
                continue;
            }

            // ── Bitmap font fallback ──
            // Centred when the cell is larger than the font's glyph box,
            // which happens whenever a pack with big tiles is active.
            if let Some((glyph_width, bitmap)) = font::glyph_bitmap(cell.ch) {
                let off_x = cw.saturating_sub(font::CELL_W) / 2;
                let off_y = chh.saturating_sub(font::CELL_H) / 2;
                let draw_w = glyph_width.min(cw.saturating_sub(off_x));
                let draw_h = font::CELL_H.min(chh.saturating_sub(off_y));

                for gy in 0..draw_h {
                    let row = bitmap[gy as usize];
                    for gx in 0..draw_w {
                        if (row >> gx) & 1 == 0 {
                            continue; // background already painted
                        }
                        put_block(
                            pixels, len, pw,
                            base_px + (off_x + gx) * scale,
                            base_py + (off_y + gy) * scale,
                            scale, fg,
                        );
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
