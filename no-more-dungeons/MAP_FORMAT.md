# Formato de Mapas JSON — No More Dungeons

> **⚠️ Sistema actualmente desconectado.** El pipeline de mapas JSON/PNG descrito aquí
> (`src/game/map/procgen.rs`, `loader.rs`, `definition.rs`) no tiene ningún llamador
> en el juego real: cada piso se genera hoy con el generador BSP de `src/game/dungeon.rs`.
> Ver [`docs/MAP_AND_DUNGEON.md`](docs/MAP_AND_DUNGEON.md) para el detalle completo de
> ambos sistemas y qué haría falta para reconectar este, o para decidir eliminarlo.
> Este archivo se conserva como referencia del formato tal como quedó especificado,
> pero puede estar desactualizado respecto a `definition.rs`/`loader.rs`.

Este documento explica cómo funciona el sistema de mapas basado en archivos `.json` + imágenes `.png`.

---

## Estructura general

Cada mapa se compone de:
1. **Un archivo `.json`** — define la paleta de colores, las capas de imagen y las entidades.
2. **Una o más imágenes `.png` de tiles** — capas visuales que se componen de abajo hacia arriba.
3. **Una imagen `.png` de entidades** (opcional) — capa donde los píxeles de color representan entidades del juego.

Todos los archivos `.png` deben tener **las mismas dimensiones** entre sí. Cada píxel = 1 tile del mapa.

---

## Campos del JSON

### Raíz

| Campo          | Tipo              | Obligatorio | Descripción |
|----------------|-------------------|:-----------:|-------------|
| `name`         | `string`          | ✅ | Nombre legible del mapa. Se muestra en la UI. |
| `layers`       | `string[]`        | ✅ | Lista ordenada de PNGs de tiles (rutas relativas al JSON). Se componen de abajo hacia arriba: la última capa sobreescribe las anteriores en píxeles no transparentes. |
| `spawn_color`  | `string`          | ✅ | Color hexadecimal `"#RRGGBB"` que marca el punto de aparición del jugador. Ese píxel se convierte en suelo. |
| `default_color`| `string`          | ❌ | Color hex de la paleta que se usa como tile por defecto cuando un píxel no coincide con ninguna entrada. Si se omite, los colores desconocidos son `void` (vacío). |
| `palette`      | `object`          | ✅ | Mapea colores hex (`"#RRGGBB"`) a definiciones de tiles. Ver sección **Palette**. |
| `entity_layer` | `string`          | ❌ | Nombre del PNG de la capa de entidades (ruta relativa al JSON). |
| `entities`     | `object`          | ❌ | Mapea colores hex a definiciones de entidades. Ver sección **Entities**. |

---

### Palette — Definición de tiles

Cada entrada en `palette` es un color hex que apunta a un objeto `TileDef`:

```json
"#060608": {
  "kind": "wall",
  "glyph": "#",
  "fg": [80, 80, 95],
  "bg": [10, 10, 15],
  "style": "dim",
  "material": "stone",
  "solid": true,
  "opaque": true,
  "interaction": null
}
```

| Campo         | Tipo          | Default           | Descripción |
|---------------|---------------|-------------------|-------------|
| `kind`        | `string`      | —                 | **Obligatorio.** Categoría del tile. Valores posibles: `"wall"`, `"floor"`, `"door"`, `"water"`, `"grass"`, `"stairs_down"`, `"stairs_up"`, `"void"`. |
| `glyph`       | `string`      | —                 | **Obligatorio.** Carácter ASCII que se dibuja en la terminal (un solo carácter). |
| `fg`          | `[R, G, B]`   | `[170, 170, 170]` | Color de primer plano (texto). |
| `bg`          | `[R, G, B]`   | `[0, 0, 0]`       | Color de fondo. |
| `style`       | `string`      | `"none"`          | Estilo visual: `"none"`, `"bold"`, `"dim"`, `"reverse"`. |
| `material`    | `string`      | `null`            | Material físico (`"stone"`, `"wood"`, `"dirt"`, `"water"`, `"metal"`). Para efectos de sonido y texto de ambientación. |
| `solid`       | `bool`        | según `kind`      | Si bloquea movimiento. Si se omite, `"wall"` y `"void"` son sólidos por defecto. |
| `opaque`      | `bool`        | = `solid`         | Si bloquea línea de visión. Si se omite, hereda el valor de `solid`. |
| `interaction` | `object`      | `null`            | Interacción opcional. Ver **Interactions** abajo. |

#### Interactions (dentro de un tile)

```json
"interaction": {
  "type": "door",
  "id": "puerta_principal",
  "target": null,
  "text": null
}
```

