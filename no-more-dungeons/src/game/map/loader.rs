use std::path::Path;

use super::definition::{EntityDef, MapDefinition, TileDef};
use super::tile::{GameMap, Tile, TileKind};
use crate::engine::Color;
use crate::game::entity::Entity;
use crate::game::i18n::t;
use crate::game::item;

/// Load a map from a JSON definition file and its associated PNG layers.
///
/// Returns the `GameMap` plus a list of `Entity` objects spawned from
/// the entity layer (if present in the definition).
pub fn load_map(json_path: &Path) -> Result<(GameMap, Vec<Entity>), String> {
    let json_str = std::fs::read_to_string(json_path)
        .map_err(|e| format!("Failed to read '{}': {e}", json_path.display()))?;

    let def = MapDefinition::from_json(&json_str)?;

    if def.layers.is_empty() {
        return Err("Map definition has no layers".into());
    }

    let base_dir = json_path.parent().unwrap_or(Path::new("."));

    // Load all layer images and verify they share the same dimensions.
    let mut layers = Vec::with_capacity(def.layers.len());
    let mut map_w = 0u32;
    let mut map_h = 0u32;

    for (i, layer_name) in def.layers.iter().enumerate() {
        let layer_path = base_dir.join(layer_name);
        let img = image::open(&layer_path)
            .map_err(|e| format!("Failed to load layer '{}': {e}", layer_path.display()))?;
        let rgba = img.to_rgba8();

        if i == 0 {
            map_w = rgba.width();
            map_h = rgba.height();
        } else if rgba.width() != map_w || rgba.height() != map_h {
            return Err(format!(
                "Layer '{}' size ({}x{}) differs from base layer ({}x{})",
                layer_name,
                rgba.width(),
                rgba.height(),
                map_w,
                map_h,
            ));
        }

        layers.push(rgba);
    }

    let spawn_rgb = parse_hex_color(&def.spawn_color)
        .ok_or_else(|| format!("Invalid spawn_color: {}", def.spawn_color))?;

    let default_def = def.default_color.as_ref().and_then(|c| {
        let key = normalize_hex(c);
        def.palette.get(&key)
    });

    let mut map = GameMap::new(map_w, map_h);
    map.name = def.name.clone();

    // Composite layers bottom-up.
    for y in 0..map_h {
        for x in 0..map_w {
            // Start with the topmost opaque pixel.
            let mut final_rgb: Option<(u8, u8, u8)> = None;

            for layer in layers.iter().rev() {
                let px = layer.get_pixel(x, y);
                let [r, g, b, a] = px.0;
                if a > 127 {
                    final_rgb = Some((r, g, b));
                    break;
                }
            }

            let Some((r, g, b)) = final_rgb else {
                // All layers are transparent here → void.
                map.set(x, y, Tile::void());
                continue;
            };

            // Check for spawn.
            if (r, g, b) == spawn_rgb {
                map.spawn = Some((x, y));
                map.set(x, y, Tile::floor());
                continue;
            }

            // Look up in palette.
            let hex = format!("#{:02X}{:02X}{:02X}", r, g, b);
            let tile = if let Some(td) = def.palette.get(&hex) {
                tile_from_def(td)
            } else if let Some(td) = default_def {
                tile_from_def(td)
            } else {
                Tile::void()
            };

            map.set(x, y, tile);
        }
    }

    // ── Entity layer ──
    let mut entities = Vec::new();
    if let Some(ref entity_layer_name) = def.entity_layer {
        let entity_path = base_dir.join(entity_layer_name);
        let ent_img = image::open(&entity_path)
            .map_err(|e| format!("Failed to load entity layer '{}': {e}", entity_path.display()))?;
        let ent_rgba = ent_img.to_rgba8();

        if ent_rgba.width() != map_w || ent_rgba.height() != map_h {
            return Err(format!(
                "Entity layer '{}' size ({}x{}) differs from base ({}x{})",
                entity_layer_name, ent_rgba.width(), ent_rgba.height(), map_w, map_h,
            ));
        }

        for y in 0..map_h {
            for x in 0..map_w {
                let [r, g, b, a] = ent_rgba.get_pixel(x, y).0;
                if a < 128 { continue; }
                let hex = format!("#{:02X}{:02X}{:02X}", r, g, b);

                // Check for spawn (already handled for tiles, record position).
                if (r, g, b) == spawn_rgb {
                    map.spawn = Some((x, y));
                    continue;
                }

                if let Some(edef) = def.entities.get(&hex) {
                    let entity = entity_from_def(edef, x as i32, y as i32);
                    entities.push(entity);
                }
            }
        }
    }

    Ok((map, entities))
}

/// Build a `Tile` from a JSON `TileDef`.
fn tile_from_def(td: &TileDef) -> Tile {
    let kind = TileKind::from_str(&td.kind);
    let fg = Color::Rgb(td.fg[0], td.fg[1], td.fg[2]);
    let bg = Color::Rgb(td.bg[0], td.bg[1], td.bg[2]);
    let style = td.style_bits();

    Tile {
        kind,
        glyph: crate::engine::Glyph::styled(td.glyph_char(), fg, bg, style),
        material: td.material.clone(),
        solid: td.solid,
        opaque: td.opaque,
        interaction: td.interaction.clone(),
    }
}

/// Build an `Entity` from a JSON `EntityDef` at the given position.
fn entity_from_def(ed: &EntityDef, x: i32, y: i32) -> Entity {
    let color = Color::Rgb(ed.color[0], ed.color[1], ed.color[2]);
    let glyph = ed.glyph.chars().next().unwrap_or('?');

    match ed.entity_type.as_str() {
        "enemy" => Entity::enemy(
            x, y,
            &ed.name.clone().unwrap_or_else(|| t("Enemy")),
            glyph, color,
            ed.hp.unwrap_or(30),
            ed.damage.unwrap_or(5),
            ed.defense.unwrap_or(2),
        ),
        "npc" => Entity::npc(
            x, y,
            &ed.name.clone().unwrap_or_else(|| t("NPC")),
            glyph, color,
            ed.dialogue.clone(),
        ),
        "chest" => {
            let items = match ed.loot.as_deref() {
                Some("test_weapons") => item::chest_weapons(),
                _ => Vec::new(),
            };
            Entity::chest(x, y, items)
        }
        _ => Entity::npc(x, y, &t("Unknown"), glyph, color, vec![t("...")]),
    }
}

/// Parse `"#RRGGBB"` into `(R, G, B)`.
fn parse_hex_color(s: &str) -> Option<(u8, u8, u8)> {
    let s = s.strip_prefix('#')?;
    if s.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&s[0..2], 16).ok()?;
    let g = u8::from_str_radix(&s[2..4], 16).ok()?;
    let b = u8::from_str_radix(&s[4..6], 16).ok()?;
    Some((r, g, b))
}

/// Normalize a hex color string to uppercase `#RRGGBB`.
fn normalize_hex(s: &str) -> String {
    let s = s.strip_prefix('#').unwrap_or(s);
    format!("#{}", s.to_ascii_uppercase())
}

/// Scan a directory for `.json` map definitions, returning their paths.
pub fn find_map_definitions(dir: &Path) -> Vec<std::path::PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut paths: Vec<_> = entries
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            if p.extension().and_then(|x| x.to_str()) == Some("json") {
                Some(p)
            } else {
                None
            }
        })
        .collect();
    paths.sort();
    paths
}
