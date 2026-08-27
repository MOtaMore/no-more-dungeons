use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{
    CanvasRenderingContext2d, HtmlCanvasElement, ImageData, KeyboardEvent,
};

use super::renderer::{cell_h, cell_w, Renderer};
use crate::input::{self, Event};

/// Browser window wrapper: canvas element + 2D context + event queue.
pub struct Window {
    canvas: HtmlCanvasElement,
    ctx: CanvasRenderingContext2d,
    running: bool,
    events: Rc<RefCell<Vec<Event>>>,
    grid_width: u32,
    grid_height: u32,
    scale: u32,
    rgba_buf: Vec<u8>,
    _closures: Vec<Closure<dyn FnMut(KeyboardEvent)>>,
}

impl Window {
    pub fn new(
        _title: &str,
        grid_w: u32,
        grid_h: u32,
        scale: u32,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let scale = scale.max(1);
        let win = web_sys::window().ok_or("no global window")?;
        let doc = win.document().ok_or("no document")?;

        // Try to find an existing canvas, otherwise create one.
        let canvas: HtmlCanvasElement = match doc.get_element_by_id("game-canvas") {
            Some(el) => el.dyn_into().map_err(|_| "element is not a canvas")?,
            None => {
                let c = doc
                    .create_element("canvas")
                    .map_err(|_| "create_element failed")?
                    .dyn_into::<HtmlCanvasElement>()
                    .map_err(|_| "not a canvas")?;
                c.set_id("game-canvas");
                doc.body()
                    .ok_or("no body")?
                    .append_child(&c)
                    .map_err(|_| "append_child failed")?;
                c
            }
        };

        let pw = grid_w * cell_w() * scale;
        let ph = grid_h * cell_h() * scale;
        canvas.set_width(pw);
        canvas.set_height(ph);
        // CSS sizing so the canvas fills the screen but the internal resolution stays fixed.
        let style = canvas.style();
        let _ = style.set_property("width", "100%");
        let _ = style.set_property("height", "100%");
        let _ = style.set_property("object-fit", "contain");
        let _ = style.set_property("image-rendering", "pixelated");

        let ctx: CanvasRenderingContext2d = canvas
            .get_context("2d")
            .map_err(|_| "get_context failed")?
            .ok_or("no 2d context")?
            .dyn_into()
            .map_err(|_| "not CanvasRenderingContext2d")?;
        // Disable anti-aliasing for crisp pixels.
        ctx.set_image_smoothing_enabled(false);

        let events: Rc<RefCell<Vec<Event>>> = Rc::new(RefCell::new(Vec::new()));

        // Attach keyboard listener on the document (works inside iframes like itch.io).
        let mut closures: Vec<Closure<dyn FnMut(KeyboardEvent)>> = Vec::new();
        {
            let ev_queue = events.clone();
            let closure = Closure::<dyn FnMut(KeyboardEvent)>::new(move |ke: KeyboardEvent| {
                ke.prevent_default();
                if ke.repeat() {
                    return;
                }
                if let Some(ev) = input::convert_web_key(&ke) {
                    ev_queue.borrow_mut().push(ev);
                }
            });
            doc.add_event_listener_with_callback("keydown", closure.as_ref().unchecked_ref())
                .map_err(|_| "addEventListener failed")?;
            closures.push(closure);
        }

        // Focus the canvas so it receives key events.
        canvas.set_tab_index(0);
        let _ = canvas.focus();

        let pixel_count = (pw * ph) as usize;
        Ok(Self {
            canvas,
            ctx,
            running: true,
            events,
            grid_width: grid_w,
            grid_height: grid_h,
            scale,
            rgba_buf: vec![0u8; pixel_count * 4],
            _closures: closures,
        })
    }

    pub fn is_running(&self) -> bool {
        self.running
    }

    pub fn grid_size(&self) -> (u32, u32) {
        (self.grid_width, self.grid_height)
    }

    /// Present the renderer's pixel buffer to the canvas.
    pub fn present(&mut self, renderer: &Renderer) -> Result<(), Box<dyn std::error::Error>> {
        let src = renderer.pixels();
        let w = renderer.pixel_width() as usize;
        let h = renderer.pixel_height() as usize;
        let n = w * h;
        let needed = n * 4;

        // Reuse the RGBA buffer, only resize when dimensions change.
        if self.rgba_buf.len() != needed {
            self.rgba_buf.resize(needed, 0);
        }

        // Convert 0x00RRGGBB → RGBA u8 array.
        let rgba = &mut self.rgba_buf;
        for (i, &px) in src.iter().enumerate().take(n) {
            let base = i * 4;
            rgba[base] = ((px >> 16) & 0xFF) as u8;
            rgba[base + 1] = ((px >> 8) & 0xFF) as u8;
            rgba[base + 2] = (px & 0xFF) as u8;
            rgba[base + 3] = 255;
        }

        // Ensure canvas physical size matches.
        if self.canvas.width() != w as u32 || self.canvas.height() != h as u32 {
            self.canvas.set_width(w as u32);
            self.canvas.set_height(h as u32);
        }

        let img = ImageData::new_with_u8_clamped_array_and_sh(
            wasm_bindgen::Clamped(rgba),
            w as u32,
            h as u32,
        )
        .map_err(|_| "ImageData creation failed")?;

        self.ctx
            .put_image_data(&img, 0.0, 0.0)
            .map_err(|_| "putImageData failed")?;

        Ok(())
    }

    /// Return all pending events (non-blocking).
    pub fn poll_events(&mut self, _timeout_ms: u64) -> Vec<Event> {
        let mut q = self.events.borrow_mut();
        std::mem::take(&mut *q)
    }
}
