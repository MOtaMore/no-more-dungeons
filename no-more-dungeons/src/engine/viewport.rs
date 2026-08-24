/// Camera/viewport for projecting a large world map onto a screen region.
///
/// The viewport defines a rectangular window into world coordinates.
/// World coordinates use i32 (supporting negative coordinates for infinite maps).
pub struct Viewport {
    /// Top-left corner of the viewport in world coordinates.
    pub camera_x: i32,
    pub camera_y: i32,
    /// Size of the viewport in cells.
    pub width: u32,
    pub height: u32,
}

impl Viewport {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            camera_x: 0,
            camera_y: 0,
            width,
            height,
        }
    }

    /// Center the viewport on a world position.
    pub fn center_on(&mut self, x: i32, y: i32) {
        self.camera_x = x - (self.width as i32) / 2;
        self.camera_y = y - (self.height as i32) / 2;
    }

    /// Center on a position, but clamp so the viewport doesn't go outside map bounds.
    pub fn center_on_clamped(&mut self, x: i32, y: i32, map_w: u32, map_h: u32) {
        self.center_on(x, y);
        self.camera_x = self.camera_x.clamp(0, (map_w as i32 - self.width as i32).max(0));
        self.camera_y = self.camera_y.clamp(0, (map_h as i32 - self.height as i32).max(0));
    }

    /// Convert world coordinates to screen coordinates within this viewport.
    /// Returns None if the world position is outside the viewport.
    pub fn world_to_screen(&self, wx: i32, wy: i32) -> Option<(u32, u32)> {
        let sx = wx - self.camera_x;
        let sy = wy - self.camera_y;
        if sx >= 0 && sy >= 0 && (sx as u32) < self.width && (sy as u32) < self.height {
            Some((sx as u32, sy as u32))
        } else {
            None
        }
    }

    /// Convert screen coordinates back to world coordinates.
    pub fn screen_to_world(&self, sx: u32, sy: u32) -> (i32, i32) {
        (self.camera_x + sx as i32, self.camera_y + sy as i32)
    }

    /// Check if a world position is visible in this viewport.
    pub fn is_visible(&self, wx: i32, wy: i32) -> bool {
        self.world_to_screen(wx, wy).is_some()
    }

    /// Get the visible world bounds (inclusive min, exclusive max).
    pub fn visible_bounds(&self) -> (i32, i32, i32, i32) {
        (
            self.camera_x,
            self.camera_y,
            self.camera_x + self.width as i32,
            self.camera_y + self.height as i32,
        )
    }

    /// Resize the viewport (e.g. when the game panel changes size).
    pub fn resize(&mut self, width: u32, height: u32) {
        self.width = width;
        self.height = height;
    }
}
