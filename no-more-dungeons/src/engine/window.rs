use std::num::NonZeroU32;
use std::sync::Arc;
use std::time::Duration;

use winit::application::ApplicationHandler;
use winit::event::{ElementState, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::ModifiersState;
use winit::platform::pump_events::{EventLoopExtPumpEvents, PumpStatus};
use winit::window::{Icon, Window as WinitWindow, WindowAttributes, WindowId};

use super::renderer::{cell_h, cell_w, Renderer};
use crate::input::{self, Event};

/// Graphics state: OS window + softbuffer surface.
struct GfxState {
    window: Arc<WinitWindow>,
    _context: softbuffer::Context<Arc<WinitWindow>>,
    surface: softbuffer::Surface<Arc<WinitWindow>, Arc<WinitWindow>>,
}

/// OS window wrapper that manages the event loop, graphics surface, and input collection.
pub struct Window {
    event_loop: EventLoop<()>,
    gfx: Option<GfxState>,
    running: bool,
    pending_events: Vec<Event>,
    modifiers: ModifiersState,
    grid_width: u32,
    grid_height: u32,
    scale: u32,
    title: String,
    /// Cell size observed on the last poll. When a texture pack is swapped
    /// the metrics change without the OS window changing size, so the grid
    /// has to be recomputed off this rather than off a resize event.
    cell_size: (u32, u32),
}

/// Temporary handler passed to winit's pump_app_events to collect events.
struct EventCollector<'a> {
    gfx: &'a mut Option<GfxState>,
    events: &'a mut Vec<Event>,
    modifiers: &'a mut ModifiersState,
    close_requested: bool,
    new_size: Option<(u32, u32)>,
    grid_w: u32,
    grid_h: u32,
    scale: u32,
    title: &'a str,
}

