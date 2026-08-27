# No More Dungeons — Súper Documento (Estado Actual v0.4.3)

> Documento de referencia exhaustivo escrito a partir de una revisión completa
> del código fuente y de la documentación técnica interna del proyecto
> (`docs/*.md`, en inglés), a fecha **27 de agosto de 2026**. Cubre arquitectura,
> mecánicas de juego, sistemas de soporte (i18n, paquetes de texturas, audio,
> guardado) y el estado de deuda técnica conocida. Está pensado como un mapa
> completo del proyecto: qué existe, cómo funciona y qué cosas hay que saber
> antes de tocarlo.

**Versión analizada:** `0.4.3` (`Cargo.toml`).

---

## Índice

1. [Resumen ejecutivo](#1-resumen-ejecutivo)
2. [Arquitectura general](#2-arquitectura-general)
3. [Compilación y distribución](#3-compilación-y-distribución)
4. [Bucle principal y orquestación](#4-bucle-principal-y-orquestación)
5. [Motor gráfico (rendering)](#5-motor-gráfico-rendering)
6. [Sistema de audio](#6-sistema-de-audio)
7. [Controles (teclado y mando, v0.4.2)](#7-controles-teclado-y-mando-v042)
8. [Sistema de traducción (i18n)](#8-sistema-de-traducción-i18n)
9. [Paquetes de texturas](#9-paquetes-de-texturas)
10. [Creación de personaje](#10-creación-de-personaje)
11. [Generación de mazmorras](#11-generación-de-mazmorras)
12. [Sistema de combate](#12-sistema-de-combate)
13. [Inteligencia artificial de enemigos](#13-inteligencia-artificial-de-enemigos)
14. [Objetos y equipamiento](#14-objetos-y-equipamiento)
15. [Bestiario y NPCs](#15-bestiario-y-npcs)
16. [Estado del juego y guardado](#16-estado-del-juego-y-guardado)
17. [Menús, HUD y overlays](#17-menús-hud-y-overlays)
18. [Animaciones y Discord Rich Presence](#18-animaciones-y-discord-rich-presence)
19. [Deuda técnica y problemas conocidos](#19-deuda-técnica-y-problemas-conocidos)
20. [Resumen de archivos clave](#20-resumen-de-archivos-clave)

---

## 1. Resumen ejecutivo

*No More Dungeons* es un **roguelike por turnos** renderizado como una
cuadrícula de caracteres ("terminal" de software, no una terminal real del
sistema operativo) que se pinta a un framebuffer de píxeles. Todo el juego —
mapa, HUD, menús, animaciones — se dibuja sobre esa cuadrícula.

Puntos centrales del proyecto tal como está hoy:

- **Un único código fuente para dos plataformas**: escritorio nativo (Windows/
  Linux/macOS vía `winit` + `softbuffer`) y navegador web (WebAssembly vía
  `wasm-bindgen` + `<canvas>`). El ~95% de la lógica de juego es literalmente
  el mismo código en ambas plataformas; solo la capa de ventana/entrada/audio
  se bifurca.
- **Progresión**: el jugador crea un personaje (Clase → Subclase → Talento),
  desciende por 24 pisos organizados en 3 zonas temáticas con jefe al final de
  cada una, combate por turnos, pierde todo al morir (permadeath real: las
  partidas guardadas se borran en el instante de la muerte, no al confirmar).
- **Sin punto de guardado con versión de esquema**: los saves son JSON sin
  campo de versión; la compatibilidad hacia atrás depende enteramente de que
  cada campo nuevo lleve `#[serde(default)]`. Ver [§19](#19-deuda-técnica-y-problemas-conocidos).
- **Dos sistemas de mapas coexisten en el código, pero solo uno está vivo**:
  el generador BSP-lite de `dungeon.rs` es el que efectivamente construye cada
  piso; un segundo *pipeline* de mapas dibujados a mano (PNG + JSON) existe,
  compila, pero no lo llama nadie. Ver [§11](#11-generación-de-mazmorras).
- **Añadidos recientes de esta serie de sesiones** (no documentados en los
  docs técnicos en inglés preexistentes, por lo que este documento es la
  primera referencia completa de ellos):
  - Sistema de **traducción/i18n** (Inglés/Español/Portugués) — [§8](#8-sistema-de-traducción-i18n).
  - Sistema de **paquetes de texturas** para reemplazar el ASCII por gráficos
    reales (solo escritorio) — [§9](#9-paquetes-de-texturas).
  - Un **rediseño completo de controles** (v0.4.2) que unifica el ataque en
    una sola tecla, quita casi todos los `Ctrl+`, y añade paneles con `Tab` —
    [§7](#7-controles-teclado-y-mando-v042).
  - Una pantalla de **"Visión" (`V`)**: lista los enemigos actualmente en el
    campo de visión del jugador.

---

## 2. Arquitectura general

### 2.1 Forma del crate

`Cargo.toml` declara el crate como `cdylib` (necesario para compilar a
`wasm32-unknown-unknown` y ser cargado por el navegador) y `rlib` a la vez.
`edition = "2024"`. No hay workspace: es un único paquete.

El punto de bifurcación de plataforma es `src/lib.rs`:

```rust
pub mod app;
pub mod engine;
pub mod game;
pub mod input;

#[cfg(target_arch = "wasm32")]
pub mod web;
```

`web.rs` solo existe compilado en el target wasm32. `src/main.rs` (el binario
nativo) simplemente llama a `no_more_dungeons::app::run_native()`.

### 2.2 Las tres capas

1. **`crate::engine`** — abstracción de plataforma pura: ventana/canvas,
   renderer de píxeles, cuadrícula de caracteres (`Terminal`), motor de audio,
   colores, tipografía bitmap. No sabe nada de reglas de juego.
2. **`crate::game`** — todas las reglas: estado (`GameState`), combate, IA,
   generación de mazmorras, inventario, creación de personaje, menús, guardado,
   i18n, paquetes de texturas, presencia de Discord.
3. **`app.rs` / `web.rs`** — la capa de "pegamento" (orquestación): posee la
   ventana, controla el bucle de fotogramas, despacha teclas hacia mutaciones
   de `GameState`, dibuja el frame. Es la capa donde vive la diferencia
   nativo/web, pero la inmensa mayoría de las funciones aquí (`render_frame`,
   `handle_game_key`, `render_present`, `handle_resize`, `tick_projectile`...)
   **no están condicionadas por plataforma**: se definen una sola vez en
   `app.rs` y `web.rs` simplemente las importa y las llama.

### 2.3 Flujo de un turno (de punta a punta)

1. El jugador presiona una tecla → `handle_game_key` la interpreta según el
   `GameMode` activo (una única función de ~650 líneas, un `match` gigante).
2. Si la acción "gasta turno" (moverse, atacar, esperar, leer un pergamino,
   etc.), `gs.turn` se incrementa.
3. Un patrón repetido en todo el archivo compara `gs.turn` antes/después
   (`old_turn` vs `gs.turn`) y, si avanzó, dispara `enemy_turn(...)` — la IA
   de todos los enemigos actúa una vez — y revisa si el jugador murió.
4. Se recalcula el campo de visión (FOV, *shadowcasting* recursivo) y se
   recentra la cámara (`Viewport`) sobre el jugador.
5. Se redibuja el frame completo desde cero (no hay *dirty rectangles*: cada
   frame se pinta entero) y se presenta en pantalla.

### 2.4 El hecho estructural más importante a tener en cuenta

> **Actualización 2026-08-27:** esta sección originalmente advertía sobre un
> segundo generador de mazmorras "dormido" (código muerto, sin llamador
> alguno) que coexistía con el vivo. Ese *pipeline* completo —
> `game/map/{procgen,loader,definition}.rs` y el `MAP_FORMAT.md` de la raíz
> que lo documentaba — **fue eliminado** en esta misma revisión. Ver
> [§11](#11-generación-de-mazmorras) y el punto correspondiente en
> [§19](#19-deuda-técnica-y-problemas-conocidos).

- **No hay número de versión en los saves.** Cualquier cambio en un `enum`
  serializado (`MonsterKind`, `WeaponKind`, `Material`, `Talent`, etc.) puede
  romper partidas guardadas existentes sin ningún aviso ni ruta de migración.
  Ya ocurrió una vez con la eliminación de `Class::Custom`.

---

## 3. Compilación y distribución

### 3.1 Escritorio (nativo)

```bash
cargo build --release
```

Dependencias nativas (`winit`, `softbuffer`, `image`, `rodio`,
`discord-rich-presence`, `gilrs` — este último para el soporte de mando,
ver [§7.7](#77-soporte-de-mando-gamepad)) solo se compilan para targets que
no son `wasm32`. En Windows, `build.rs` incrusta un icono
(`src/nomoredungeons.ico`) vía `winresource`.

**En Linux**, compilar requiere además `pkg-config` y las cabeceras de
desarrollo de `libudev` instaladas de antemano (paquete `libudev-dev` en
Debian/Ubuntu) — es lo que usa `gilrs` para leer mandos vía evdev. Solo hace
falta al **compilar**; el binario ya compilado no necesita nada extra para
funcionar, ya que `udev` viene con cualquier escritorio Linux normal
(SteamOS incluido).

```bash
cargo check --lib
```
es la forma más rápida de detectar errores de tipos sin generar el binario
completo.

### 3.2 Web (WASM)

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.127   # debe coincidir con Cargo.lock

cargo build --release --target wasm32-unknown-unknown --lib
wasm-bindgen target/wasm32-unknown-unknown/release/no_more_dungeons.wasm \
  --out-dir web --target web --no-typescript
```

Esto genera `web/no_more_dungeons.js` + `web/no_more_dungeons_bg.wasm`, que
`web/index.html` importa directamente como módulo ES — sin *bundler*. Hay que
servir el directorio `web/` por HTTP (los navegadores no cargan módulos ES ni
`.wasm` desde `file://`); la página muestra un overlay de "Click to start"
porque el primer clic también es lo que desbloquea el `AudioContext`
(política de autoplay del navegador).

**Importante**: hay que verificar ambos targets tras tocar código específico
de plataforma — un `cargo check --lib` nativo no compila `web.rs` en absoluto,
y viceversa con `--target wasm32-unknown-unknown`.

### 3.3 Assets

No hay archivos de assets externos en tiempo de ejecución (ni *sprite sheets*
por defecto, ni mapas cargados desde disco): la tipografía bitmap está
compilada dentro del binario (crate `font8x8`) y todo el contenido visual
(salvo un *pack* de texturas opcional) se genera proceduralmente o se dibuja
con caracteres.

### 3.4 SmartScreen / Defender en Windows

El `.exe` no está firmado, por lo que Windows lo marca como "publicador
desconocido". La única solución real es firmar el binario (p. ej. Azure
Artifact Signing, ~10 USD/mes, sin token de hardware) — está documentado en
detalle en `docs/BUILD_AND_RUN.md`. No afecta al build web.

---

## 4. Bucle principal y orquestación

### 4.1 Nativo (`app.rs`)

```
run_native()
  └─ run_splash()                 (una vez, animación de ~4.6s o hasta pulsar tecla)
  └─ while window.is_running():
        run_menu()  ──Play────────► run_chargen() ──personaje──► run_game(loaded=None)
                    ──LoadGame(n)──► save::load_game(n) ────────► run_game(loaded=Some((n, save)))
                    ──Quit─────────► sale del bucle
```

`run_game` es el bucle de juego real. En cada iteración:

- Si hay una animación en curso (`gs.animations.is_playing()`) o un proyectil
  en vuelo (`gs.projectile.animating`), **la entrada de teclado se ignora por
  completo** y solo se avanza/renderiza la animación. Así se garantiza que el
  *banner* de cambio de zona o el temblor de pantalla por muerte se reproduzcan
  enteros antes de aceptar más input.
- En juego normal: sondea eventos (hasta 50 ms), despacha teclas vía
  `handle_game_key`, recalcula FOV y cámara, y llama a `render_frame`.

### 4.2 Web (`web.rs`)

No hay bucle bloqueante posible en JavaScript, así que `web.rs` envuelve el
mismo estado en una estructura persistente `App { window, terminal, renderer,
config, audio, discord, phase }` y un enum `Phase { Menu, Chargen, Game{..} }`
que reemplaza la pila de llamadas nativa. `requestAnimationFrame` llama a
`App::tick()` una vez por fotograma del navegador (~60 Hz), que internamente
llama a `tick_menu` / `tick_chargen` / `tick_game` según la fase activa.

**Toda la lógica de juego real (`render_frame`, `handle_game_key`,
`handle_resize`, `tick_projectile`...) es código compartido** importado desde
`app.rs` — `web.rs` en sí mismo no contiene ninguna regla de juego, solo el
"pegamento" de plataforma.

### 4.3 Diferencias nativo vs. web (resumen)

| Aspecto | Nativo | Web |
|---|---|---|
| Pantalla de splash | Sí, una vez | No existe |
| Redimensionar ventana | Sí, en vivo (`Event::Resize`) | El canvas es de tamaño fijo; escala por CSS. Redimensionar el navegador **no** dispara ningún recálculo de la cuadrícula |
| Discord Rich Presence | Real (IPC local) | *Stub* vacío, no hace nada |
| Guardado | Archivos JSON en disco | `localStorage` del navegador |
| Semilla del RNG al empezar partida | `SystemTime::now()` | `js_sys::Math::random()` |
| Paquetes de texturas | Soportados | **No soportados** (sin sistema de archivos en el navegador) |
| Ritmo de fotogramas | `poll_events` con timeout de 30–50 ms | Gobernado por `requestAnimationFrame` (~60 Hz) |

### 4.4 `handle_game_key`: el despachador central

Es la función más grande del proyecto (~650 líneas, `src/app.rs`), un único
`match gs.mode { ... }` con 15 variantes de `GameMode`, cada una con su propio
`match` anidado sobre la tecla presionada. Es el punto de entrada para
**absolutamente todo** lo que ocurre al presionar una tecla durante la
partida — no hay ninguna otra tabla de *routing* de teclas para esta fase.

---

## 5. Motor gráfico (rendering)

### 5.1 El modelo de "terminal"

Todo se dibuja sobre `Terminal` (`src/engine/terminal.rs`): una cuadrícula
plana de `Glyph { ch, fg, bg, style }` (carácter + color de frente + color de
fondo + estilo negrita/tenue/invertido). No hay motor de layout, ni árbol de
widgets retenido, ni *diffing* — cada función de dibujo (`print`, `fill`,
`draw_box`, `blit`...) escribe directamente sobre esta cuadrícula, y cada
frame se redibuja entero desde cero.

### 5.2 De la cuadrícula a los píxeles (`Renderer`)

`Renderer::render(terminal)` convierte esa cuadrícula en un `Vec<u32>` de
píxeles empaquetados (`0xRRGGBB`), usando o bien la tipografía bitmap de
9×12 px (`font.rs`, sin archivo de fuente externo, todo incrustado en el
binario) o bien un **sprite de un paquete de texturas** si hay uno activo
(ver [§9](#9-paquetes-de-texturas)). El tamaño de cada celda es dinámico
(`src/engine/metrics.rs`, añadido junto con el sistema de texturas) — antes
era un tamaño de fuente fijo, ahora depende del paquete cargado.

Después opcionalmente se aplica un **postprocesado estilo CRT**
(`apply_crt`): escaneado (*scanlines*), viñeta, distorsión de barril y
aberración cromática, controlado desde Ajustes → Gráficos.

### 5.3 `Viewport` (cámara)

Traduce coordenadas de mundo (mapa) a coordenadas de pantalla, recentrando
sobre el jugador cada turno con recorte a los bordes del mapa
(`center_on_clamped`).

### 5.4 Ventana / Canvas

`Window` tiene dos implementaciones con la misma API pública
(`window.rs` nativo vía `winit`+`softbuffer`; `web_window.rs` vía
`<canvas>`+`CanvasRenderingContext2d`). La divergencia más notable: el
navegador **nunca** emite eventos de *resize* (el canvas tiene tamaño fijo y
se escala por CSS), mientras que en escritorio la ventana sí se puede
redimensionar en vivo y la cuadrícula de juego se recalcula en consecuencia.

---

## 6. Sistema de audio

Toda la música y los efectos de sonido se **sintetizan proceduralmente en
tiempo real** (osciladores, envolventes ADSR, un *reverb* simple, un filtro
paso-bajo) — no hay ni un solo archivo de audio cargado desde disco. La lógica
de composición (`audio/music.rs`, `audio/synth.rs`) es 100% compartida entre
plataformas; solo cambia cómo llegan las muestras a los parlantes:

- **Nativo**: `rodio`, streaming en vivo desde un hilo dedicado.
- **Web**: Web Audio API, pre-renderiza el *loop* completo a un
  `AudioBuffer` y lo reproduce con `loop = true`.

Cada zona (Alcantarilla Real, Minas Pútridas, Necrópolis) tiene su propio tema
musical paramétrico, y cada tipo de monstruo tiene un efecto de sonido propio
generado a partir de su ID. El audio es opcional y **degrada con elegancia**:
si no hay dispositivo de salida (nativo) o el `AudioContext` no arranca (web),
el juego sigue funcionando en completo silencio sin errores.

---

## 7. Controles (teclado y mando, v0.4.2)

Este es el esquema de controles **actual**, resultado del rediseño hecho en
esta serie de sesiones (reemplaza por completo al esquema anterior, que
dependía de múltiples combinaciones `Ctrl+`). El principio de diseño fue:
una sola tecla de acción principal que decide su comportamiento según el
contexto, en vez de que el jugador tenga que recordar qué tecla corresponde a
qué arma o pantalla. Desde el 2026-08-27 el mismo esquema es jugable también
con **mando** (control/gamepad) — ver [§7.7](#77-soporte-de-mando-gamepad).

### 7.1 Modo Normal (explorando/en el mapa)

| Tecla | Mando | Acción |
|---|---|---|
| `W`/`↑`, `A`/`←`, `S`/`↓`, `D`/`→` | Cruceta / cualquiera de los dos Joysticks | Moverse (o atacar por choque si hay un enemigo en esa celda) |
| `.` / `Espacio` | — | Esperar un turno |
| `F` | **A** (botón Sur) | **Atacar** — decide automáticamente cuerpo a cuerpo o a distancia según el arma equipada (antes eran dos teclas separadas) |
| `Q` | **LB** (gatillo superior izquierdo) | Ataque especial de la subclase/arma equipada (barrido del Bárbaro, ataque en línea del Caballero, triple golpe del Asesino, doble disparo del Cazador, recarga de ballesta, sobrecarga de varita, invocación del Brujo...) |
| `E` | **X** (botón Oeste) | **Interactuar** — hablar con un NPC, abrir un cofre, entrar a una tienda, o bajar la escalera si el jugador ya está parado sobre ella (unifica lo que antes eran acciones separadas) |
| `>` | — | Bajar la escalera (forma clásica, sigue funcionando igual que `E` sobre la escalera) |
| `I` | **RB** (gatillo superior derecho) | Abrir el Inventario |
| `C` | **RT** (gatillo inferior derecho) | Abrir la Hoja de Personaje (antes `Ctrl+I`) |
| `V` | **Select/Back** (botón especial izquierdo) | Abrir la lista de **Enemigos en Visión** (nueva pantalla de esta serie de sesiones) |
| `G` | **Start** (botón especial derecho) | Abrir la Guía de Controles (antes `Ctrl+G`) |
| `Re Pág` / `Av Pág` | — | Desplazar el registro de mensajes hacia arriba/abajo (antes era un texto anunciado pero no implementado) |
| `Ctrl+S` | — | Guardar partida (el **único** atajo con modificador que sobrevivió al rediseño) |
| `F1` | — | Alternar el filtro CRT |
| `Esc` | **B** (botón Este) | Abrir el diálogo de confirmación de salida |

### 7.2 Apuntado (`F` con arma a distancia/mágica)

`WASD`/flechas mueven el cursor de puntería, `Tab` cicla entre objetivos
válidos en rango, `Enter` dispara, `Esc`/`F` cancela. En mando: Cruceta/
Joysticks para apuntar, `LT` para ciclar objetivo, `Y` para disparar, `B`/`A`
para cancelar.

### 7.3 Cuadrícula de ataque cuerpo a cuerpo (`F` con arma cuerpo a cuerpo, o `Q` para especiales dirigidos)

`WASD`/flechas mueven el cursor dentro del rango de alcance (1 celda normal,
2 para lanzas), `Enter` ejecuta el golpe, `Esc` cancela. En mando: Cruceta/
Joysticks para el cursor, `Y` para golpear, `B` para cancelar.

### 7.4 Inventario (`I`)

| Tecla | Mando | Acción |
|---|---|---|
| `W`/`S` | Cruceta / Joysticks | Mover el cursor — **fluye** entre el panel de Equipado y el de Mochila sin detenerse en los bordes (llegar al final de uno pasa automáticamente al otro) |
| `Tab` | `LT` | Saltar directamente entre panel Equipado ⇄ Mochila |
| `Enter` | `Y` | Contextual: en Mochila, equipa el arma/armadura seleccionada o usa el consumible; en Equipado, desequipa el ítem seleccionado |
| `X` | — | Soltar el ítem seleccionado |
| `Esc` / `I` | `B` | Cerrar |

### 7.5 Cofres y tiendas

`Tab` cambia entre las dos sub-pantallas (Sacar ⇄ Guardar en cofres; pestañas
de la tienda según el NPC), reemplazando lo que antes era `D`. `Enter`
confirma la acción sobre el ítem/fila seleccionada. En mando: `LT` para
cambiar de sub-pantalla, `Y` para confirmar — igual que en el inventario.

### 7.6 Cambios respecto al esquema anterior

- Se eliminaron **todos** los atajos `Ctrl+` salvo `Ctrl+S` (guardar):
  `Ctrl+I` → `C`, `Ctrl+G` → `G`, `Ctrl+V`/`Ctrl+E` (variantes previas de
  apuntado/cuadrícula) → unificados bajo `F`.
- `D` dejó de significar "cambiar de sub-pantalla" en cofres/tiendas —
  ahora es `Tab`, consistente con el inventario.
- `Re Pág`/`Av Pág` para el registro de mensajes, que se anunciaba en la
  guía de controles pero no estaba implementado, ahora funciona de verdad.
- El sistema `KeyMap`/`Action` de `src/input/keymap.rs` (pensado para
  controles reconfigurables) **sigue sin usarse** — todo el despacho de
  teclas de `handle_game_key` sigue haciendo `match` directo sobre `Key` y
  las banderas `ctrl`/`shift`, no a través de esa capa. No hay controles
  reconfigurables por el jugador en esta versión (ni por teclado ni por
  mando).

### 7.7 Soporte de mando (gamepad)

Añadido el 2026-08-27. El mando **no es un sistema de entrada aparte**: cada
botón/dirección se traduce a la misma tecla que ya usa el teclado (por
ejemplo, el botón `A` genera exactamente el mismo evento que pulsar `F`), así
que **todas** las pantallas del juego —menú, creación de personaje,
inventario, cofres, tiendas, diálogos, pantallas de confirmación, todo—
funcionan con mando automáticamente, sin haber tenido que tocar la lógica de
cada pantalla una por una.

- **Librería**: [`gilrs`](https://crates.io/crates/gilrs) `0.11`, agregada
  como dependencia tanto para escritorio como para la build web. En
  escritorio usa XInput/RawInput (Windows), evdev+udev (Linux/BSD) o IOKit
  (macOS); en la build web usa la Gamepad API del navegador
  (`navigator.getGamepads()`) — sin necesidad de ningún *feature flag* extra
  de Cargo en ninguno de los dos casos.
- **Mando genérico, no un modelo específico**: se asume únicamente 4 botones
  de acción, 2 gatillos superiores (*bumpers*), 2 gatillos inferiores
  (*triggers*), los 2 botones especiales pequeños que trae cualquier mando
  genérico, la cruceta, y ambos Joysticks — exactamente lo que pidió esta
  tarea, y exactamente lo que reporta el mando integrado de la Steam Deck (o
  cualquier mando Xbox/PlayStation/Switch Pro/genérico USB o Bluetooth).
  `gilrs` normaliza los botones de acción por **posición física**, no por la
  etiqueta impresa — así que "Sur" es el mismo botón físico sea que el mando
  lo marque como `A` (Xbox/Steam Deck), `✕` (PlayStation) o `B` (estilo
  Switch); una sola tabla de mapeo cubre todas las marcas.
- **Movimiento con repetición automática**: mantener presionada la cruceta o
  un Joystick repite el movimiento con un pequeño retardo inicial y luego un
  intervalo más corto entre repeticiones — imitando el comportamiento de
  auto-repetición del teclado — en vez de moverse una sola vez por pulsación.
  Los botones de acción, en cambio, disparan una sola vez por pulsación (no
  se repiten al mantenerlos), para no spamear ataques por mantener el botón
  apretado.

**Tabla completa de mapeo** (botones nombrados por posición, no por marca):

| Mando | Tecla equivalente | Acción |
|---|---|---|
| Cruceta / cualquiera de los dos Joysticks | `↑`/`↓`/`←`/`→` | Movimiento y navegación en cualquier menú/cursor |
| **A** (Sur) | `F` | Atacar |
| **X** (Oeste) | `E` | Interactuar |
| **Y** (Norte) | `Enter` | Confirmar (equipar, disparar, avanzar diálogo...) |
| **B** (Este) | `Esc` | Cancelar / volver |
| **LB** (gatillo superior izq.) | `Q` | Especial de arma/subclase |
| **RB** (gatillo superior der.) | `I` | Inventario |
| **LT** (gatillo inferior izq.) | `Tab` | Cambiar de panel/pestaña |
| **RT** (gatillo inferior der.) | `C` | Hoja de personaje |
| **Select/Back** (especial izq.) | `V` | Enemigos en visión |
| **Start** (especial der.) | `G` | Guía de controles |

**Lo que se dejó fuera** (deliberadamente, no por limitación técnica): esperar
turno, soltar ítem, `Ctrl+S` directo (aunque "Guardar y Salir" sí es
alcanzable con mando vía `B` → `Y` desde el menú de confirmación de salida),
alternar el filtro CRT, y desplazar el registro de mensajes. Encajan con lo
que se pidió explícitamente: un mando genérico con sus botones básicos, no
paridad total con cada atajo de teclado.

**¿Es compatible con Linux?** **Sí.** `winit`, `softbuffer`, `rodio` y
`gilrs` soportan Linux de forma nativa — no se agregó nada específico de
Windows en esta tarea. Dos matices importantes:

1. **Es un requisito de compilación, no de ejecución.** El backend de `gilrs`
   para Linux (evdev + udev) necesita `pkg-config` y las cabeceras de
   desarrollo de `libudev` (paquete `libudev-dev` en Debian/Ubuntu,
   `systemd-devel` en Fedora, `systemd-libs`+`pkgconf` en Arch/SteamOS)
   **presentes en la máquina donde se compila** el binario. El binario ya
   compilado no necesita nada adicional para leer un mando en tiempo de
   ejecución — `udev` ya viene con cualquier instalación de escritorio de
   Linux normal, SteamOS incluido.
2. **No hay un binario Linux ya compilado en este repositorio.** El
   `dist/*.zip` actual se generó compilando en Windows, lo cual produce un
   `.exe`, no un binario Linux. Para tener un binario nativo de Linux (por
   ejemplo para correr directo en el Modo Escritorio de una Steam Deck) hace
   falta compilar `cargo build --release` **en una máquina Linux** (instalando
   antes los paquetes de arriba) — no hay compilación cruzada configurada en
   este proyecto. La build **web** (WASM), en cambio, no tiene este problema
   en absoluto: corre en el navegador de cualquier sistema operativo,
   Linux/SteamOS incluido, mando y todo.

---

## 8. Sistema de traducción (i18n)

`src/game/i18n.rs`. Sistema al estilo *gettext*: cada texto en la interfaz se
escribe en el código como una llamada `t("Texto en inglés")` o
`tf("Texto con {variable}", &[("variable", valor)])`, usando el propio texto
en inglés como clave de búsqueda — no hay claves simbólicas separadas
(`"attack.button"`, etc.).

- Idiomas soportados: **Inglés** (`En`, fuente/*fallback*), **Español**
  (`Es`), **Portugués** (`Pt`) — enum `Language`, guardado en `Config`.
- Los diccionarios son archivos JSON incrustados en tiempo de compilación
  (`include_str!`) bajo `src/i18n/<idioma>/*.json`, uno por módulo de origen
  (`menu.json`, `draw.json`, `combat_action.json`, `state_save.json`,
  `items.json`, `chargen.json`, `map.json`, `misc.json`, `app.json`) — se
  fusionan en una única tabla de búsqueda por idioma la primera vez que se
  necesita.
- **Si falta una clave en el diccionario del idioma activo, se muestra el
  texto en inglés sin ningún error** — la cobertura parcial de traducción
  nunca rompe la interfaz.
- Existe un script de auditoría (`audit_i18n.js`, escrito durante esta serie
  de sesiones) que recorre todas las llamadas `t()`/`tf()` del código y las
  cruza contra los diccionarios para detectar traducciones faltantes.
- El idioma se cambia desde Ajustes y se persiste en `Config` (campo
  `language: Language`, con `#[serde(default)]` implícito por ser un enum con
  `Default`).

---

## 9. Paquetes de texturas

Sistema añadido en esta serie de sesiones para que el juego pase de ASCII
puro a gráficos reales. **Es exclusivamente de escritorio** — el navegador no
tiene sistema de archivos del que leer un paquete, así que el build web
siempre renderiza en ASCII.

### 9.1 Cómo se instala un paquete

```
no-more-dungeons.exe
saves/
texturepacks/
  demo/
    pack.txt
    tiles.png
  mi-paquete/
    pack.txt
    sheet.png
```

La carpeta `texturepacks/` va junto al ejecutable. Cualquier subcarpeta con un
`pack.txt` aparece automáticamente en **Ajustes → Texturas**, donde se elige
con `A`/`D` y se aplica al instante (recalculando el tamaño de celda de toda
la ventana).

Se incluye un **paquete de demostración** (`demo`) generado proceduralmente
(`examples/gen_demo_pack.rs`), pensado tanto para jugarlo como para servir de
ejemplo de referencia a quien quiera crear el suyo.

### 9.2 El manifiesto `pack.txt`

Formato de texto plano, obligatorio para cada paquete (fue un requisito
explícito al diseñar el sistema). Configuración `clave = valor` seguida de
una sección `[layout]` en pseudo-código que describe la hoja de sprites fila
por fila:

```text
name      = Mi Paquete
author    = Yo
tile_size = 16x16
sheet     = tiles.png

[layout]
wall,  floor, door,  water, shallow_water, grass, bone, gravel
moss,  stairs_down, stairs_up, anvil, shop_counter, loom, hunter_post, player
rat,   centipede, slime, toad, crocodile, snake, goblin, kobold
```

- `tile_size` (obligatorio): tamaño del sprite en píxeles, `ANCHOxALTO`. Se
  convierte directamente en el tamaño de celda de **todo** el juego, incluida
  la interfaz de texto (la tipografía bitmap se centra dentro de la celda
  agrandada). Acepta de 4×4 a 64×64 px; con 16 px o más el zoom se reduce a la
  mitad automáticamente para no requerir una ventana gigantesca.
- `sheet` (obligatorio): imagen PNG con canal alfa, ruta relativa a la carpeta
  del paquete.
- `[layout]`: cada línea = una fila de la hoja de sprites; cada nombre
  separado por comas = una columna. Un `.` deja esa celda vacía. Los nombres
  no distinguen mayúsculas y `-`/`_` son intercambiables.
- Los paquetes pueden ser **parciales**: cualquier sprite no listado, marcado
  con `.`, o de una fila omitida simplemente sigue mostrándose como su
  carácter ASCII original — no hay forma de que un paquete incompleto rompa
  el juego.

### 9.3 Los 47 sprites disponibles

- **Terreno (15)**: pared, suelo, puerta, agua, agua poco profunda, césped,
  huesos, grava, musgo, escalera abajo/arriba, yunque, mostrador de tienda,
  telar, puesto de cazador.
- **Jugador (1)**: un único sprite `player`, independiente de la clase
  elegida.
- **Monstruos (24)**: los seis de la Alcantarilla Real, los siete de las
  Minas Pútridas, los siete del Limbo Necro, y los cuatro jefes/minions
  especiales (Rey Rata, Rey Hobgoblin, Nigromante Maldito, Reina Rata).
- **Tenderos/NPCs (4)**: Herrero, Costurera, Mercader, Cazador (este último
  es el NPC que da misiones de recompensa — *no* es la subclase de Arquero
  también llamada "Hunter").
- **Objetos y invocaciones (3)**: cofre, cofre abierto, diablillo.

### 9.4 Lo que un paquete **no** puede cambiar (todavía)

Texto de la interfaz (menús, panel de stats, registro de mensajes — siempre
usan la tipografía bitmap), variantes por zona de un mismo tile (`wall` es un
único sprite en todo el juego), ítems tirados en el suelo o proyectiles
(siguen renderizando como caracteres), y no hay animación — un único sprite
estático por ID.

### 9.5 Correcciones técnicas hechas al construir el sistema

- El sombreado por niebla de guerra (FOV) no oscurecía los sprites — se
  añadió un campo `shade: u8` a `Glyph` y un paso de oscurecido en el pintado
  de sprites del renderer.
- Cambiar de paquete no redimensionaba la ventana del sistema operativo
  (quedaba estirada/encogida) — se añadió `Window::request_grid_size()`,
  llamado al aplicar un paquete nuevo.

---

## 10. Creación de personaje

Flujo lineal, un asistente de pasos: `Nombre → Edad → Clase → Subclase →
Talento → Confirmar` (`src/game/chargen/*`).

- **Nombre**: 2–20 caracteres alfanuméricos + espacio/guion/apóstrofe,
  capitalización automática de la primera letra.
- **Edad**: 16–24 (límites fijos sin explicación en pantalla de por qué esos
  valores).
- **Clase**: `Guerrero` / `Arquero` / `Mago` — **ya no existe** una cuarta
  clase "Personalizada" con reparto libre de puntos; se eliminó por completo
  el 2026-08-23 (esto también significa que cualquier guardado antiguo con un
  personaje de clase personalizada **fallará al cargar**, sin ruta de
  migración).
- **Subclase**: 3 por clase (9 en total). Al confirmar una subclase, las
  estadísticas del personaje se fijan automáticamente según una tabla de
  *offsets* predefinida por subclase — **ya no hay un paso de asignación
  libre de puntos**. Fórmula: `stat_final = max(1, 4 + offset_de_subclase)`
  para cada una de las 6 estadísticas (Fuerza, Destreza, Inteligencia,
  Percepción, Carisma, Suerte).
- **Talento**: 6 variantes + la opción de no elegir ninguno.
- **Confirmar**: resumen de solo lectura antes de empezar la partida.

Las 9 subclases (3 por clase), agrupadas por afinidad de arma/estilo, definen
también bonos de especialista en combate y acceso a ataques especiales
propios (ver [§12](#12-sistema-de-combate)): Caballero, Bárbaro, Asesino
(Guerrero); Cazador, Ballestero Real, Explorador (Arquero); Hechicero,
Clérigo, Brujo (Mago).

---

## 11. Generación de mazmorras

### 11.1 El sistema vivo: `src/game/dungeon.rs`

Único punto de entrada real: `generate_floor(floor, rng)`, llamado desde
exactamente dos lugares — al empezar partida nueva y cada vez que el jugador
baja una escalera. Genera un mapa BSP-lite (rectángulos aleatorios sin
solaparse, conectados por corredores rectos H+V), con hasta 20 reintentos
para garantizar al menos una sala jugable y un mecanismo de última instancia
que fuerza una sala de 7×7 en el centro del mapa si todo lo demás falla.

**Tres zonas**, cada una con sus propios parámetros de tamaño/cantidad de
salas y su propia decoración de suelo:

| Pisos | Zona | Notas |
|---|---|---|
| 1–5 | La Alcantarilla Real | Suelo con agua poco profunda/charcos |
| 6 | La Alcantarilla Real | Piso de jefe: **Rey Rata** |
| 7–13 | Las Minas Pútridas | Suelo con grava/musgo |
| 14 | Las Minas Pútridas | Piso de jefe: **Rey Hobgoblin** |
| 15–23 | El Limbo Necro | Suelo con huesos |
| 24 | El Limbo Necro | Piso de jefe final: **El Nigromante Maldito**. En este piso el juego considera la mazmorra "conquistada" |

Los pisos de jefe usan un mapa de arena fija de 60×40 (no los parámetros de
generación normales), con una sala de entrada y una sala de arena grande
conectadas por un corredor.

Hasta 2 salas interiores por piso pueden convertirse en una "estación de
profesión" (Yunque del Herrero, Mostrador del Mercader, Telar de la
Costurera, Puesto del Cazador) donde aparece el NPC correspondiente.

**Densidad de enemigos (actualizado 2026-08-27):** al poblar cada sala
elegible con monstruos, hay ahora **1 probabilidad entre 3 de dejar la sala
sin poblar** antes de tirar la cantidad habitual (1–3 monstruos); esto recorta
la cantidad total de enemigos por piso en ~1/3 respecto a como era antes,
manteniendo intacta la distribución 1–3 por sala que sí llega a poblarse. Ver
[§12.5](#125-pase-de-balance-2026-08-27) para el resto del ajuste de balance
que acompaña a este cambio (stats de monstruos al doble, XP a la mitad).

### 11.2 El sistema de mapas dibujados a mano — **eliminado**

Hasta esta revisión, un segundo *pipeline* completamente separado
(`src/game/map/{procgen,loader,definition}.rs`) permitía en teoría mapas
dibujados a mano en PNG+JSON con un formato de paleta de colores
(`MapDefinition`, documentado en el ya desaparecido `MAP_FORMAT.md` de la
raíz). Era código muerto verificado — compilaba y funcionaba en aislamiento,
pero nada en el juego que se ejecuta lo llamaba jamás.

**Se eliminó por completo** (código fuente, el `MAP_FORMAT.md` de la raíz, y
las referencias en `map/mod.rs`). También se retiraron del `Tile` (en
`map/tile.rs`, que sí es parte del sistema vivo) los campos `material` e
`interaction`, que solo existían para alimentar ese cargador muerto y nunca
llegaba a leerlos ninguna lógica de juego real. `src/game/dungeon.rs` queda
como el único generador de mazmorras en el proyecto.

---

## 12. Sistema de combate

### 12.1 Tipos de arma y flujo

Tres categorías (`WeaponKind`): **Cuerpo a cuerpo**, **A distancia**,
**Mágica**. Con el nuevo esquema de controles, `F` decide automáticamente qué
modo de apuntado abrir según el arma equipada — el jugador ya no elige la
tecla según el tipo de arma.

### 12.2 Especiales por subclase (tecla `Q`)

| Subclase / arma | Especial |
|---|---|
| Caballero (Espada, Lanza, Cimitarra) | Golpe en línea recta |
| Bárbaro (Martillo de Guerra, Hacha Doble, Maza) | Barrido de área |
| Asesino (Daga, Puñal, Estoque) | Triple golpe |
| Cazador (arcos) | Alterna modo de disparo doble (sin gastar turno, es un cambio de postura) |
| Ballestero Real (ballestas) | Carga progresiva de virotes en 2–4 turnos según el modelo |
| Hechicero (varita) | Sobrecarga de varita, hasta 3 cargas |
| Clérigo | Curación propia |
| Explorador | Doble disparo |
| Brujo | Invocación de diablillo |

### 12.3 Mecánicas comunes

Golpe crítico, esquiva, y **desgaste de durabilidad del arma** en cada golpe
conectado (las armas pueden romperse). Los bonos de "afinidad de clase"
multiplican el daño cuando el arma equipada coincide con la especialidad de
la subclase del personaje; equipar un arma o armadura fuera de la afinidad de
la subclase impone una penalización (p. ej. -15% de defensa en armadura mal
asignada).

### 12.4 El patrón "¿pasó un turno?"

Casi toda acción que debe dejar actuar a los enemigos sigue el mismo idioma
de código: se guarda `gs.turn` antes de procesar la tecla, y si al final
avanzó, se llama a `enemy_turn(...)` y se comprueba si el jugador murió. Este
patrón está **repetido manualmente unas siete veces** en distintos puntos de
`handle_game_key` en vez de estar centralizado en una sola función — es una
de las piezas de deuda técnica más citadas en la documentación interna (ver
[§19](#19-deuda-técnica-y-problemas-conocidos)).

### 12.5 Pase de balance (2026-08-27)

Ajuste global aplicado a **todos** los `MonsterKind` no-jefe y jefe por igual:

- **HP, daño y defensa de todos los monstruos, ×2** — aplicado como un
  multiplicador único (`STAT_MULT = 2.0`) en `MonsterKind::base_stats`, sobre
  el escalado por profundidad de piso que ya existía. Afecta también a los
  tres jefes.
- **XP otorgada por matar a cualquier enemigo, a la mitad** (redondeada hacia
  arriba, mínimo 1) — en `MonsterKind::xp_reward`.
- **~1/3 menos enemigos por piso** — ver [§11.1](#111-el-sistema-vivo-srcgamedungeonrs):
  cada sala elegible tiene ahora 1 probabilidad entre 3 de quedar sin
  monstruos antes de tirar la cantidad habitual.

Los tres cambios están pensados como un solo paquete: encuentros individuales
más duros y valiosos en apariencia, pero menos frecuentes y que en conjunto
otorgan menos experiencia total por piso — un curva de progresión más lenta
y con combates más significativos uno por uno, en vez de desgaste contra
oleadas de enemigos débiles.

---

## 13. Inteligencia artificial de enemigos

Cada `MonsterKind` tiene su propio comportamiento resuelto mediante una larga
cadena de `if`/`match` en `src/game/ai.rs` (no hay un sistema de árboles de
comportamiento genérico ni *behavior trees* reutilizables — cada tipo de
monstruo tiene su lógica escrita a mano). Los jefes tienen mecánicas
especiales propias:

- **Rey Rata / Reina Rata**: combate acoplado entre ambos.
- **Rey Hobgoblin**: genera escombros que caen como peligro de área.
- **Nigromante Maldito**: alterna huida, avance y conjuros a distancia, con
  múltiples "vidas" que puede reencarnar.

Las entidades **nunca se eliminan** de la lista interna una vez muertas
(solo se marcan `alive = false`), precisamente para que los índices `usize`
guardados en otras estructuras (objetivo de un cofre, entidad en diálogo,
etc.) sigan siendo válidos sin tener que reindexar nada.

---

## 14. Objetos y equipamiento

- **Material** (20 variantes agrupadas en 5 niveles de calidad) × **Estado de
  rareza** (4 niveles) — el producto de ambos escala multiplicativamente las
  estadísticas de cualquier arma o armadura.
- El botín generado proceduralmente pondera su calidad según la profundidad
  del piso actual (pisos más profundos → mejor loot en promedio).
- **No hay apilado de ítems** — cada objeto ocupa un espacio propio en la
  mochila, sin importar si hay duplicados.
- `Item` se modela como una `struct` con **tres campos `Option` mutuamente
  excluyentes por convención** (`weapon`, `armor`, `consumable`) en vez de un
  `enum` — es una decisión de diseño documentada como "funciona pero no es
  idiomática", ya que nada a nivel de tipos impide que dos de los tres campos
  estén presentes a la vez.
- Consumibles: pociones (curación, buffs, veneno/debilidad/ceguera/decadencia,
  e **Invisibilidad**) y pergaminos (Identificar, Encantar, Bola de Fuego,
  Rayo, Teletransporte, Mapa Mágico, y **Sigilo**), estos últimos con
  restricciones de uso según la Inteligencia del personaje (INT ≤3 no puede
  leerlos en absoluto; INT =4 los usa sin apuntar; INT ≥5 desbloquea apuntado
  dirigido para los pergaminos ofensivos/posicionales — Identificar, Mapa
  Mágico y Sigilo son de efecto inmediato sobre uno mismo y no requieren
  apuntar en ningún nivel de INT).

### 14.1 Sigilo — "Menor Ruido" (nuevo, 2026-08-27)

Dos ítems nuevos otorgan el estado **"Menor Ruido"**, que reduce
drásticamente el radio en el que los enemigos comunes detectan al jugador
(de 8 celdas a 2, distancia Manhattan) mientras dura:

| Ítem | Duración | Notas |
|---|---|---|
| Poción de Invisibilidad | 5 turnos | Efecto instantáneo al beber, sin apuntado |
| Pergamino de Sigilo | 12 turnos | Efecto instantáneo al leer (como Mapa Mágico/Identificar, no requiere apuntar aunque el personaje tenga INT ≥5) |

- Beber/leer de nuevo mientras el efecto sigue activo **no suma duraciones**:
  toma el máximo entre lo que quedaba y la nueva duración, evitando que el
  jugador se vuelva invisible indefinidamente encadenando ítems.
- **Los jefes ignoran el sigilo por completo** — ya ignoraban el radio normal
  de detección de 8 celdas (siempre reaccionan sin importar la distancia), así
  que el sigilo no cambia nada en esos combates; es una herramienta pensada
  para esquivar/evitar enemigos comunes en pisos normales, no para eludir un
  jefe.
- El contador de turnos restantes (`stealth_turns`) vive en `GameState`, se
  descuenta una vez por turno de enemigos (igual que la carga de la ballesta),
  y se guarda/carga con la partida.

---

## 15. Bestiario y NPCs

El elenco completo de enemigos, organizado por zona/profundidad, con sus
estadísticas de combate, ya fue documentado en detalle en un entregable
aparte de esta misma serie de sesiones (el "Bestiario de la Mazmorra",
publicado como página HTML) pensado específicamente como referencia para
crear paquetes de texturas — cubre los seis monstruos de la Alcantarilla, los
siete de las Minas, los siete de la Necrópolis, y los cuatro jefes/variantes
especiales.

**NPCs de profesión** (uno por tipo de estación especial en el mapa):
Herrero (repara y mejora armas/armaduras), Costurera (repara/mejora armadura,
y vende ampliaciones de espacio de mochila), Mercader (compra/vende ítems
aleatorios), Cazador (da misiones de recompensa por cazar objetivos
específicos).

---

## 16. Estado del juego y guardado

### 16.1 `GameState`

Struct central (`src/game/state.rs`) que contiene absolutamente todo lo que
define una partida en curso: posición del jugador, mapa activo, entidades,
inventario, RNG, turno actual, modo de interfaz (`GameMode`), colas de
animación, etc.

### 16.2 RNG

Generador `xorshift64` propio (`src/game/rng.rs`), una única instancia
compartida por **toda** la generación procedural y **todas** las tiradas de
combate del juego. Se serializa entero dentro del save, así que cargar una
partida reproduce exactamente la misma secuencia de números aleatorios futura
que si nunca se hubiera cerrado el juego.

### 16.3 Guardado

- **Nativo**: archivos JSON en disco, 3 espacios de guardado (`MAX_SLOTS`).
- **Web**: `localStorage` del navegador, mismos 3 espacios.
- **Permadeath real**: al morir, `GameState::player_died()` borra **todos**
  los guardados de inmediato — antes incluso de que el jugador confirme nada
  en la pantalla de muerte. No hay forma de deshacer esto cerrando la
  aplicación a tiempo.
- **Sin campo de versión de esquema** — ver [§19](#19-deuda-técnica-y-problemas-conocidos)
  para el riesgo concreto que esto implica.

### 16.4 `Config`

Ajustes persistentes (no ligados a una partida): filtro CRT y sus parámetros,
volúmenes de música/efectos/ambiente, **idioma** (`language: Language`) y
**paquete de texturas activo** (`texture_pack: Option<String>`) — estos dos
últimos campos son adiciones de esta serie de sesiones y **no** figuran en la
documentación técnica en inglés preexistente del proyecto, que es anterior a
ambos sistemas.

- Nativo: `<carpeta_del_exe>/saves/config.json`.
- Web: `localStorage`, clave `"nmd_config"`.

---

## 17. Menús, HUD y overlays

Todo el juego se dibuja con la misma filosofía "sin widgets": cada pantalla
(menú principal, ajustes, creación de personaje, inventario, hoja de
personaje, tienda de NPC, cofre, guía de controles, lista de visión...) es
una función independiente que dibuja directamente sobre `Terminal`, repitiendo
a mano el mismo patrón de "caja con borde + fila resaltada con `>` cuando está
seleccionada". No existe ningún componente de lista/fila reutilizable — esto
está señalado explícitamente como deuda técnica en varias funciones
duplicadas (ver [§19](#19-deuda-técnica-y-problemas-conocidos)).

Pantallas principales:

- **Menú principal**: Continuar (solo si hay algún guardado) / Nueva Partida
  / Ajustes / Salir.
- **Ajustes**: pestañas Gráficos (CRT), Controles (solo informativo, no
  editable), Sonido, y **Texturas** (nueva pestaña de esta serie de sesiones,
  para elegir el paquete activo).
- **HUD en juego**: panel de estadísticas (nombre, piso/zona/nivel, barra de
  vida, barra de experiencia, oro, las 6 estadísticas, arma equipada con su
  durabilidad, defensa total, objetivo de recompensa si hay uno activo) +
  panel de registro de mensajes desplazable.
- **Pantalla de Visión (`V`)**: lista los enemigos actualmente visibles para
  el jugador (funcionalidad añadida en esta serie de sesiones).
- **Guía de controles (`G`)**: referencia estática de todas las teclas,
  actualizada durante el rediseño de controles.
- **Hoja de personaje (`C`)**: estadísticas, equipo, talento, en un formato
  de dos columnas.

---

## 18. Animaciones y Discord Rich Presence

- **Animaciones**: cola de efectos (`AnimEffect`) con 9 variantes — números
  de daño/curación flotantes, ráfagas de partículas, temblor de pantalla,
  destellos de celda, tajos de melee, impactos mágicos, entrada de jefe,
  transición de zona. Se procesan por fotograma, bloqueando la entrada del
  jugador mientras están activas.
- **Discord Rich Presence** (solo nativo — en web es un *stub* sin efecto):
  reporta el menú principal, la zona/piso/nivel/vida actual en partida, y el
  estado de "Game Over" con el piso alcanzado. Hay un detalle conocido: el
  campo "Nivel" reportado a Discord está fijado siempre en `1` en el código —
  nunca se conectó al nivel real del personaje.

---

## 19. Deuda técnica y problemas conocidos

Resumen de los puntos de deuda técnica más relevantes documentados en el
código y en los documentos técnicos internos, traducidos y adaptados aquí:

1. **Sin versión de esquema en los saves.** Cualquier cambio a un `enum`
   serializado en `SaveData` (`MonsterKind`, `WeaponKind`, `Material`,
   `Talent`, etc.) puede romper partidas guardadas existentes sin ruta de
   migración ni aviso. Ya ocurrió con la eliminación de `Class::Custom`.
2. ~~**Dos sistemas de mapas, uno completamente muerto.**~~ **RESUELTO
   (2026-08-27):** el *pipeline* PNG/JSON de mapas dibujados a mano
   (`map/procgen.rs`, `loader.rs`, `definition.rs`, más el `MAP_FORMAT.md` de
   la raíz) fue eliminado por completo — ver [§11.2](#112-el-sistema-de-mapas-dibujados-a-mano--eliminado).
3. **El patrón "¿pasó un turno? → turno enemigo → chequeo de muerte" está
   duplicado ~7 veces** dentro de `handle_game_key` en vez de centralizado.
   Cualquier cambio a la lógica de turno enemigo o al chequeo de muerte debe
   aplicarse a mano en cada copia.
4. **Triplicación del algoritmo de scroll de listas.** `draw_scrolled_rows`
   existe como ayudante genérico "correcto", pero `draw_inventory_screen` y
   `draw_backpack_list` reimplementan la misma lógica de desplazamiento a
   mano en vez de usarlo.
5. **El formato "roto/durabilidad" de armas/armaduras está duplicado al
   menos 4 veces** con variaciones menores de redacción entre el panel de
   estadísticas, la hoja de personaje, la pantalla de inventario y la lista
   de ítems de cofres/tiendas.
6. **`KeyMap`/`Action`** (`src/input/keymap.rs`) es un sistema de
   reasignación de teclas completo pero **sin usar** — nada en `app.rs`/
   `web.rs` lo invoca; todo el despacho de teclas sigue siendo directo sobre
   `Key`. No hay controles reconfigurables por el jugador todavía.
7. **La versión mostrada en el menú principal está escrita a mano** (un
   literal de texto en `menu/draw.rs`), sin leerse de `Cargo.toml` — hay que
   recordarse de actualizarla en cada release o queda desactualizada. Al
   momento de esta revisión el literal ya está al día (`"v0.4.3"`, igual que
   `Cargo.toml`), pero el riesgo estructural sigue ahí: nada avisa si un
   futuro release olvida tocar esa línea.
8. **El nivel del personaje reportado a Discord está fijo en `1`.**
9. **Redimensionar la ventana nativa agresivamente puede ser costoso**: cada
   evento de resize reconstruye por completo las tablas de postprocesado CRT
   (trigonometría por píxel para la distorsión de barril), sin *debounce*.
10. **Ningún carácter fuera de la tabla de la tipografía bitmap se avisa
    como faltante** — simplemente no se dibuja (celda en blanco), lo cual
    puede ocultar silenciosamente texto con símbolos poco comunes.
11. **Paquetes de texturas son exclusivos de escritorio** — decisión de
    alcance explícita, no una limitación técnica insalvable, pero el
    navegador seguirá mostrando ASCII puro mientras no se implemente carga de
    imágenes vía `fetch`/`<input type=file>` para ese target.

---

## 20. Resumen de archivos clave

Para quien necesite orientarse rápido en el código fuente:

| Sistema | Archivo(s) principal(es) |
|---|---|
| Entrada al binario nativo | `src/main.rs`, `src/app.rs` |
| Entrada al binario web | `src/lib.rs`, `src/web.rs` |
| Ventana / render / audio | `src/engine/{window,web_window,renderer,terminal,glyph,color,font,metrics,texture,audio,web_audio}.rs` |
| Entrada de teclado y mando | `src/input/{event,keymap,gamepad}.rs` |
| Estado central de partida | `src/game/state.rs` |
| Combate | `src/game/combat.rs`, `src/game/targeting.rs`, `src/game/action.rs` |
| IA | `src/game/ai.rs` |
| Objetos/inventario | `src/game/{item,armor,consumable,potion,inventory}.rs` |
| Entidades/monstruos/NPCs | `src/game/entity.rs`, `src/game/npc.rs`, `src/game/spawn.rs` |
| Mazmorra | `src/game/dungeon.rs` (generación), `src/game/map/{tile,mod}.rs` (modelo de tile/mapa) |
| Creación de personaje | `src/game/chargen/{mod,data,state,draw}.rs` |
| Menús/ajustes | `src/game/menu/{mod,state,settings,draw}.rs` |
| HUD/overlays en juego | `src/game/draw.rs` |
| Animaciones | `src/game/animation.rs` |
| Discord | `src/game/discord.rs` |
| Guardado | `src/game/save.rs` |
| Configuración persistente | `src/game/config.rs` |
| RNG | `src/game/rng.rs` |
| Traducción/i18n | `src/game/i18n.rs`, `src/i18n/{en,es,pt}/*.json` |
| Paquetes de texturas | `src/game/texturepack.rs`, `docs/TEXTURE_PACKS.md`, `texturepacks/demo/` |

---

*Documento generado a partir de una lectura directa y completa del código
fuente y de la documentación técnica interna en inglés (`docs/*.md`),
complementada con conocimiento directo de los sistemas añadidos en esta
serie de sesiones que esos documentos aún no cubren (i18n, paquetes de
texturas, el esquema de controles v0.4.2, soporte de mando v0.4.3, y la
pantalla de Visión). Como todo documento de este tipo, quedará desactualizado
a medida que el código cambie — se recomienda tratarlo como una fotografía
del estado en la versión 0.4.3, no como una fuente viva.*
