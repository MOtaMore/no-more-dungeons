//! Runtime cell metrics.
//!
//! The terminal grid is measured in cells; how many pixels a cell occupies
//! depends on what is drawing it. With no texture pack loaded a cell is the
//! bitmap font's glyph box (10×13). A texture pack replaces that with its own
//! tile size, so the metrics have to be readable from the renderer, the
//! native window and the web canvas without threading a parameter through
//! every call site — hence the process-wide atomics, mirroring how
//! `game::i18n` tracks the active language.

use std::sync::atomic::{AtomicU32, Ordering};

use super::font;

static CELL_W: AtomicU32 = AtomicU32::new(font::CELL_W);
static CELL_H: AtomicU32 = AtomicU32::new(font::CELL_H);

/// Current cell width in pixels (before the integer `scale` factor).
pub fn cell_w() -> u32 {
    CELL_W.load(Ordering::Relaxed)
}

/// Current cell height in pixels (before the integer `scale` factor).
pub fn cell_h() -> u32 {
    CELL_H.load(Ordering::Relaxed)
}

/// Override the cell size — called when a texture pack is activated.
/// Both dimensions are clamped to a sane range so a malformed pack can't
/// produce a zero-sized (or absurdly large) window.
pub fn set_cell_size(w: u32, h: u32) {
    CELL_W.store(w.clamp(4, 64), Ordering::Relaxed);
    CELL_H.store(h.clamp(4, 64), Ordering::Relaxed);
}

/// Restore the bitmap font's cell size — called when the pack is unloaded.
pub fn reset_cell_size() {
    CELL_W.store(font::CELL_W, Ordering::Relaxed);
    CELL_H.store(font::CELL_H, Ordering::Relaxed);
}

/// Integer zoom to render at, given the caller's preferred `base`.
///
/// The font's 10×13 cell needs doubling to be comfortable; a 16×16 (or
/// larger) tile does not, and doubling it would demand a ~2900px-wide window
/// for the standard 90-column grid. Halving the zoom for big tiles keeps the
/// window a sane size on a normal monitor.
pub fn auto_scale(base: u32) -> u32 {
    if cell_w() >= 16 || cell_h() >= 16 {
        (base / 2).max(1)
    } else {
        base.max(1)
    }
}
