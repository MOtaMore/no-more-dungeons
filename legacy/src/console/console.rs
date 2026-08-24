use std::num::NonZeroU32;
use std::sync::Arc;
use std::time::Duration;

use winit::application::ApplicationHandler;
use winit::event::{ElementState, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::ModifiersState;
use winit::platform::pump_events::{EventLoopExtPumpEvents, PumpStatus};
use winit::window::{Window, WindowAttributes, WindowId};

use super::buffer::Buffer;
use super::gamepad::GamepadState;
use super::input::{self, InputEvent};
use super::renderer::{Renderer, CELL_H, CELL_W, SCALE};

/// Tamaño de la grilla por defecto (en celdas).
const DEFAULT_COLS: u16 = 80;
const DEFAULT_ROWS: u16 = 40;

/// Estado gráfico: ventana + superficie de softbuffer.
struct GfxState {
    _window: Arc<Window>,
    _context: softbuffer::Context<Arc<Window>>,
    surface: softbuffer::Surface<Arc<Window>, Arc<Window>>,
}

/// La consola principal del juego.
/// Maneja el buffer, renderizado e input en un solo lugar.
pub struct Console {
    event_loop: EventLoop<()>,
    gfx: Option<GfxState>,
    buffer: Buffer,
    renderer: Renderer,
    width: u16,
    height: u16,
    running: bool,
    pending_events: Vec<InputEvent>,
    modifiers: ModifiersState,
    gamepad: Option<GamepadState>,
}

/// Handler temporal para recolectar eventos de winit en cada pump.
struct EventCollector<'a> {
    gfx: &'a mut Option<GfxState>,
    events: &'a mut Vec<InputEvent>,
    modifiers: &'a mut ModifiersState,
    close_requested: bool,
    new_size: Option<(u32, u32)>,
    grid_w: u16,
    grid_h: u16,
}

impl ApplicationHandler for EventCollector<'_> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.gfx.is_some() {
            return;
        }
        let pw = self.grid_w as u32 * CELL_W * SCALE;
        let ph = self.grid_h as u32 * CELL_H * SCALE;
        let attrs = WindowAttributes::default()
            .with_title("No More Dungeons")
            .with_inner_size(winit::dpi::PhysicalSize::new(pw, ph))
            .with_resizable(false);
        let window = Arc::new(event_loop.create_window(attrs).unwrap());
        let context = softbuffer::Context::new(window.clone()).unwrap();
        let surface = softbuffer::Surface::new(&context, window.clone()).unwrap();
        *self.gfx = Some(GfxState { _window: window, _context: context, surface });
    }

    fn window_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => {
                self.close_requested = true;
            }
            WindowEvent::ModifiersChanged(mods) => {
                *self.modifiers = mods.state();
            }
            WindowEvent::KeyboardInput {
                event: key_event,
                is_synthetic: false,
                ..
            } => {
                if key_event.state == ElementState::Pressed {
                    if let Some(ie) = input::convert_key_event(&key_event, *self.modifiers) {
                        super::gamepad::mark_keyboard();
                        self.events.push(ie);
                    }
                }
            }
            WindowEvent::Resized(size) => {
                self.new_size = Some((size.width, size.height));
            }
            _ => {}
        }
    }
}

impl Console {
    /// Crea e inicializa la consola gráfica con una ventana.
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let event_loop = EventLoop::new()?;

        let mut console = Self {
            event_loop,
            gfx: None,
            buffer: Buffer::new(DEFAULT_COLS, DEFAULT_ROWS),
            renderer: Renderer::new(DEFAULT_COLS, DEFAULT_ROWS),
            width: DEFAULT_COLS,
            height: DEFAULT_ROWS,
            running: true,
            pending_events: Vec::new(),
            modifiers: ModifiersState::empty(),
            gamepad: GamepadState::new(),
        };

        // Bombear eventos una vez para crear la ventana (trigger resumed).
        for _ in 0..10 {
            console.pump(Some(Duration::from_millis(50)));
            if console.gfx.is_some() {
                break;
            }
        }

        Ok(console)
    }

    /// ¿Está corriendo?
    pub fn is_running(&self) -> bool {
        self.running
    }

    /// Referencia mutable al buffer para dibujar.
    pub fn buffer_mut(&mut self) -> &mut Buffer {
        &mut self.buffer
    }

    /// Limpia el buffer completo.
    pub fn clear(&mut self) {
        self.buffer.clear();
    }

    /// Renderiza el buffer actual a la ventana.
    pub fn present_crt(&mut self, crt: bool) -> Result<(), Box<dyn std::error::Error>> {
        self.renderer.render(&self.buffer);
        if crt {
            self.renderer.apply_crt();
        }

        if let Some(gfx) = &mut self.gfx {
            let pw = self.renderer.pixel_width;
            let ph = self.renderer.pixel_height;

            gfx.surface.resize(
                NonZeroU32::new(pw).unwrap(),
                NonZeroU32::new(ph).unwrap(),
            )?;

            let mut fb = gfx.surface.buffer_mut()?;
            fb.copy_from_slice(&self.renderer.pixels);
            fb.present()?;
        }

        // Procesar eventos pendientes de la ventana (RedrawRequested, etc).
        self.pump(Some(Duration::ZERO));

        Ok(())
    }

    /// Renderiza el buffer actual a la ventana (sin CRT).
    pub fn present(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.present_crt(false)
    }

    /// Poll de evento con timeout en milisegundos.
    /// Si `timeout_ms` es 0, bloquea hasta recibir un evento.
    pub fn poll_event(&mut self, timeout_ms: u64) -> InputEvent {
        // Si ya tenemos eventos pendientes, devolver el primero.
        if !self.pending_events.is_empty() {
            return self.pending_events.remove(0);
        }

        let timeout = if timeout_ms == 0 {
            // Bloquear: usar un timeout largo, repetir hasta obtener evento.
            None
        } else {
            Some(Duration::from_millis(timeout_ms))
        };

        self.pump(timeout);

        if !self.pending_events.is_empty() {
            self.pending_events.remove(0)
        } else {
            InputEvent::None
        }
    }

    /// Fuerza redibujo completo en el siguiente present().
    pub fn invalidate(&mut self) {
        // Con el renderer de píxeles siempre se redibujan todas las celdas.
    }

    /// Bombea eventos de winit y gamepad.
    fn pump(&mut self, timeout: Option<Duration>) {
        let (close_requested, new_size) = {
            let mut collector = EventCollector {
                gfx: &mut self.gfx,
                events: &mut self.pending_events,
                modifiers: &mut self.modifiers,
                close_requested: false,
                new_size: None,
                grid_w: self.width,
                grid_h: self.height,
            };

            let status = self.event_loop.pump_app_events(timeout, &mut collector);

            let close = collector.close_requested || matches!(status, PumpStatus::Exit(_));
            (close, collector.new_size)
        };

        // Recolectar eventos de gamepad (después de soltar el collector).
        if let Some(gp) = &mut self.gamepad {
            gp.poll(&mut self.pending_events);
        }

        if close_requested {
            self.running = false;
        }

        if let Some((pw, ph)) = new_size {
            let new_w = (pw / (CELL_W * SCALE)) as u16;
            let new_h = (ph / (CELL_H * SCALE)) as u16;
            if new_w > 0 && new_h > 0 && (new_w != self.width || new_h != self.height) {
                self.width = new_w;
                self.height = new_h;
                self.buffer.resize(new_w, new_h);
                self.renderer.resize(new_w, new_h);
            }
        }
    }
}
