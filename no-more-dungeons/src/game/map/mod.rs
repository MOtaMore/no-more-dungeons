pub mod definition;
#[cfg(not(target_arch = "wasm32"))]
pub mod loader;
pub mod procgen;
pub mod tile;

pub use definition::{EntityDef, Interaction, MapDefinition};
#[cfg(not(target_arch = "wasm32"))]
pub use loader::{find_map_definitions, load_map};
pub use procgen::generate_procedural;
pub use tile::{GameMap, Tile, TileKind};
