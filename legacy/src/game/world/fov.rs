use crate::game::world::map::Map;

/// Calcula el campo de visión usando shadowcasting recursivo.
/// Marca las celdas visibles en el mapa.
pub fn compute_fov(map: &mut Map, origin_x: i32, origin_y: i32, radius: i32) {
    map.clear_visible();

    // El origen siempre es visible.
    map.reveal(origin_x, origin_y);

    // Calcular para los 8 octantes.
    for octant in 0..8 {
        cast_light(map, origin_x, origin_y, radius, 1, 1.0, 0.0, octant);
    }
}

/// Transforma coordenadas (fila, col) de un octante a coordenadas (dx, dy) absolutas.
fn transform_octant(octant: u8, row: i32, col: i32) -> (i32, i32) {
    match octant {
        0 => (col, -row),
        1 => (row, -col),
        2 => (row, col),
        3 => (col, row),
        4 => (-col, row),
        5 => (-row, col),
        6 => (-row, -col),
        7 => (-col, -row),
        _ => unreachable!(),
    }
}

/// Shadowcasting recursivo para un octante.
fn cast_light(
    map: &mut Map,
    ox: i32,
    oy: i32,
    radius: i32,
    start_row: i32,
    mut start_slope: f64,
    end_slope: f64,
    octant: u8,
) {
    if start_slope < end_slope {
        return;
    }

    let radius_sq = (radius * radius) as f64;

    for row in start_row..=radius {
        let mut dx = -row - 1;
        let dy = -row;
        let mut blocked = false;
        let mut new_start_slope = start_slope;

        while dx <= 0 {
            dx += 1;

            // Mapear a coordenadas reales.
            let (map_dx, map_dy) = transform_octant(octant, dx, dy);
            let mx = ox + map_dx;
            let my = oy + map_dy;

            // Pendientes de esta celda.
            let l_slope = (dx as f64 - 0.5) / (dy as f64 + 0.5);
            let r_slope = (dx as f64 + 0.5) / (dy as f64 - 0.5);

            if start_slope < r_slope {
                continue;
            }
            if end_slope > l_slope {
                break;
            }

            // ¿Está dentro del radio?
            let dist_sq = (dx * dx + dy * dy) as f64;
            if dist_sq <= radius_sq {
                map.reveal(mx, my);
            }

            if blocked {
                // Estábamos en una pared, buscando salir.
                if !map.is_transparent(mx, my) {
                    new_start_slope = r_slope;
                    continue;
                } else {
                    blocked = false;
                    start_slope = new_start_slope;
                }
            } else if !map.is_transparent(mx, my) && row < radius {
                // Empezamos a estar bloqueados.
                blocked = true;
                cast_light(map, ox, oy, radius, row + 1, start_slope, l_slope, octant);
                new_start_slope = r_slope;
            }
        }

        if blocked {
            break;
        }
    }
}
