pub mod buffer;
pub mod cell;
pub mod color;
pub mod console;
pub mod font;
pub mod gamepad;
pub mod input;
pub mod rect;
pub mod renderer;

// Re-exports para uso cómodo.
#[allow(unused_imports)]
pub use buffer::Buffer;
#[allow(unused_imports)]
pub use cell::Cell;
#[allow(unused_imports)]
pub use color::Color;
#[allow(unused_imports)]
pub use console::Console;
#[allow(unused_imports)]
pub use input::{InputEvent, Key, KeyInput};
#[allow(unused_imports)]
pub use rect::Rect;
