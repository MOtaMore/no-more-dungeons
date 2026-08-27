pub mod audio;
mod color;
mod font;
mod glyph;
mod metrics;
mod renderer;
mod terminal;
mod texture;
mod viewport;

#[cfg(not(target_arch = "wasm32"))]
mod window;
#[cfg(target_arch = "wasm32")]
mod web_window;
#[cfg(target_arch = "wasm32")]
mod web_audio;

#[cfg(not(target_arch = "wasm32"))]
pub use audio::AudioEngine;
#[cfg(target_arch = "wasm32")]
pub use web_audio::AudioEngine;

pub use color::Color;
pub use glyph::{Glyph, STYLE_BOLD, STYLE_DIM, STYLE_NONE, STYLE_REVERSE};
pub use metrics::{auto_scale, cell_h, cell_w, reset_cell_size, set_cell_size};
pub use renderer::{CrtParams, Renderer};
pub use texture::{Sprite, TexturePack};
pub use terminal::{box_chars, double_box, Terminal};
pub use viewport::Viewport;

#[cfg(not(target_arch = "wasm32"))]
pub use window::Window;
#[cfg(target_arch = "wasm32")]
pub use web_window::Window;
