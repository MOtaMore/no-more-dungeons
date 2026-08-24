/// Soporte de gamepad/mando usando gilrs.
/// Traduce eventos de gamepad a InputEvent::Key para que el juego
/// funcione sin cambios con mandos como el de Steam Deck.
use gilrs::{Axis, Button, Event, EventType, Gilrs};
use std::sync::atomic::{AtomicBool, Ordering};

use super::input::{InputEvent, Key, KeyInput};

/// Dead zone para los ejes analógicos (0.0–1.0).
const DEAD_ZONE: f32 = 0.4;

/// Flag global: true si el último input vino de un gamepad.
static GAMEPAD_ACTIVE: AtomicBool = AtomicBool::new(false);

/// Consulta si el último input fue de gamepad (para adaptar hints en la UI).
pub fn is_gamepad_active() -> bool {
    GAMEPAD_ACTIVE.load(Ordering::Relaxed)
}

/// Marca que el último input fue de teclado (llamar al recibir KeyboardInput).
pub fn mark_keyboard() {
    GAMEPAD_ACTIVE.store(false, Ordering::Relaxed);
}

/// Estado del gamepad para manejar ejes analógicos como input discreto.
pub struct GamepadState {
    gilrs: Gilrs,
    /// Estado anterior del stick izquierdo para detectar transiciones.
    stick_x: StickDir,
    stick_y: StickDir,
}

/// Dirección discreta de un eje del stick.
#[derive(Clone, Copy, PartialEq, Eq)]
enum StickDir {
    Neutral,
    Negative, // izquierda / arriba
    Positive, // derecha / abajo
}

impl GamepadState {
    pub fn new() -> Option<Self> {
        let gilrs = Gilrs::new().ok()?;
        Some(Self {
            gilrs,
            stick_x: StickDir::Neutral,
            stick_y: StickDir::Neutral,
        })
    }

    /// Recolecta eventos de gamepad y los traduce a InputEvents.
    pub fn poll(&mut self, out: &mut Vec<InputEvent>) {
        while let Some(Event { event, .. }) = self.gilrs.next_event() {
            match event {
                EventType::ButtonPressed(btn, _) => {
                    if let Some(key) = map_button(btn) {
                        GAMEPAD_ACTIVE.store(true, Ordering::Relaxed);
                        out.push(make_key(key));
                    }
                }
                EventType::AxisChanged(axis, value, _) => {
                    self.handle_axis(axis, value, out);
                }
                _ => {}
            }
        }
    }

    /// Convierte movimiento analógico en eventos discretos (una sola vez al cruzar el umbral).
    fn handle_axis(&mut self, axis: Axis, value: f32, out: &mut Vec<InputEvent>) {
        match axis {
            Axis::LeftStickX => {
                let dir = axis_to_dir(value);
                if dir != self.stick_x {
                    self.stick_x = dir;
                    match dir {
                        StickDir::Negative => {
                            GAMEPAD_ACTIVE.store(true, Ordering::Relaxed);
                            out.push(make_key(Key::Char('a')));
                        }
                        StickDir::Positive => {
                            GAMEPAD_ACTIVE.store(true, Ordering::Relaxed);
                            out.push(make_key(Key::Char('d')));
                        }
                        StickDir::Neutral => {}
                    }
                }
            }
            Axis::LeftStickY => {
                let dir = axis_to_dir(value);
                if dir != self.stick_y {
                    self.stick_y = dir;
                    match dir {
                        StickDir::Positive => {
                            GAMEPAD_ACTIVE.store(true, Ordering::Relaxed);
                            out.push(make_key(Key::Char('w')));
                        }
                        StickDir::Negative => {
                            GAMEPAD_ACTIVE.store(true, Ordering::Relaxed);
                            out.push(make_key(Key::Char('s')));
                        }
                        StickDir::Neutral => {}
                    }
                }
            }
            _ => {}
        }
    }
}

/// Convierte un valor de eje float a dirección discreta.
fn axis_to_dir(value: f32) -> StickDir {
    if value < -DEAD_ZONE {
        StickDir::Negative
    } else if value > DEAD_ZONE {
        StickDir::Positive
    } else {
        StickDir::Neutral
    }
}

/// Mapea un botón de gamepad a una Key del juego.
/// Layout basado en mando estándar / Steam Deck:
///   A (South)  = Enter  (confirmar, interactuar)
///   B (East)   = Escape (cancelar, volver, pausa)
///   X (West)   = Space  (esperar turno)
///   Y (North)  = 'i'    (inventario)
///   DPad       = WASD   (movimiento / navegación)
///   Select     = Tab    (cambiar panel en cofres)
fn map_button(btn: Button) -> Option<Key> {
    match btn {
        Button::South => Some(Key::Enter),
        Button::East => Some(Key::Escape),
        Button::West => Some(Key::Char(' ')),
        Button::North => Some(Key::Char('i')),
        Button::DPadUp => Some(Key::Char('w')),
        Button::DPadDown => Some(Key::Char('s')),
        Button::DPadLeft => Some(Key::Char('a')),
        Button::DPadRight => Some(Key::Char('d')),
        Button::Select => Some(Key::Tab),
        _ => None,
    }
}

/// Crea un InputEvent::Key sin modificadores.
fn make_key(code: Key) -> InputEvent {
    InputEvent::Key(KeyInput {
        code,
        shift: false,
        ctrl: false,
        alt: false,
    })
}
