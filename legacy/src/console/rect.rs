/// Un rectángulo en coordenadas de consola.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub height: u16,
}

impl Rect {
    pub fn new(x: u16, y: u16, width: u16, height: u16) -> Self {
        Self { x, y, width, height }
    }

    /// Rectángulo que cubre toda la consola dado un tamaño.
    pub fn full(width: u16, height: u16) -> Self {
        Self { x: 0, y: 0, width, height }
    }

    /// Región interior (sin bordes).
    pub fn inner(&self) -> Self {
        if self.width < 2 || self.height < 2 {
            return *self;
        }
        Self {
            x: self.x + 1,
            y: self.y + 1,
            width: self.width.saturating_sub(2),
            height: self.height.saturating_sub(2),
        }
    }

    /// Coordenada X final (exclusiva).
    pub fn right(&self) -> u16 {
        self.x + self.width
    }

    /// Coordenada Y final (exclusiva).
    pub fn bottom(&self) -> u16 {
        self.y + self.height
    }

    /// Divide horizontalmente: retorna (arriba, abajo).
    /// `top_height` es la altura de la parte superior.
    pub fn split_horizontal(&self, top_height: u16) -> (Rect, Rect) {
        let top = Rect::new(self.x, self.y, self.width, top_height.min(self.height));
        let bottom = Rect::new(
            self.x,
            self.y + top.height,
            self.width,
            self.height.saturating_sub(top.height),
        );
        (top, bottom)
    }

    /// Divide verticalmente: retorna (izquierda, derecha).
    /// `left_width` es el ancho de la parte izquierda.
    pub fn split_vertical(&self, left_width: u16) -> (Rect, Rect) {
        let left = Rect::new(self.x, self.y, left_width.min(self.width), self.height);
        let right = Rect::new(
            self.x + left.width,
            self.y,
            self.width.saturating_sub(left.width),
            self.height,
        );
        (left, right)
    }
}
