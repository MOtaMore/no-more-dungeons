/// Tipo de tile en el mapa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    Wall,
    Floor,
    DoorClosed,
    DoorOpen,
    StairsDown,
    StairsUp,
    Chest,
    ChestOpen,
    Anvil,      // Herrero
    ShopCounter, // Comerciante
    Loom,       // Costurera
    Void,       // Fuera del mapa / no generado
    Water,      // Agua profunda (no transitable)
    ShallowWater, // Agua poco profunda (transitable, desagüe)
    Blood,      // Sangre en el suelo (decoración transitable)
    Gravel,     // Grava suelta (minas)
    Moss,       // Musgo/moho (minas pútridas)
    Bone,       // Suelo de hueso (necro limbo)
    HunterPost, // Cazador
}

impl Tile {
    pub fn is_walkable(self) -> bool {
        matches!(self, Tile::Floor | Tile::DoorOpen | Tile::StairsDown | Tile::StairsUp
            | Tile::Chest | Tile::ChestOpen | Tile::Anvil | Tile::ShopCounter | Tile::Loom
            | Tile::ShallowWater | Tile::Blood | Tile::Gravel | Tile::Moss | Tile::Bone
            | Tile::HunterPost)
    }

    pub fn is_transparent(self) -> bool {
        matches!(self, Tile::Floor | Tile::DoorOpen | Tile::StairsDown | Tile::StairsUp
            | Tile::Chest | Tile::ChestOpen | Tile::Anvil | Tile::ShopCounter | Tile::Loom
            | Tile::Water | Tile::ShallowWater | Tile::Blood | Tile::Gravel | Tile::Moss | Tile::Bone
            | Tile::HunterPost)
    }

    /// Devuelve true si es un tipo de suelo base (sin objetos ni puertas).
    pub fn is_floor_like(self) -> bool {
        matches!(self, Tile::Floor | Tile::ShallowWater | Tile::Blood
            | Tile::Gravel | Tile::Moss | Tile::Bone)
    }

    pub fn glyph(self) -> char {
        match self {
            Tile::Wall => '#',
            Tile::Floor => '.',
            Tile::DoorClosed => '+',
            Tile::DoorOpen => '/',
            Tile::StairsDown => '>',
            Tile::StairsUp => '<',
            Tile::Chest => '=',
            Tile::ChestOpen => '-',
            Tile::Anvil => '&',
            Tile::ShopCounter => '$',
            Tile::Loom => '%',
            Tile::Void => ' ',
            Tile::Water => '~',
            Tile::ShallowWater => '~',
            Tile::Blood => '.',
            Tile::Gravel => ':',
            Tile::Moss => ',',
            Tile::Bone => ',',
            Tile::HunterPost => '!',
        }
    }
}

/// Una sala rectangular dentro de la mazmorra.
#[derive(Debug, Clone, Copy)]
pub struct Room {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Room {
    pub fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w, h }
    }

    pub fn center(&self) -> (i32, i32) {
        (self.x + self.w / 2, self.y + self.h / 2)
    }

    pub fn intersects(&self, other: &Room) -> bool {
        self.x <= other.x + other.w
            && self.x + self.w >= other.x
            && self.y <= other.y + other.h
            && self.y + self.h >= other.y
    }
}

/// El mapa de la mazmorra.
pub struct Map {
    pub width: i32,
    pub height: i32,
    pub tiles: Vec<Tile>,
    pub rooms: Vec<Room>,
    /// Lo que el jugador ha explorado (persiste entre turnos).
    pub explored: Vec<bool>,
    /// Lo que el jugador puede ver ahora mismo.
    pub visible: Vec<bool>,
    /// Cadáveres en el suelo: (x, y, glifo_original).
    pub corpses: Vec<(i32, i32, char)>,
}

impl Map {
    pub fn new(width: i32, height: i32) -> Self {
        let size = (width * height) as usize;
        Self {
            width,
            height,
            tiles: vec![Tile::Void; size],
            rooms: Vec::new(),
            explored: vec![false; size],
            visible: vec![false; size],
            corpses: Vec::new(),
        }
    }

    pub fn in_bounds(&self, x: i32, y: i32) -> bool {
        x >= 0 && x < self.width && y >= 0 && y < self.height
    }

    pub fn idx(&self, x: i32, y: i32) -> usize {
        (y * self.width + x) as usize
    }

    pub fn get(&self, x: i32, y: i32) -> Tile {
        if self.in_bounds(x, y) {
            self.tiles[self.idx(x, y)]
        } else {
            Tile::Void
        }
    }

    pub fn set(&mut self, x: i32, y: i32, tile: Tile) {
        if self.in_bounds(x, y) {
            let idx = self.idx(x, y);
            self.tiles[idx] = tile;
        }
    }

    pub fn is_walkable(&self, x: i32, y: i32) -> bool {
        self.in_bounds(x, y) && self.get(x, y).is_walkable()
    }

    pub fn is_transparent(&self, x: i32, y: i32) -> bool {
        self.in_bounds(x, y) && self.get(x, y).is_transparent()
    }

    pub fn is_visible(&self, x: i32, y: i32) -> bool {
        if self.in_bounds(x, y) {
            self.visible[self.idx(x, y)]
        } else {
            false
        }
    }

    pub fn is_explored(&self, x: i32, y: i32) -> bool {
        if self.in_bounds(x, y) {
            self.explored[self.idx(x, y)]
        } else {
            false
        }
    }

    /// Limpia la visibilidad actual (se recalcula cada turno).
    pub fn clear_visible(&mut self) {
        for v in &mut self.visible {
            *v = false;
        }
    }

    /// Marca una celda como visible y explorada.
    pub fn reveal(&mut self, x: i32, y: i32) {
        if self.in_bounds(x, y) {
            let idx = self.idx(x, y);
            self.visible[idx] = true;
            self.explored[idx] = true;
        }
    }
}
