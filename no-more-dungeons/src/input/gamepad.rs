//! Gamepad input, translated into the same [`Event::Key`] stream the
//! keyboard produces.
//!
//! Every `GameMode`/menu screen keeps working completely unmodified: the
//! translation from "gamepad button" to "logical key" happens once, here,
//! and every downstream handler (`handle_game_key`, `MenuState::handle_event`,
//! `ChargenState::handle_event`, ...) never knows or cares whether a
//! `Key::Up` came from an arrow key or a D-pad/stick.
//!
//! Backed by `gilrs`, which abstracts XInput/RawInput (Windows), evdev+udev
//! (Linux/BSD — this is what makes a Steam Deck's built-in controller, or
//! any generic USB/Bluetooth pad, work), IOKit (macOS), and the browser
//! Gamepad API (wasm32). No target-specific code lives in this file; `gilrs`
//! itself is the platform split.
//!
//! Only a **generic** gamepad layout is assumed — 4 face buttons, 2
//! shoulder bumpers, 2 shoulder triggers, the 2 small "special" buttons
//! every pad has (labelled Select/Back and Start/Menu depending on brand),
//! a D-pad, and both analog sticks. Nothing here depends on a specific
//! controller's extra buttons (paddles, touchpad, gyro, etc.), so this
//! covers a Steam Deck, an Xbox/PlayStation/Switch Pro controller, and
//! most generic USB pads identically.

use gilrs::{Axis, Button, EventType, Gilrs};
use super::{Event, Key, KeyEvent};

/// Analog stick deflection below this magnitude is treated as centered.
/// `gilrs::Gamepad::value` already applies the driver-reported deadzone;
/// this is a second, coarser threshold so a slightly-off-center stick
/// doesn't get read as a diagonal-ish direction.
const STICK_DEADZONE: f32 = 0.45;
/// Frames a direction must be held before auto-repeat kicks in — mirrors
/// the initial delay of a keyboard's OS-level key-repeat.
const REPEAT_DELAY_FRAMES: u32 = 14;
/// Frames between repeats once auto-repeat is active.
const REPEAT_INTERVAL_FRAMES: u32 = 6;

/// Polls a gamepad once per frame and emits synthetic key events.
pub struct GamepadInput {
    gilrs: Gilrs,
    /// Currently-held D-pad/stick direction, if any.
    dir: Option<Key>,
    /// Frames remaining until `dir` fires again.
    dir_timer: u32,
}

impl GamepadInput {
    /// Sets up gamepad polling. Returns `None` if no backend is available at
    /// all (e.g. a locked-down sandbox with no input subsystem) — the game
    /// runs fine without it, gamepad support is an enhancement, not a
    /// requirement.
    pub fn new() -> Option<Self> {
        Gilrs::new().ok().map(|gilrs| Self { gilrs, dir: None, dir_timer: 0 })
    }

    /// Drain gamepad events and append any resulting synthetic key events to
    /// `out`, in the same shape `Window::poll_events` produces. Call once
    /// per frame, alongside (not instead of) the keyboard poll — callers
    /// merge both into one event list and dispatch it uniformly.
    pub fn poll(&mut self, out: &mut Vec<Event>) {
        while let Some(ev) = self.gilrs.next_event() {
            if let EventType::ButtonPressed(button, _) = ev.event {
                if let Some(key) = button_to_key(button) {
                    out.push(Event::Key(KeyEvent::simple(key)));
                }
            }
        }
        self.tick_direction(out);
    }

    fn tick_direction(&mut self, out: &mut Vec<Event>) {
        let want = self
            .gilrs
            .gamepads()
            .find(|(_, g)| g.is_connected())
            .and_then(|(_, g)| current_direction(&g));

        if want != self.dir {
            // Direction changed: neutral → direction, direction → neutral,
            // or a snap straight from one direction to another without
            // passing through neutral in between. Either way, fire once
            // immediately and restart the repeat delay.
            if let Some(ref w) = want {
                out.push(Event::Key(KeyEvent::simple(w.clone())));
                self.dir_timer = REPEAT_DELAY_FRAMES;
            }
            self.dir = want;
            return;
        }

        if let Some(w) = want {
            if self.dir_timer == 0 {
                out.push(Event::Key(KeyEvent::simple(w)));
                self.dir_timer = REPEAT_INTERVAL_FRAMES;
            } else {
                self.dir_timer -= 1;
            }
        }
    }
}

/// Reads the current D-pad/stick state into one of the 4 cardinal
/// directions the game actually understands (movement and cursor
/// navigation are never diagonal-in-one-keypress anywhere in this codebase,
/// so a diagonal stick deflection just picks its dominant axis).
fn current_direction(gp: &gilrs::Gamepad<'_>) -> Option<Key> {
    // D-pad is digital and unambiguous, so it wins over the sticks whenever
    // it's pressed at all.
    if gp.is_pressed(Button::DPadUp) { return Some(Key::Up); }
    if gp.is_pressed(Button::DPadDown) { return Some(Key::Down); }
    if gp.is_pressed(Button::DPadLeft) { return Some(Key::Left); }
    if gp.is_pressed(Button::DPadRight) { return Some(Key::Right); }

    // Both sticks drive the same 4 directions (movement/menu navigation
    // never distinguishes "left stick" from "right stick" anywhere in the
    // game), so whichever is deflected further wins.
    let (lx, ly) = (gp.value(Axis::LeftStickX), gp.value(Axis::LeftStickY));
    let (rx, ry) = (gp.value(Axis::RightStickX), gp.value(Axis::RightStickY));
    let (x, y) = if lx.abs().max(ly.abs()) >= rx.abs().max(ry.abs()) { (lx, ly) } else { (rx, ry) };

    if x.abs() < STICK_DEADZONE && y.abs() < STICK_DEADZONE {
        return None;
    }
    if x.abs() > y.abs() {
        Some(if x > 0.0 { Key::Right } else { Key::Left })
    } else {
        // gilrs reports +1.0 as "stick pushed up".
        Some(if y > 0.0 { Key::Up } else { Key::Down })
    }
}

/// One-shot (non-directional) button → logical key mapping. See the module
/// doc comment for the generic-gamepad assumption. `Button::South`/`East`/
/// `West`/`North` are gilrs's platform-independent names for the 4 face
/// buttons (Xbox A/B/X/Y, PlayStation ✕/○/□/△, Nintendo/Steam Deck B/A/Y/X —
/// gilrs already normalizes the physical *position*, not the printed
/// label, so this one mapping is correct across brands).
fn button_to_key(button: Button) -> Option<Key> {
    match button {
        Button::South => Some(Key::Char('f')),         // Attack
        Button::West  => Some(Key::Char('e')),          // Interact
        Button::North => Some(Key::Enter),               // Confirm (menus/dialogue/equip/fire)
        Button::East  => Some(Key::Escape),              // Cancel / back
        Button::LeftTrigger   => Some(Key::Char('q')),  // Bumper L: special attack
        Button::RightTrigger  => Some(Key::Char('i')),  // Bumper R: inventory
        Button::LeftTrigger2  => Some(Key::Tab),          // Trigger L: switch panel/tab
        Button::RightTrigger2 => Some(Key::Char('c')),  // Trigger R: character sheet
        Button::Select => Some(Key::Char('v')),           // Vision list
        Button::Start  => Some(Key::Char('g')),           // Controls guide
        _ => None,
    }
}
