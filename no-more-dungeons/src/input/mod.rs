mod event;
mod gamepad;
mod keymap;

#[cfg(not(target_arch = "wasm32"))]
pub use event::convert_winit_key;
#[cfg(target_arch = "wasm32")]
pub use event::convert_web_key;
pub use event::{Event, Key, KeyEvent};
pub use gamepad::GamepadInput;
pub use keymap::KeyMap;