| Campo    | Tipo     | Descripción |
|----------|----------|-------------|
| `type`   | `string` | Tipo de interacción: `"npc"`, `"container"`, `"door"`, `"stairs"`, `"sign"`, `"trigger"`. |
| `id`     | `string` | Identificador de la entidad referenciada (NPC, contenedor, trigger). |
| `target` | `string` | Destino (para escaleras, portales). |
| `text`   | `string` | Texto legible (para carteles, placas). |

---

### Entities — Definición de entidades

Cada entrada en `entities` mapea un color hex del `entity_layer` a una entidad del juego:

```json
"#B4202A": {
  "type": "enemy",
  "name": "Test Skeleton",
  "glyph": "s",
  "color": [180, 32, 42],
  "hp": 30,
  "damage": 5,
  "defense": 2
}
```

| Campo      | Tipo       | Default     | Descripción |
|------------|------------|-------------|-------------|
| `type`     | `string`   | —           | **Obligatorio.** Tipo de entidad: `"enemy"`, `"npc"`, `"chest"`. |
| `name`     | `string`   | `"Enemy"` / `"NPC"` | Nombre visible del enemigo o NPC. |
| `glyph`    | `string`   | `"?"`       | Carácter ASCII que representa la entidad en el mapa. |
| `color`    | `[R, G, B]`| `[170, 170, 170]` | Color del glyph. |
| `hp`       | `int`      | `30`        | **Solo `enemy`.** Puntos de vida. |
| `damage`   | `int`      | `5`         | **Solo `enemy`.** Daño base. |
| `defense`  | `int`      | `2`         | **Solo `enemy`.** Defensa. |
| `dialogue` | `string[]` | `[]`        | **Solo `npc`.** Líneas de diálogo en orden. |
| `loot`     | `string`   | `null`      | **Solo `chest`.** Preset de botín. Valor actual: `"test_weapons"` (las 9 armas de prueba). |

---

## Cómo funciona el proceso de carga

```
TestMap.json
    │
    ├── layers: ["TestMap-Strcucture.png"]
    │       │
    │       └── Cada píxel → busca color en `palette`
    │               ├── encontrado → crea Tile con kind/glyph/fg/bg/style/material
    │               ├── es spawn_color → marca posición de spawn + crea tile de suelo
    │               └── no encontrado → default_color o void
    │
    └── entity_layer: "TestMap-Interactive.png"
            │
            └── Cada píxel → busca color en `entities`
                    ├── es spawn_color → registra punto de aparición
                    ├── encontrado → crea Entity (enemy/npc/chest)
                    └── no encontrado → se ignora (ej: #000000 negro = vacío)
```

### Capas de tiles (layers)

- Se cargan en orden de la lista.
- Se componen de **abajo hacia arriba**: la primera capa es la base, cada capa posterior sobreescribe los píxeles donde su alpha > 127.
- Puedes usar transparencia (alpha < 128) para dejar "agujeros" en capas superiores.

### Capa de entidades (entity_layer)

- Se procesa **después** de los tiles.
- Solo busca colores en el mapa `entities` del JSON.
- El color `#000000` (negro) se ignora porque no aparece en `entities`.
- Cada píxel que coincide con un color de entidad crea una instancia en esa posición (x, y).
- **Un mismo color puede tener múltiples píxeles** → se crean múltiples entidades (ejemplo: 4 píxeles `#B4202A` = 4 esqueletos).

---

## Ejemplo completo (TestMap.json actual)

```
Mapa: 80×80 píxeles

Capa de estructura (TestMap-Strcucture.png):
  #060608 (casi negro)   → Muro de piedra   '#' dim
  #B9BFFB (azul claro)   → Suelo de piedra  '.'
  #8E5252 (marrón rojizo) → Puerta de madera '+'

Capa interactiva (TestMap-Interactive.png):
  #FFFC40 (amarillo)      → Spawn del jugador   @ (46, 56)
  #B4202A (rojo oscuro)   → Test Skeleton × 4   s (18,46) (21,46) (24,46) (27,46)
  #249FDE (azul)           → NPC Tauren          T (23, 55)
  #5B3138 (marrón oscuro) → Cofre con 9 armas   $ (23, 52)
  #000000 (negro)          → Ignorado
```

---

## Crear un mapa nuevo

1. Crea tus PNGs (mismas dimensiones, un píxel = un tile).
2. Crea un `.json` en la misma carpeta con la paleta de colores.
3. Asegúrate de que `spawn_color` coincide con un píxel en alguna capa o en el `entity_layer`.
4. Coloca el JSON en `src/engine/maps/`.
5. Referencia la ruta desde el código en `main.rs`.