impl ApplicationHandler for EventCollector<'_> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.gfx.is_some() {
            return;
        }
        let lw = self.grid_w * cell_w() * self.scale;
        let lh = self.grid_h * cell_h() * self.scale;
        // Minimum: 60×24 grid cells
        let min_lw = 60 * cell_w() * self.scale;
        let min_lh = 24 * cell_h() * self.scale;
        let mut attrs = WindowAttributes::default()
            .with_title(self.title)
            .with_inner_size(winit::dpi::LogicalSize::new(lw, lh))
            .with_min_inner_size(winit::dpi::LogicalSize::new(min_lw, min_lh))
            .with_resizable(true);

        // Embed and decode the .ico for the window icon.
        let ico_bytes = include_bytes!("../nomoredungeons.ico");
        if let Ok(img) = image::load_from_memory_with_format(ico_bytes, image::ImageFormat::Ico) {
            let rgba = img.to_rgba8();
            let (w, h) = (rgba.width(), rgba.height());
            if let Ok(icon) = Icon::from_rgba(rgba.into_raw(), w, h) {
                attrs = attrs.with_window_icon(Some(icon));
            }
        }
        let window = match event_loop.create_window(attrs) {
            Ok(w) => Arc::new(w),
            Err(_) => return,
        };
        let context = match softbuffer::Context::new(window.clone()) {
            Ok(c) => c,
            Err(_) => return,
        };
        let surface = match softbuffer::Surface::new(&context, window.clone()) {
            Ok(s) => s,
            Err(_) => return,
        };
        *self.gfx = Some(GfxState {
            window,
            _context: context,
            surface,
        });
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
                    if let Some(ev) = input::convert_winit_key(&key_event, *self.modifiers) {
                        self.events.push(ev);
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

impl Window {
    /// Create a new window with the given title and grid dimensions.
    pub fn new(
        title: &str,
        grid_w: u32,
        grid_h: u32,
        scale: u32,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let event_loop = EventLoop::new()?;
        let scale = scale.max(1);

        let mut win = Self {
            event_loop,
            gfx: None,
            running: true,
            pending_events: Vec::new(),
            modifiers: ModifiersState::empty(),
            grid_width: grid_w,
            grid_height: grid_h,
            scale,
            title: title.to_string(),
            cell_size: (cell_w(), cell_h()),
        };

        // Pump events to trigger window creation (resumed handler).
        for _ in 0..10 {
            win.pump(Some(Duration::from_millis(50)));
            if win.gfx.is_some() {
                break;
            }
        }

        Ok(win)
    }

    pub fn is_running(&self) -> bool {
        self.running
    }

    pub fn grid_size(&self) -> (u32, u32) {
        (self.grid_width, self.grid_height)
    }

    /// Present the renderer's pixel buffer to the screen.
    /// Ask the OS to resize the window so `grid_w`×`grid_h` cells fit exactly
    /// at the current metrics.
    ///
    /// Swapping a texture pack changes how many pixels a cell takes without
    /// changing the window, which would silently shrink or stretch the usable
    /// grid — a 16px pack traded for the 10×13 font at 2× zoom loses a third
    /// of its columns. Re-asking for the standard grid keeps the layout the
    /// player expects.
    pub fn request_grid_size(&mut self, grid_w: u32, grid_h: u32) {
        if let Some(gfx) = &self.gfx {
            let lw = grid_w * cell_w() * self.scale;
            let lh = grid_h * cell_h() * self.scale;
            let _ = gfx
                .window
                .request_inner_size(winit::dpi::LogicalSize::new(lw, lh));
        }
    }

    /// Change the integer zoom used to turn window pixels into grid cells.
    /// Pairs with `Renderer::set_scale` when a texture pack is swapped; the
    /// zeroed cell size forces a regrid on the next poll.
    pub fn set_scale(&mut self, scale: u32) {
        self.scale = scale.max(1);
        self.cell_size = (0, 0);
    }

    pub fn present(&mut self, renderer: &Renderer) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(gfx) = &mut self.gfx {
            // Use the window's actual physical size for the surface —
            // this avoids DPI-scaling mismatches on high-DPI displays.
            let win_size = gfx.window.inner_size();
            let surf_w = win_size.width.max(1);
            let surf_h = win_size.height.max(1);

            gfx.surface.resize(
                NonZeroU32::new(surf_w).ok_or("zero width")?,
                NonZeroU32::new(surf_h).ok_or("zero height")?,
            )?;

            let src = renderer.pixels();
            let src_w = renderer.pixel_width() as usize;
            let src_h = renderer.pixel_height() as usize;
            let dst_w = surf_w as usize;
            let dst_h = surf_h as usize;

            let mut fb = gfx.surface.buffer_mut()?;

            // Fill the entire surface with black first, then blit the
            // rendered pixels. This handles the case where the physical
            // window is larger than the renderer output (DPI scaling).
            fb.fill(0);
            let copy_w = src_w.min(dst_w);
            let copy_h = src_h.min(dst_h);
            for y in 0..copy_h {
                let src_row = &src[y * src_w..y * src_w + copy_w];
                let dst_start = y * dst_w;
                fb[dst_start..dst_start + copy_w].copy_from_slice(src_row);
            }

            fb.present()?;
        }

        // Process any pending window system events.
        self.pump(Some(Duration::ZERO));
        Ok(())
    }

    /// Poll for input events with a timeout in milliseconds.
    /// Returns all events accumulated during the poll period.
    pub fn poll_events(&mut self, timeout_ms: u64) -> Vec<Event> {
        if self.pending_events.is_empty() {
            let timeout = if timeout_ms == 0 {
                Some(Duration::ZERO)
            } else {
                Some(Duration::from_millis(timeout_ms))
            };
            self.pump(timeout);
        }

        std::mem::take(&mut self.pending_events)
    }

    /// Internal: pump winit events.
    fn pump(&mut self, timeout: Option<Duration>) {
        let (close_requested, new_size) = {
            let mut collector = EventCollector {
                gfx: &mut self.gfx,
                events: &mut self.pending_events,
                modifiers: &mut self.modifiers,
                close_requested: false,
                new_size: None,
                grid_w: self.grid_width,
                grid_h: self.grid_height,
                scale: self.scale,
                title: &self.title,
            };

            let status = self.event_loop.pump_app_events(timeout, &mut collector);
            let close = collector.close_requested || matches!(status, PumpStatus::Exit(_));
            (close, collector.new_size)
        };

        if close_requested {
            self.running = false;
        }

        // A texture pack swap changes the cell size without resizing the OS
        // window; treat that as a resize of the current physical size so the
        // grid is recomputed against the new metrics.
        let cur_cell = (cell_w(), cell_h());
        let new_size = if cur_cell != self.cell_size {
            self.cell_size = cur_cell;
            self.gfx
                .as_ref()
                .map(|g| {
                    let s = g.window.inner_size();
                    (s.width, s.height)
                })
                .or(new_size)
        } else {
            new_size
        };

        if let Some((pw, ph)) = new_size {
            // Convert physical pixels to logical pixels using the window's DPI scale factor.
            let dpi = self.gfx.as_ref()
                .map(|g| g.window.scale_factor())
                .unwrap_or(1.0);
            let lw = (pw as f64 / dpi) as u32;
            let lh = (ph as f64 / dpi) as u32;
            let new_w = lw / (cell_w() * self.scale);
            let new_h = lh / (cell_h() * self.scale);
            if new_w > 0 && new_h > 0 && (new_w != self.grid_width || new_h != self.grid_height) {
                self.grid_width = new_w;
                self.grid_height = new_h;
                self.pending_events.push(Event::Resize(new_w, new_h));
            }
        }
    }
}
