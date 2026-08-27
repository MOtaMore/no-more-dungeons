# Engine Layer

This document describes the platform/engine layer of *No More Dungeons*: everything under `src/engine/` and `src/input/`. This layer has no knowledge of game rules — it provides a virtual character-grid terminal, a software renderer that turns that grid into pixels, a window/canvas abstraction for two targets (native desktop via `winit`/`softbuffer`, and browser via `web-sys`/canvas), and an audio engine that synthesizes all music and sound effects procedurally rather than loading audio files.

The crate is compiled twice from the same source: once as a native binary (`src/main.rs` → `app::run_native`) and once as a `wasm32-unknown-unknown` library loaded by a browser (`src/web.rs`, driven by `requestAnimationFrame`). Almost every type in this layer has two implementations selected by `#[cfg(target_arch = "wasm32")]` / `#[cfg(not(target_arch = "wasm32"))]`, but they present an identical public API so that `src/app.rs` (the shared game-loop code) never needs to branch on platform.

## Module Map

`src/engine/mod.rs` is the aggregation point:

- `color`, `glyph`, `viewport`, `font`, `renderer`, `terminal` are platform-agnostic and compiled on both targets.
- `window` (native) / `web_window` (wasm) are mutually exclusive and both exported as `Window`.
- `audio` (native, backed by `rodio`) / `web_audio` (wasm, backed by the Web Audio API) are mutually exclusive and both exported as `AudioEngine`.
- `audio::synth` and `audio::music` are shared by *both* audio backends — the DSP and composition code doesn't care which backend eventually plays the samples.

`src/input/` is a separate top-level module (not nested under `engine`) but is documented here because it is exclusively consumed by `Window`/`web_window` and has the same native/wasm split.

---

## `color.rs` — `Color`

### Purpose

Represents a display color in a way that can either mean one of the 16 classic ANSI terminal colors, or an arbitrary 24-bit RGB value, and provides the small set of arithmetic operations (`darken`, `lighten`, `lerp`, `multiply`) the game uses for tinting, lighting effects and glyph styling.

### Key types

- `enum Color` — 16 named variants (`Black`, `DarkRed`, … `White`) matching the standard ANSI 4-bit palette, plus `Rgb(u8, u8, u8)` for arbitrary color. Keeping named ANSI colors around (rather than converting everything to `Rgb` up front) means game code can write self-documenting color choices (`Color::DarkGray`) while still supporting full-color effects where needed (fire glow, blood overlays, lighting) via `Rgb`.
- All arithmetic methods (`to_rgb`, `darken`, `lighten`, `lerp`, `multiply`) funnel through `to_rgb()` and always **return `Color::Rgb(..)`**, even if the input was a named color. This is a one-way conversion: once you darken or lerp a color, you lose the "named ANSI color" identity permanently. This matters if downstream code ever pattern-matches on `Color` variants after applying one of these transforms — it won't see `DarkRed` anymore, only `Rgb(140, 0, 0)`.
- `to_u32()` packs to `0x00RRGGBB`, the exact pixel format `Renderer` and both `Window`/`web_window` backends use for the framebuffer.

### How it's used

`Glyph::effective_colors()` (see below) is the main consumer of `lighten`/`darken` (for `STYLE_BOLD`/`STYLE_DIM`). Game-side lighting/FOV code (`draw.rs`, not part of this layer) uses `multiply` and `lerp` to blend map colors with light levels.

### Gotchas

- `Color` is `PartialEq`/`Eq`/`Hash`-derived structurally, so `Color::DarkRed == Color::Rgb(170, 0, 0)` is **false** even though they render identically — the two are only equal if constructed with the same variant. Code that deduplicates or caches by color must be aware two visually-identical colors can compare unequal.
- No gamma correction anywhere: `lerp`/`darken`/`lighten` operate directly on sRGB-ish byte values with linear interpolation, not perceptual color space. This is fine for a retro terminal aesthetic but means e.g. `lerp(Black, White, 0.5)` is `(127,127,127)`, not a perceptually-half-bright gray.

---

## `glyph.rs` — `Glyph` and style flags

### Purpose

`Glyph` is the atomic unit of the display: one character cell with a foreground color, background color, and style bits. It is the element type of the `Terminal` grid and the item type that gets rasterized by `Renderer`.

### Key types

- `STYLE_NONE`/`STYLE_BOLD`/`STYLE_DIM`/`STYLE_REVERSE` — a `u8` bitflag set (values 0/1/2/4), combined with bitwise OR. Modeled after classic ANSI terminal attributes so game code reads naturally (`STYLE_BOLD | STYLE_REVERSE`).
- `struct Glyph { ch, fg, bg, style }` — plain data, `Copy`, and `Serialize`/`Deserialize` (used directly in save files — see `Terminal::blit` usage of a raw `&[Glyph]` buffer, which is how off-screen "glyph buffers" like a game map's tile grid get composited onto the display terminal).
- `Glyph::effective_colors()` — resolves `style` into a final `(fg, bg)` pair used at render time. Order of operations matters: **reverse swaps fg/bg first**, then bold/dim adjust whatever ends up in the fg slot. So `STYLE_REVERSE | STYLE_BOLD` brightens what was originally the *background* color, not the foreground — this is intentional (mimics terminal emulator behavior) but easy to get backwards when reasoning about combined styles.

### How it's used

Every `Terminal` mutation method (`put_char`, `print`, `fill`, `draw_box`, …) constructs `Glyph`s via `Glyph::new`/`Glyph::styled`. `Renderer::render` calls `effective_colors()` once per cell per frame to decide what to actually draw — style resolution happens at render time, not at write time, so changing a glyph's `style` field after the fact is fully live.

### Gotchas

- `STYLE_BOLD` and `STYLE_DIM` set together apply *both* transforms in sequence (lighten then darken) — not mutually exclusive, and the result is not simply "no-op"; `lighten(0.3)` then `darken(0.4)` nets an overall darkening. If a caller means "pick one," it must not OR both flags.
- `Glyph::empty()` (space, white-on-black) is the default — `Terminal::clear()` fills with this, not with `Color::Black`-on-`Color::Black`, so an unrendered/blitted-over region still nominally has a white foreground (invisible only because the character is a space).

---

## `viewport.rs` — `Viewport`

### Purpose

A camera abstraction that maps between "world" coordinates (the dungeon map, `i32`-based so it can conceptually extend negative/large) and "screen" coordinates (the visible sub-rectangle currently rendered, always non-negative and bounded by `width`/`height`). This is what lets the map scroll around the player instead of redrawing the whole dungeon every frame.

### Key types

`struct Viewport { camera_x, camera_y, width, height }` — `camera_x`/`camera_y` are the world-space coordinates of the viewport's top-left corner (i32, so the camera itself can be anywhere, including conceptually off the top/left edge of a map). `width`/`height` are the visible size in cells, generally driven by the game layout's map panel size, not the full terminal size.

### How it's used

Per game frame (see `app::render_frame`/`web.rs::tick_game`): `viewport.center_on_clamped(player_x, player_y, map_w, map_h)` recenters on the player, clamped so the camera never scrolls past the map edges. Then `viewport.world_to_screen(x, y)` is called once per entity/effect to decide both *whether* it's visible and *where* to draw it. `Terminal::blit` uses `viewport.camera_x/camera_y` directly as the source offset when copying the map's glyph buffer onto the display terminal.

On resize, `viewport.resize(new_w, new_h)` is called (see `app::handle_resize`) to keep the visible area in sync with the recomputed game layout.

### Gotchas

- `center_on_clamped` calls `center_on` unconditionally first, so if `map_w`/`map_h` are smaller than the viewport itself, the `.max(0)` clamp forces `camera_x`/`camera_y` to `0` — the map will appear anchored top-left rather than centered, which is correct behavior but easy to forget when debugging "camera doesn't follow player" on small maps.
- `world_to_screen` returns `None` for out-of-bounds — every call site must handle that `None` (most do, via `if let Some(...) = ...`), but a missed check silently drops rendering for that entity rather than panicking, which can make "why isn't X drawing" bugs quiet.

---

## `font.rs` — Bitmap font data

### Purpose

Supplies the pixel data for a fixed 9×12 bitmap font ("Medieval Ink Italic"), baked directly into the binary as Rust source (no font file loaded at runtime, no font-rendering library dependency, works identically on native and wasm with zero asset-loading code).

### Key types

- `CELL_W = 9`, `CELL_H = 12` — the fixed glyph cell size in source pixels (before the render `scale` factor is applied). These constants are re-exported through `renderer::{CELL_W, CELL_H}` and used pervasively — they define the "resolution" of one terminal character.
- `glyph_bitmap(ch: char) -> Option<(u32, [u16; 12])>` — looks up a character and returns `(glyph_width, rows)`, where `rows` is 12 `u16` bitmasks (one per scanline, bit `n` = pixel column `n` lit) and `glyph_width` is the *actual* ink width of that specific glyph (some glyphs are narrower than the 9px cell, e.g. `'.'`,`'i'`, space at width 5, letters mostly at width 9). Returns `None` for any character not in the table.

### How it's used

`Renderer::render` is the sole caller. For each cell it looks up the glyph, clamps `glyph_width` to `CELL_W`, and for each of the 12 rows tests each bit to decide fg-vs-bg per pixel, then fills any remaining columns (`glyph_width..CELL_W`) with the background color. If `glyph_bitmap` returns `None` (unsupported character), the renderer fills the whole cell with just the background color — the character is silently invisible, not replaced with a placeholder glyph like `?` or a box.

### Gotchas

- **Unsupported characters render as blank cells, not an error or fallback glyph.** If game/UI text ever includes a character outside this table (e.g. certain Unicode symbols, uncommon punctuation, accented letters), it will silently disappear from the display with no warning anywhere — this is a common source of "why is my text missing letters" bugs when adding new UI copy. The table covers ASCII letters/digits/most punctuation, a handful of Latin-1 extras (`°`, `£`, `€`), and duplicates several Unicode box-drawing characters (`─│┌┐└┘├┤┬┴┼█░▒▓`) onto matching ASCII-art glyphs so `Terminal::box_chars`/`double_box` render correctly. **Double-line box characters (`╔╗╚╝═║` in `terminal::double_box`) are notably absent from the font table** — `draw_double_box` will render blank cells for the border unless those specific bitmaps are added.
- The bitmap rows are stored MSB/LSB such that bit `gx` (0-indexed from source) directly indexes the column — there's no need to reverse or shift the bit order elsewhere, but any manual bitmap edits must respect that convention (`(row >> gx) & 1`).
- This is generated/extracted data (per the file's doc comment, from a PNG source) — hand-editing individual glyphs means directly hand-encoding hex bitmasks; there's no font tool in this repo to regenerate the table from an image.

---

## `renderer.rs` — `Renderer` and the CRT post-process

### Purpose

Converts the abstract `Terminal` grid into an actual pixel framebuffer (`Vec<u32>`, one `0x00RRGGBB` value per pixel), and optionally applies a retro CRT-monitor post-processing pass (scanlines, vignette, barrel distortion, chromatic aberration) over that framebuffer. This is the only place glyph bitmaps, cell colors, and the `scale` factor come together into actual pixels.

### Key types

- `struct CrtParams { crt_type, vignette, intensity, curvature }` — all four fields are UI-facing sliders (`u8`, mostly `0..=100`) except `crt_type` (`0..=2`: Classic/Flat/Curved), which acts as a multiplier/preset that scales how the other three are interpreted (e.g. `crt_type` changes `type_mult` for barrel distortion, the chroma-shift width, and scanline period — see `rebuild_crt_lut`). `Default` gives `{0, 50, 50, 50}`.
- `struct Renderer` — owns:
  - `pixels: Vec<u32>` — the actual output framebuffer, row-major, `pixel_width × pixel_height`.
  - `pixel_width`/`pixel_height` — always `grid_w * CELL_W * scale` / `grid_h * CELL_H * scale`; there is no independent notion of "output resolution" distinct from grid size × scale.
  - `scale: u32` — integer pixel-doubling factor (game runs at `SCALE = 2`, see `app.rs`); fixed for the renderer's lifetime (not adjustable via `resize`, only via constructing a new `Renderer`).
  - `crt_lut: Vec<u8>` — precomputed per-pixel brightness multiplier (0-255) combining scanline darkening and vignette falloff. One entry per pixel; rebuilt only when `CrtParams` change or the renderer resizes.
  - `crt_remap: Vec<u32>` — precomputed per-pixel *source index* for barrel distortion, i.e. "destination pixel N should copy from source pixel `crt_remap[N]`" (or `u32::MAX` for "renders black," used for pixels distorted outside the original bounds). This turns the expensive per-pixel trigonometry/division of barrel distortion into a one-time O(pixels) table build, then a cheap O(pixels) gather every frame.
  - `crt_tmp: Vec<u32>` — scratch buffer sized to match `pixels`, reused every frame during the barrel-distortion gather so `apply_crt` never allocates.
  - `crt_chroma_shift: usize`, `crt_barrel_enabled: bool` — derived, cached settings from the last `rebuild_crt_lut` call.
  - `crt_cached_params: CrtParams` — the last params the LUTs were built for; `update_crt_params` compares against this to decide whether a rebuild is needed.

### How it's used

Every frame, `app::render_present` (shared by native and wasm) does, in order:
1. `renderer.render(terminal)` — rasterizes the current `Terminal` grid to `pixels`, cell by cell, glyph row by glyph row, replicated `scale×scale` per source pixel.
2. If CRT is enabled in config: `renderer.update_crt_params(params)` (no-op unless params actually changed since last call) then `renderer.apply_crt()`.
3. `window.present(renderer)` — hands the finished `pixels` buffer to the platform-specific presentation code (see `window.rs`/`web_window.rs` below).

`apply_crt` itself runs three passes in sequence, each over the *entire* framebuffer: barrel-distortion gather (if enabled) writing through `crt_tmp` as scratch, then an in-place horizontal chromatic-aberration shift of just the red channel, then a per-pixel multiply by the `crt_lut` brightness table. All three passes happen every frame when CRT is on — there is no "static" fast path that skips per-frame work even if nothing about the underlying image changed.

On resize, `renderer.resize(grid_w, grid_h)` is called, which resizes `pixels` and unconditionally calls `rebuild_crt_lut` again.

### Native vs WASM divergence

None inside `renderer.rs` itself — it's platform-agnostic. Divergence appears one layer up in how `pixels()` gets onto the screen (see `window.rs` vs `web_window.rs`).

### Gotchas

- **`Renderer::resize` unconditionally rebuilds all three CRT LUTs (`crt_lut`, `crt_remap`, `crt_tmp`)**, which is an O(pixel count) operation involving a trig/division computation per pixel for the barrel-distortion table. Native window resizing fires a resize event continuously while the user drags the window edge (see `window.rs`), so dragging to resize can trigger this rebuild many times per second — this is the most likely perf cliff in this layer if a user resizes aggressively on a large grid/scale. There is no debouncing anywhere in the resize path.
- `update_crt_params` only rebuilds when `params != self.crt_cached_params` (derives `PartialEq`), so toggling a CRT slider back and forth to its original value will *not* trigger a spurious rebuild — but flipping `config.crt_enabled` off then back on does **not** call `update_crt_params` at all (see `app::render_present`: the update call is inside the `if config.crt_enabled` branch), so the LUTs simply retain whatever they were last built with; this is correct as long as params didn't change while CRT was off, which is the common case, but worth knowing if a future change lets sliders update while CRT is disabled.
- `render()` **silently skips (`continue`s) any cell whose scaled footprint would overflow the pixel buffer** (`base_px + CELL_W*scale > pw`) rather than clamping/clipping partial cells. In practice this only matters at the very edge if the grid dimensions don't evenly divide the intended pixel area, which shouldn't normally happen since `pixel_width`/`pixel_height` are derived directly from `grid_w`/`grid_h`, but it's a silent no-op if that invariant is ever violated (e.g. a future change decouples them).
- The chromatic-aberration pass shifts by mutating `self.pixels` **in place while reading from itself** (`self.pixels[row+x-shift]` while also writing `self.pixels[row+x]`), iterating `x` in **reverse** specifically so each read happens before it's overwritten later in the same row — reordering this loop to iterate forward would corrupt the effect by reading already-shifted pixels.
- `crt_barrel_enabled` gates the barrel-distortion gather pass; when disabled, `crt_remap[idx]` is still populated with the identity mapping (`idx as u32`) in `rebuild_crt_lut`'s `else` branch, so the remap table stays internally consistent even though it isn't used that frame — don't assume `crt_remap` is stale/garbage just because barrel is off.

---

## `terminal.rs` — `Terminal` and box-drawing constants

### Purpose

The primary drawing surface for all game/UI code: a flat `Vec<Glyph>` grid with row-major indexing, plus a set of drawing primitives (text, boxes, bars, fills, blits) that all game-side draw routines (`game::draw`, menus, chargen, etc.) build on. This is intentionally a "dumb" 2D character buffer with no knowledge of layout, panels, or game state — all higher-level composition happens in `game::draw` and `app.rs`, which call into these primitives.

### Key types

- `struct Terminal { cells: Vec<Glyph>, width, height }` — `cells` is indexed `y * width + x`. `Terminal::index` centralizes bounds-checking and returns `None` for out-of-range coordinates; every public mutator that touches a single cell routes through it (`set`/`get`/`get_mut`), so out-of-bounds writes are always silently ignored rather than panicking.
- `box_chars` / `double_box` modules — plain `char` constants for single-line (`┌┐└┘─│┬┴├┤┼`) and double-line (`╔╗╚╝═║`) box-drawing glyphs. Note `double_box` has no T-junction or cross variants — only corners and straight edges, since `draw_double_box` never needs them.

### How it's used

Called extensively from game-side draw code, but the primitives worth understanding:

- `print`/`print_centered`/`print_wrap` — text layout. `print` returns the character count written (useful for chaining layout math), silently truncates at the terminal's right edge (`if cx >= self.width { break }`) rather than wrapping. `print_wrap` does real word-wrapping within a `w × h` box, including mid-word breaks for words wider than `w`, and returns the number of lines used (so callers can react to overflow, though it doesn't signal *whether* the text was truncated by `h` — it just stops silently once `line >= h`).
- `fill`/`fill_bg`/`draw_hbar`/`draw_hsep` — bulk region fills; `fill_bg` uniquely preserves the existing character and foreground color of each cell, only replacing `bg` (used for highlighting rows/cells, e.g. cursor highlighting in menus, without needing to know what's drawn there).
- `draw_box`/`draw_double_box`/`draw_box_title` — bordered panels; `draw_box_title` inserts a centered title string directly into the top border line, truncating to fit (`w - 4` chars) and padding with a single space on each side of the title text.
- `blit`/`blit_transparent` — copy a rectangular region from an arbitrary external glyph buffer (e.g. the dungeon map's own glyph array, `gs.glyphs`) into the terminal at an offset. `blit` overwrites destination cells unconditionally; `blit_transparent` skips any source cell whose character is a literal space, letting whatever's already in the terminal show through — this is how map dressing/effects get composited over the base map (a transparent overlay of "just monsters and effects" blitted over a full map render, for instance) without needing per-effect alpha or z-ordering.

`app::render_frame` is the canonical example of the full sequence: `terminal.clear()` → `terminal.blit(map glyphs, ...)` → FOV overlay → per-entity `terminal.set(...)` calls → `draw_frame`/`draw_stats_panel`/`draw_log_panel` (game-side, drawing UI chrome) → mode-specific overlay drawing → `render_present`.

### Gotchas

- `blit`/`blit_transparent` compute `src_h` from `src.len() as u32 / src_w` — if the source buffer's length isn't an exact multiple of `src_w`, the last partial row is silently dropped from consideration (integer division truncates), not an error.
- All coordinate math in the fill/box functions uses `saturating_add`/`.min(self.width/height)` to avoid panics on oversized rectangles, but this means a box requested partially or fully outside the terminal bounds is **silently clipped**, not rejected — no assertion will catch a caller passing bad layout coordinates, it'll just look visually wrong.
- `resize()` **always calls `clear()`** — resizing a terminal unconditionally discards its entire contents (not just the newly-added area). This is invoked every frame during a native window drag-resize (see `app::handle_resize`), so partial-frame flicker of a blanked screen during resize is expected behavior, not a bug.

---

## Audio Engine

Two independent backends share the same public API (`AudioEngine::new/play_menu_theme/play_zone_music/play_creature_sfx/stop_music/set_music_volume/set_sfx_volume/set_ambient_volume`) but only the web backend additionally exposes `resume()`. The DSP/composition logic in `audio::synth` and `audio::music` is 100% shared — only the "how do these samples reach speakers" plumbing differs.

### `audio/synth.rs` — Purpose

Low-level, sample-by-sample synthesis primitives: oscillators, an ADSR envelope, a simple delay-based reverb, a one-pole low-pass filter, and small utility functions (MIDI-to-frequency, soft clipping). Everything operates on `f32` samples at a fixed `SAMPLE_RATE = 44100`.

### `audio/synth.rs` — Key types

- `sine(phase)`/`triangle(phase)` — oscillators taking a **phase** already scaled by frequency and time (i.e. callers pass `t * freq`, not `t` and `freq` separately) and internally apply `.fract()` before computing the waveform. The doc comment is explicit about why: for a long-held note, `phase = freq * t` grows large over tens of seconds, and `sin(phase * 2π)` directly would lose precision in `f32` well before that; `.fract()` folds the phase back into `[0, 1)` every call, which is mathematically a no-op (sine is 1-periodic in this parameterization) but keeps the argument to `sin` numerically well-conditioned indefinitely.
- `struct Adsr { attack, decay, sustain, release }` — durations in **seconds** for attack/decay/release, and a `0..1` *level* (not a duration) for sustain. `Adsr::at(t, dur)` is the interesting piece: it takes both the elapsed time `t` since note-start and the note's held `dur` (i.e., "note-off" happens at `t == dur`), and computes envelope level accordingly — including an explicit "what level was it at when the note was released" calculation (`level_at_off`) so that a note released during its attack or decay phase still releases smoothly from wherever it actually was, rather than snapping to the sustain level first. This matters for musically correct-sounding short/staccato notes.
- `struct SimpleReverb` — a single feedback delay line (not multi-tap or diffuse), parameterized by delay time (ms), feedback amount, and wet mix. `process(input)` is called once per sample per channel; `MenuTheme`/`ZoneTheme` each keep **separate left/right `SimpleReverb` instances with slightly different delay times** (e.g. 390ms/440ms) specifically to decorrelate the two channels and produce a wider stereo image rather than mono reverb duplicated to both ears.
- `struct LowPass` — one-pole IIR low-pass, used only on the summed bass voice per theme, to soften/round the low end after all bass notes are mixed together (mixing before filtering, rather than filtering then mixing, avoids doubling filter phase artifacts across simultaneous bass notes).
- `choir(t, freq)` / `organ_string(phase1, phase2)` — hand-built additive-synthesis timbres (weighted harmonic stacks) used respectively for the Necropolis zone's melody voice and all themes' pad voices; not general-purpose, tuned by ear for this project's specific compositions.

### `audio/music.rs` — Purpose

Defines the actual musical content — `MenuTheme`, `ZoneTheme` (parameterized by zone id 0/1/2), and `CreatureSfx` (parameterized by a creature-id byte matching `MonsterKind` ordinals) — as `Iterator<Item = f32>` sample sources, each internally driven by hardcoded note-event tables (`NoteEvent = (start_beat, duration_beats, midi_note, velocity)`).

### `audio/music.rs` — Key types

- `MenuTheme`/`ZoneTheme` — both follow the identical structural pattern: separate note-event `Vec`s for melody/harmony/pad/bass, a loop length in samples (`loop_samples`, computed from BPM × beat count), and a `synthesize_frame()` method that, for the *current sample index modulo loop length*, sums the contribution of every note event whose `[start, start+duration+release]` window contains that time. This is an O(active notes) — actually O(*all* notes in the piece) — computation per sample-frame, not an event-scheduled/pre-mixed approach: every call to `next()` re-scans the entire note list and checks each one's ADSR window. For these compositions (a dozen or so notes per voice) this is cheap, but it does not scale to dense arrangements.
- Both implement `Iterator<Item = f32>` by alternating: `right_channel: bool` tracks whether the next `next()` call should synthesize a fresh stereo frame (when `false`) and cache both channels, or just return the already-computed right channel (when `true`) — i.e. `synthesize_frame()` is only actually invoked on every *other* call to `next()`. This is how a stereo (L, R) pair gets expressed through a `f32`-item iterator that rodio/the web backend then treats as an interleaved stereo stream (`channels() == 2`).
- `CreatureSfx` — much simpler/shorter (0.3–0.5s depending on creature id), a giant `match` on `creature_id` producing an ad-hoc procedural sound per monster (clicks, chirps, growls, etc.), each with a short linear fade-in/out envelope and a fixed stereo pan derived from `sin(creature_id * 0.1)` (deterministic per-creature but not meaningfully spatial — it's a cheap way to make simultaneous SFX from different creatures not phase-cancel identically). `Iterator::next` returns `None` once `total_samples` is exhausted, so — unlike the looping themes — this is a proper finite iterator (`Source::total_duration()` on native correctly reports its length; the two theme types report `None`/infinite).
- Zone-specific parameters (BPM, beat count, reverb character, melody instrument) are chosen per zone: zone 2 (Necropolis) uniquely uses the `choir` timbre and has a second `harmony` voice; zones 0/1 use plain `melody_osc` and no harmony voice at all (`vec![]`).

### Native backend — `audio.rs`

`AudioEngine` (native) owns an `rodio::OutputStream`/`OutputStreamHandle` plus up to three `Option<Sink>` (music/sfx/ambient — though "ambient" is currently plumbed as a volume setting only; there's no method that actually starts ambient playback). `play_menu_theme`/`play_zone_music` each `stop_music()` first (dropping/stopping any prior sink), then create a **new** `Sink` via `Sink::try_new(&handle)` and `.append()` the relevant `Iterator`-as-`Source`. `play_creature_sfx` similarly creates a fresh `Sink` per call and just overwrites `self.sfx_sink` with it — the previous SFX sink, if still playing, is simply dropped from the struct's ownership; the comment in the source is explicit that rodio *may* keep the underlying audio playing to completion via its own internal thread even after the `Sink` handle is dropped, but this isn't something the engine tracks or guarantees — it's rodio's implementation detail, not a designed feature.

`AudioEngine::new()` returns `Option<Self>` — `None` if `OutputStream::try_default()` fails (no audio device). All call sites (`app.rs`, `web.rs`) hold `audio: Option<AudioEngine>` and treat it as optional everywhere (`if let Some(a) = audio.as_mut()`), so **running with no audio device is a fully supported, silent-but-functional mode** — this is deliberate per the module doc comment ("the game should still run without sound").

### Web backend — `web_audio.rs`

`AudioEngine` (web) owns a `web_sys::AudioContext` plus two persistent `GainNode`s (`music_gain`, `sfx_gain`), each connected once to `ctx.destination()` at construction and never reconnected. Rather than streaming, it **pre-renders** each theme's iterator fully into an in-memory `AudioBuffer` (`make_stereo_buffer`, de-interleaving the L/R `f32` stream into two separate channel buffers via `AudioBuffer::copy_to_channel`) and plays that buffer through an `AudioBufferSourceNode` with `set_loop(true)` for music or `false` for one-shot SFX.

- `play_looping_source` caps the pre-render at `SAMPLE_RATE * 180 * 2` samples (3 minutes of stereo) via `.take(max_samples)` — since `MenuTheme`/`ZoneTheme` loop bodies are well under a minute, this cap is never actually hit in practice; it exists as a safety bound against ever calling this with a non-looping/runaway iterator.
- `play_menu_theme`/`play_zone_music` short-circuit if the requested track is **already** the one playing (`self.music_playing == Some(0)` / `Some(zone + 1)`), unlike the native backend, which always stops-and-restarts even if asked to play the same track again. This means repeatedly calling `play_zone_music(gs.zone_music_id())` every frame (which `app.rs` does *not* do — it's called once on zone entry — but is a pattern worth knowing about) behaves differently across platforms: web dedupes and native would audibly restart the track from the beginning each call.
- `AudioEngine::resume(&self)` — calls `self.ctx.resume()`, discarding the result. **This exists specifically to satisfy the browser autoplay policy**: browsers create `AudioContext` in a `suspended` state until a user gesture (click, keydown, etc.) occurs on the page, and any audio scheduled before that resume is silent. `src/web.rs` wires this up once at startup (`start()`, lines ~310–323): it registers a `"click"` listener on the whole document that calls `audio.resume()` on the first click, then `.forget()`s the closure (intentionally leaking it, since it must live for the page's lifetime and there's no natural teardown point). This is finished, working behavior as of this writing, not a workaround pending a fix — if a future contributor sees `AudioContext` staying suspended in some browser, the first thing to check is whether that click listener is still attached and firing (e.g. it won't help if the very first interaction is a keypress rather than a click — there's no `keydown` fallback registered).

### How the audio engines get driven

Every place game logic wants sound, it holds `&mut Option<AudioEngine>` and calls straight into it — there is no queue, event bus, or deferred audio command list. Volume settings (`config.music_volume` etc.) are re-applied every menu-loop iteration (`run_menu` in `app.rs`, `tick_menu` in `web.rs`) rather than only on change, which is cheap (just a gain/volume set) and avoids needing change-detection plumbing for settings.

### Native vs WASM divergence

| Aspect | Native (`audio.rs`) | Web (`web_audio.rs`) |
|---|---|---|
| Backend | `rodio` (`cpal` under the hood) | Web Audio API (`AudioContext`) |
| Playback model | Streams the `Iterator`/`Source` live, sample-by-sample, from a rodio-managed thread | Pre-renders the entire loop into an `AudioBuffer` up front, then lets the browser's native buffer-source node loop it |
| Repeated `play_*` calls for the already-playing track | Always stops and restarts from sample 0 | No-ops if the same track id is already playing |
| Autoplay/user-gesture handling | Not applicable — no OS-level autoplay restriction | Requires `resume()` after a user gesture or the `AudioContext` stays `suspended` and produces no sound |
| Ambient sink | `ambient_sink: Option<Sink>` field exists but nothing ever assigns to it | No ambient sink/source object exists at all — only `set_ambient_volume` stores a number |
| Failure mode | `AudioEngine::new()` returns `None` if no output device; game proceeds silently | `AudioEngine::new()` returns `None` if `AudioContext::new()`/gain node setup fails (e.g. disallowed before user gesture in some browsers, or `web_sys` binding failure) |

### Gotchas (audio, both backends)

- **Neither backend actually implements ambient audio playback** — `ambient_sink`/`ambient_volume` (native) and `ambient_volume` (web) are pure plumbing for a feature (`set_ambient_volume`) that has no corresponding "play ambient sound" method. Anyone wiring up an ambient-loop feature needs to add the actual play/stop methods, not just assume the volume control means something is already playing.
- On native, calling `play_creature_sfx` rapidly (e.g. multiple monsters attacking the same frame) creates a new `Sink` each time and only the **last** one is retained in `self.sfx_sink`; earlier ones become detached from the struct but may continue playing via rodio's own thread — this is not a leak exactly (rodio owns them), but it does mean `AudioEngine` cannot stop or query in-flight SFX once superseded.
- Volume fields are stored as `u8` (0–100) and converted to `f32` (`/100.0`) at every set call — there's no smoothing/ramping of volume changes on either backend, so a slider dragged quickly can produce an audible zipper/stepping artifact, especially on web where `GainNode.gain.setValue` is an instantaneous jump rather than a scheduled ramp (`linearRampToValueAtTime` is not used).
- The music note-event tables in `music.rs` are **not data-driven** — adding a new zone theme means writing a new Rust function returning `Vec<NoteEvent>` and extending the `match zone { ... }` arms in `ZoneTheme::new`, `synthesize_frame`'s choir-vs-plain-oscillator branch (currently hardcoded to `self.zone == 2`), and the reverb-character table. There's no external song format to edit.

---

## Window / Presentation Layer

### Purpose

`Window` (two implementations, one exported name) is the platform-facing half of the engine: it owns the actual OS window or browser canvas, pumps the platform event loop, translates raw platform key events into the engine's `input::Event` type, and presents a finished `Renderer` framebuffer to the screen. `src/app.rs` and `src/web.rs` only ever see the shared `Window` API: `new`, `is_running`, `grid_size`, `present`, `poll_events`.

### `window.rs` (native) — Key types

- `struct GfxState { window: Arc<WinitWindow>, _context, surface }` — wraps a `winit` window plus a `softbuffer` software-rendering context/surface pinned to it. `_context` is held only to keep the softbuffer context alive for as long as the surface exists (never read directly, hence the underscore) — dropping it would invalidate the surface.
- `struct Window { event_loop, gfx: Option<GfxState>, running, pending_events, modifiers, grid_width, grid_height, scale, title }` — `gfx` is `Option` because window/surface creation is deferred until winit's `resumed()` callback fires (required by winit's lifecycle model — a window cannot be created eagerly outside an active event loop callback). `grid_width`/`grid_height` here are **live, mutable** — they get updated in place whenever a resize is detected (see below), unlike `Terminal`'s/`Renderer`'s own width/height fields, which only change when explicitly told to via `resize()`.
- `struct EventCollector` — a short-lived `ApplicationHandler` implementation constructed fresh on every `pump()` call, borrowing mutable references into the `Window`'s own fields. This is the bridge between winit's callback-based `ApplicationHandler` trait and the engine's pull-based `poll_events()` API: winit calls `resumed()`/`window_event()` synchronously during `pump_app_events`, and `EventCollector` just accumulates results (`close_requested`, `new_size`, pushed `Event`s) into the outer `Window`'s storage for the caller to retrieve afterward.

### `window.rs` (native) — How it's used

- `Window::new()` constructs the `EventLoop` and then **immediately pumps up to 10 times (50ms each, so up to 500ms)** specifically to force winit's `resumed()` callback to fire and create the actual OS window/surface before returning — without this, the caller would get a `Window` whose `gfx` is still `None` and nothing would ever appear on screen until the first natural `poll_events` call much later. This loop breaks early as soon as `gfx.is_some()`.
- `present(renderer)`: reads the window's **current physical inner size** (not the renderer's own pixel dimensions) and resizes the `softbuffer::Surface` to match every single frame (`gfx.surface.resize(...)` unconditionally, not only on detected size change). It clears the whole surface buffer to black first, then blits the min-overlap rectangle between the renderer's pixel buffer and the actual surface size. This black-fill-then-blit approach is what handles DPI-scaling/size-mismatch cases where the physical window is larger than what the renderer actually produced — rather than stretching or centering the image, unused screen area is simply left black at the bottom/right.
- `pump(timeout)`: runs `event_loop.pump_app_events`, then separately handles any detected resize — it converts the winit `WindowEvent::Resized` **physical** pixel size into **logical** pixels using `window.scale_factor()` (so a window resize is measured in DPI-independent units before being converted to a grid cell count), divides by `CELL_W * scale`/`CELL_H * scale` to get a candidate new grid size, and only actually emits `Event::Resize(new_w, new_h)` if the computed grid size differs from the currently stored one **and** both dimensions are nonzero. `self.grid_width`/`self.grid_height` are updated immediately at this point (inside `pump`, before the event is even returned to the caller) — so `window.grid_size()` reflects the new size right away even before `app.rs` processes the `Resize` event and calls `terminal.resize`/`renderer.resize` to match.
- `poll_events(timeout_ms)`: if there are already-queued `pending_events` (from a previous pump that found events but the caller hadn't drained them, which practically shouldn't happen given the call pattern, but is defensively handled), returns those immediately without pumping again; otherwise pumps with the requested timeout and returns whatever accumulated.

### `web_window.rs` (wasm) — Key types

- `struct Window { canvas, ctx: CanvasRenderingContext2d, running, events: Rc<RefCell<Vec<Event>>>, grid_width, grid_height, scale, rgba_buf, _closures }` — no event loop object at all (the browser's own event loop drives everything via `requestAnimationFrame`, external to this struct — see `web.rs`). `events` is an `Rc<RefCell<...>>` specifically because it's shared with a JS closure registered as a `keydown` listener — the closure needs to push into the same queue this struct later drains, and Rust's ownership model requires the shared-mutable-cell pattern to let both the closure and the struct hold a handle to it.
- `_closures: Vec<Closure<dyn FnMut(KeyboardEvent)>>` — held only to keep the `wasm_bindgen::Closure` (and therefore its underlying JS function) alive for as long as the `Window` lives; if dropped, the JS-side event listener would start calling into freed/invalid memory. The underscore signals it's never read, only kept alive.
- `rgba_buf: Vec<u8>` — a persistent scratch buffer reused every `present()` call to avoid reallocating a fresh RGBA byte array every frame; only resized when the pixel count actually changes.

### `web_window.rs` (wasm) — How it's used

- `Window::new()` looks for an existing `<canvas id="game-canvas">` in the page (so the hosting HTML can pre-place the canvas, e.g. for styling/layout reasons) and creates one only if absent, appending it directly to `<body>`. It sets the canvas's **intrinsic** pixel dimensions (`canvas.set_width/height`) to the computed `grid × CELL × scale` size, then separately sets CSS `width: 100%; height: 100%; object-fit: contain` so the canvas visually scales to fill whatever space the page gives it while preserving aspect ratio — the actual pixel buffer resolution and the on-screen display size are two independent things here.
- `ctx.set_image_smoothing_enabled(false)` plus `image-rendering: pixelated` in CSS together ensure the browser doesn't blur/interpolate when the canvas is scaled up by CSS — critical for a crisp pixel-art look.
- The keyboard listener is attached to `document`, not the canvas, specifically (per the inline comment) so keys still work when the page is embedded in an iframe context like itch.io, where the canvas itself might not reliably hold focus. `ke.prevent_default()` is called unconditionally on every keydown to stop the browser from doing default things with, e.g., arrow keys (page scroll) or Tab (focus change) — this also means the game **cannot** be used simultaneously with browser keyboard shortcuts that overlap its bindings while the page has focus. `ke.repeat()` events (OS key-repeat while held) are explicitly filtered out — only the initial keydown produces an `Event`.
- `present(renderer)`: converts the renderer's packed `0x00RRGGBB` pixels into a separate `Uint8ClampedArray`-backed RGBA buffer (reused via `rgba_buf`), always writes alpha = 255, resizes the canvas element's intrinsic dimensions if they don't already match the renderer's output size, wraps the buffer in a `web_sys::ImageData`, and calls `ctx.put_image_data(...)`. This is a full-frame `putImageData` every single frame — no dirty-rectangle tracking.
- `poll_events(_timeout_ms)`: the `timeout_ms` parameter is **accepted but entirely ignored** — it just drains whatever's in the shared `events` queue immediately and returns. This is fine because the web build's "polling" is inherently non-blocking (driven per-`requestAnimationFrame`-tick by `web.rs`), but it means passing a nonzero timeout here (as native-shared code paths sometimes do, e.g. `window.poll_events(50)` in some of the shared `app.rs` functions) has zero effect on web — timing is entirely governed by the browser's rAF cadence instead.

### Native vs WASM divergence (Window)

This is the layer with the most platform divergence in the whole engine:

- **Resize handling**: Native actively detects OS window resizes, recomputes a new grid size accounting for DPI scale factor, and emits `Event::Resize` so the rest of the app can call `terminal.resize`/`renderer.resize`/`viewport.resize`. **The web backend never emits `Event::Resize` at all** — there is no browser resize listener anywhere in `web_window.rs`. The canvas's internal pixel resolution is fixed at whatever grid/scale it was constructed with; visual scaling to fit the browser window/page is handled entirely by CSS (`width: 100%; object-fit: contain`), which means the web build's terminal grid dimensions are effectively fixed for the whole session (`DEFAULT_GRID_W`/`DEFAULT_GRID_H` from `app.rs`) regardless of actual browser window size. A contributor expecting resize-driven relayout (e.g. a responsive terminal grid) to work on web will find it silently doesn't — the `Event::Resize` arms present throughout `app.rs`/`web.rs` are simply dead code on the wasm target.
- **Rendering backend**: native blits raw packed pixels into a `softbuffer` surface (a thin CPU-side framebuffer backed by the OS's native windowing surface); web converts to RGBA and hands a full `ImageData` to a 2D canvas context every frame. Both are effectively "manual pixel copy," but native's path avoids the extra RGBA conversion/allocation-reuse step web needs.
- **Input plumbing**: native uses winit's typed keyboard events plus explicit `ModifiersState` tracking updated via a distinct `ModifiersChanged` event; web reads modifier flags directly off each individual `KeyboardEvent` (`shift_key()`/`ctrl_key()`/`alt_key()`), so there's no equivalent persistent "current modifier state" object on web — it's implicitly always current per-event.
- **Event loop ownership**: native's `Window` owns and drives its own `winit::EventLoop` internally (`pump_app_events` called from inside `poll_events`/`present`); web's `Window` owns no loop at all — the browser's `requestAnimationFrame`, driven externally by `web.rs::start()`, is what calls into `App::tick()` which calls `Window::poll_events`/`present`. This means on web, if nothing calls `tick()` (e.g. a bug stalls the rAF chain), no input is ever drained, whereas native's `poll_events(timeout)` will actively block up to `timeout_ms` pumping the OS event loop even if the caller does nothing else.
- **Window icon**: native embeds and sets a `.ico` window icon (`nomoredungeons.ico`, loaded via the `image` crate) at window creation; there is no equivalent concept exposed on web (favicon is an HTML page-level concern, not touched by this code at all).
- **Startup robustness**: native's `Window::new` retries pumping for up to 500ms to guarantee `gfx` is populated before returning, and virtually every fallible platform call in `resumed()` (`create_window`, `softbuffer::Context::new`, `Surface::new`) fails silently by just `return`ing from the callback, leaving `self.gfx == None` — **there is no error path surfaced to the caller if window/surface creation fails**; `Window::new` will return `Ok(Self { gfx: None, .. })` and the game will proceed with a `Window` that never presents anything, with no panic, log, or error of any kind. This is arguably the single most dangerous silent-failure gotcha in the whole engine layer.

### Gotchas (Window, both platforms)

- Because `EventCollector` is reconstructed fresh on every `pump()` call and borrows the `Window`'s fields mutably, there's no persistent per-window event-handler state beyond what's stored directly on `Window` itself (`modifiers`, `grid_width/height`) — any future feature needing to remember something across events (e.g. double-click detection, drag state) has nowhere natural to live except new fields on `Window` threaded through `EventCollector` the same way.
- `grid_size()` on native can reflect a size that the rest of the app (`Terminal`/`Renderer`/`Viewport`) hasn't caught up to yet, if a resize was just detected during `pump()` but the corresponding `Event::Resize` hasn't been processed by the caller yet (it's returned in the same `poll_events()` batch, but only *after* the internal state already changed) — code that calls `window.grid_size()` directly instead of tracking its own copy of the grid dimensions from `Event::Resize` could see a value that's inconsistent with `terminal.width()/height()` for one frame.
- Native's minimum window size is hardcoded to a 60×24 cell grid (`min_lw`/`min_lh` in `resumed()`) regardless of what `grid_w`/`grid_h` were actually requested — if the app is ever launched with a smaller default grid than 60×24, the OS-enforced minimum window size would be larger than the initial content, though in practice `DEFAULT_GRID_W/H` (90×36) already exceed the minimum.

---

## Input Layer (`src/input/`)

### Purpose

Normalizes two structurally different platform key-event APIs (winit's `KeyEvent`+`ModifiersState`, and the DOM's `KeyboardEvent`) into one small, platform-independent `Event`/`Key` vocabulary that all game logic consumes, plus a rebindable action-mapping layer (`KeyMap`/`Action`) that currently exists but is **not wired into the running game** (see below). As of 2026-08-27 this module also owns gamepad input (`gamepad.rs`) — see the dedicated subsection below; it reuses the exact same `Event`/`Key` vocabulary rather than adding a parallel input type.

### Key types (`event.rs`)

- `enum Event { Key(KeyEvent), Resize(u32, u32), None }` — the top-level unit returned from `Window::poll_events`. `Event::None` is defined but, looking at both `poll_events` implementations, is never actually constructed/returned by either backend — both simply return an empty `Vec<Event>` when there's nothing to report, rather than a vec containing `Event::None`. It appears to be included for API completeness/future use (or dead code) rather than something call sites need to currently handle, though `app.rs`'s `match` arms do include a `Event::None => {}` catch-all defensively.
- `struct KeyEvent { key: Key, shift, ctrl, alt }` — modifier flags are captured **at key-press time** as plain booleans, not as a live-queryable modifier state; there is intentionally no `meta`/`super`/Windows-key flag.
- `enum Key` — a closed, logical key set (`Char(char)`, named keys like `Enter`/`Escape`/arrows/`F(u8)` for function keys 1–12, `Unknown` as a catch-all). Notably **absent**: any Ctrl/Shift/Alt-as-`Key` variants (they're only ever available as `KeyEvent` modifier flags, never as a pressable `Key` themselves — pressing bare Shift produces no event at all on either platform since it isn't in either conversion function's match arms), and no mouse-related variants anywhere in this enum — there is still no mouse input path anywhere in `src/input/` or either `Window` implementation, but this is **no longer a keyboard-only engine**: `gamepad.rs` (below) drives the same `Key` vocabulary from a controller.
- `convert_winit_key`/`convert_web_key` — both **normalize alphabetic characters to lowercase** (`ch.to_ascii_lowercase()`) before producing `Key::Char`, specifically so Shift/CapsLock don't fragment key bindings (i.e. `Key::Char('w')` is what you get whether or not Shift is held — the actual "was shift held" fact is still available separately via `KeyEvent.shift` for bindings that care, like `Ctrl+S` for save). This means **`Key::Char` alone cannot distinguish `'a'` from `'A'`** — any binding needing shifted-symbol distinction must combine `Key::Char` with the `shift` flag rather than expecting a different `Key` variant.

### Key types (`keymap.rs`)

- `enum Action` — a fixed set of semantic game actions (`MoveNorth`..`MoveSouthEast`, `Confirm`, `Cancel`, `Wait`, `Interact`, `Inventory`, various `Menu*`/`Tab`/`Scroll*` UI actions, `Pause`, `Quit`, plus `Custom(String)` as an escape hatch for game-specific actions not anticipated by this fixed list).
- `struct KeyMap { bindings: HashMap<Key, Action> }` — a straightforward `Key → Action` table. `KeyMap::roguelike_default()` builds a hardcoded WASD + arrow-keys + vi-style-diagonal (`y/u/b/n`) + common-action (`Enter`→Confirm, `Escape`→Cancel, `Space`→Wait, etc.) default binding set. Note the binding is purely on `Key`, **not** `(Key, modifier_state)` despite the module doc comment's claim ("Maps (Key, modifier_state) to game Actions") — modifiers are not part of the `HashMap` key at all; only `Key` is hashed/looked-up. This doc-comment-vs-implementation mismatch is worth flagging to a future contributor relying on the comment rather than the code.

### How it's used

**`KeyMap`/`Action` are currently unused dead code from the perspective of the actual running game** — grepping `app.rs`/`web.rs`, all key handling is done by matching directly on `Key` variants and `KeyEvent.ctrl`/`.shift` flags inline (e.g. `Key::Char('w') | Key::Up => try_move(gs, 0, -1)`, `Key::Char('s') if ke.ctrl => ...` for save), not by resolving through a `KeyMap`. `KeyMap` is exported from `input::mod` and presumably intended as the foundation for a future rebindable-controls feature, but as of this writing nothing constructs or calls `KeyMap::resolve` anywhere in `app.rs`/`web.rs`/`game/`. A contributor implementing rebindable controls would need to actually route `handle_game_key` (and the analogous menu/chargen handlers) through a `KeyMap` lookup — the type exists, the wiring does not.

The actual flow: `Window::poll_events()` (either backend) returns a `Vec<Event>`; `app.rs`/`web.rs` iterate it, pull out `Event::Key(ke)`, and pass `&ke` into mode-specific handlers (`handle_game_key`, `menu.handle_event`, `chargen.handle_event`) that pattern-match on `ke.key` and the modifier booleans directly.

### Gamepad (`gamepad.rs`, added 2026-08-27)

**Purpose.** Lets a controller drive the exact same code every keyboard binding already goes through, by translating gamepad input into synthetic `Event::Key`s rather than adding a second, parallel input pipeline. `GameMode`/`MenuState`/`ChargenState` handlers never know or care whether a `Key::Up` came from an arrow key or a D-pad — the translation happens once, in this module, before any event reaches them.

**Backend.** [`gilrs`](https://crates.io/crates/gilrs) (`0.11`), added as a dependency for *both* targets:
- Native (`target.'cfg(not(target_arch = "wasm32"))'`): talks to XInput/RawInput on Windows, evdev+udev on Linux/BSD, IOKit on macOS. The Linux backend needs `pkg-config` and `libudev` development headers (`libudev-dev` on Debian/Ubuntu) present **on the machine building the binary** — this is a build-time dependency, not a runtime one; a machine that only *runs* the compiled binary needs nothing extra (udev itself ships with essentially every Linux desktop distro, including SteamOS on the Steam Deck). See `docs/BUILD_AND_RUN.md`.
- Wasm32 (`target.'cfg(target_arch = "wasm32"))'`): gilrs auto-detects the target and backs onto the browser's Gamepad API (`navigator.getGamepads()`) via `web-sys`, with **no extra Cargo feature flags needed** — plain `gilrs = "0.11"` in both `[target...dependencies]` blocks resolves correctly for both. (An earlier version of gilrs's own docs mentioned a `wasm-bindgen` feature flag for this; that feature does not exist on `0.11.2` — the wasm backend is unconditional, and passing that feature name is a hard `cargo` resolution error. Don't reintroduce it.)

**`GamepadInput`** (`gamepad.rs`) owns one `gilrs::Gilrs` instance and a small "currently-held direction" state machine:
- `GamepadInput::new() -> Option<Self>` — `None` only if the platform truly has no input backend at all (rare); every caller treats this as "no gamepad," not a hard error, and the game plays fine keyboard-only.
- `GamepadInput::poll(&mut self, out: &mut Vec<Event>)` — called once per frame, from the exact same call sites that call `Window::poll_events`, via a small `poll_all_events(window, gamepad, timeout)` helper duplicated once per platform (`app.rs` and `web.rs` each have their own — consistent with this codebase's existing native/web duplication, see `docs/APP_AND_MAIN_LOOP.md`) that merges the keyboard and gamepad event lists into one `Vec<Event>` before dispatch.
- **Discrete buttons** (face buttons, bumpers, triggers, Select/Start) are event-driven off `gilrs::EventType::ButtonPressed` — one key event per press, deliberately *not* using `ButtonRepeated`, so holding e.g. the attack button down doesn't spam repeated attacks the way holding a keyboard key with OS repeat technically could.
- **Directions** (D-pad + both analog sticks) are polled as *state*, not events, every frame, and driven through a small frame-counted auto-repeat timer (`REPEAT_DELAY_FRAMES` / `REPEAT_INTERVAL_FRAMES`) mimicking a keyboard's OS-level key-repeat feel — deliberately frame-counted rather than wall-clock-timed, matching how the animation system already paces itself off frame count rather than a separate timer (see `docs/UI_AND_MENUS.md` §5). D-pad wins over the sticks whenever pressed; between the two sticks, whichever is deflected further wins; a stick's raw value is reduced to one of the 4 cardinal `Key` directions by picking its dominant axis (the game has no single-keypress diagonal movement to map a true diagonal onto).

**Button → key mapping** (`button_to_key` in `gamepad.rs`; kept in lockstep with the two in-game controls references, `game::draw::draw_controls_guide` and `menu::draw::draw_controls_tab`):

| Gamepad | Key | Notes |
|---|---|---|
| D-Pad / either stick | Up/Down/Left/Right | Also drives menu/chargen/inventory-cursor navigation, same as arrows |
| South (Xbox A / PS ✕) | `F` | Attack |
| West (Xbox X / PS □) | `E` | Interact / descend stairs |
| North (Xbox Y / PS △) | Enter | Confirm — equip, fire, advance dialogue, etc. |
| East (Xbox B / PS ○) | Escape | Cancel / back |
| Left bumper | `Q` | Weapon special |
| Right bumper | `I` | Inventory |
| Left trigger | Tab | Switch panel/tab |
| Right trigger | `C` | Character sheet |
| Select/Back | `V` | Visible-enemies list |
| Start | `G` | Controls guide |

Gilrs already normalizes face-button *position* (not the printed label) across brands, so `Button::South` is correct whether the physical pad prints "A" (Xbox/Steam Deck), "✕" (PlayStation), or "B" (a Switch-style layout) — one mapping table covers all of them. Only a generic layout is assumed (4 face buttons, 2 bumpers, 2 triggers, 2 small "special" buttons, D-pad, both sticks); nothing depends on a specific controller's extra inputs (paddles, touchpad, gyro, etc.).

**Not mapped to any gamepad input** (keyboard-only): `.`/Space (wait a turn), `X` in the inventory (drop item), `Ctrl+S` (open the save-slot picker directly — "Save & Quit" from the `Escape` → `ConfirmQuit` flow is reachable via East+North, so saving isn't actually unreachable, just this one direct shortcut), `F1` (toggle CRT filter), and `PgUp`/`PgDn` (scroll the message log). These were left keyboard-only by design rather than omission — see the task history for why (a generic 10-button-plus-sticks pad was the explicit scope, not full parity with every keyboard shortcut).

**Browser caveat (wasm32 only):** the Gamepad API only reports a controller after the browser has seen at least one input from it since the page loaded (a platform/spec quirk, not something this code can work around) — a player plugging in a controller after the page is already open typically needs to press any button on it once before `gilrs`'s wasm backend will see it as connected.

### Native vs WASM divergence (Input)

- Function name differs (`convert_winit_key` vs `convert_web_key`) and is conditionally exported — `input::mod` only exposes whichever one matches the current target, so code cannot accidentally call the wrong platform's converter; it simply wouldn't compile.
- Key-repeat filtering happens at different layers: native filters on `is_synthetic: false` plus `ElementState::Pressed` in the winit event match (in `window.rs`, not `event.rs`) — it doesn't appear to filter OS key-repeat explicitly, relying on winit's own semantics for repeat delivery via `KeyboardInput` events (multiple `Pressed` events do fire on OS repeat unless winit suppresses them) — while web explicitly checks `ke.repeat()` and discards repeat events in `web_window.rs`. In practice this means the two backends may behave differently for held keys unless winit's repeat behavior happens to match; worth verifying manually if "holding a movement key" behavior ever needs to be consistent cross-platform.
- Named-key coverage differs slightly in what maps to `Unknown`/`None`: `convert_winit_key` returns `None` (event dropped) if the resulting `Key` is `Unknown`; `convert_web_key` returns `None` directly from its `match` for any unrecognized single/multi-character key string, without an intermediate `Unknown` `Key` value ever being constructed. Functionally equivalent, but the code shape differs.

### Gotchas (Input)

- Because modifier normalization lowercases letters, **there is no way to bind a movement/action key that requires Shift as part of the base key identity** (e.g. binding `Shift+W` differently from `W`) without writing custom logic that inspects `ke.shift` explicitly alongside `ke.key` — the existing `Ctrl+S`/`Ctrl+I`/`Ctrl+E`/`Ctrl+G` bindings in `app.rs`'s `handle_game_key` are exactly this pattern (`Key::Char('s') if ke.ctrl => ...`), and any new modifier-gated binding needs to follow the same manual-guard convention rather than relying on `KeyMap`.
- `Key::F(u8)` only goes up to F12 in both converters (matching the named keys winit/the DOM actually define) — there's no path for F13+ even if a keyboard/browser reports it; it would fall through to `Unknown`/`None` and the event is dropped entirely.
- Because `KeyMap` is unused, its existence can mislead a reader into thinking key rebinding is already implemented somewhere in the settings/config UI — it is not; `Config` (`game::config`, outside this layer) only stores volume/CRT settings, no key bindings.

---

## Cross-Cutting: The Per-Frame Call Sequence

Since this layer's pieces are only meaningful in how they compose, here is the concrete sequence both entry points follow (native in `app.rs::run_game`, web in `web.rs::App::tick_game` — structurally identical, just inverted control: native pulls in a `while` loop, web gets pushed by `requestAnimationFrame`):

1. **Animation/projectile pre-empt**: if a non-interactive animation or projectile is mid-flight, skip input handling entirely for this frame — just tick the animation state, render, drain (and mostly discard except `Resize`) events, and return early. This is why animations play at whatever cadence the frame loop runs, not on a separate timer.
2. **Input**: `window.poll_events(timeout_ms)` (native passes a real timeout like 30/50ms to throttle CPU when idle; web always passes effectively-ignored `0` since rAF paces things externally).
3. For each event: `Event::Resize` → `app::handle_resize` (calls `terminal.resize`, `renderer.resize`, recomputes `GameLayout`, `viewport.resize`) — reachable only on native, since web never emits `Resize`. `Event::Key` → dispatch into the mode-specific handler (`handle_game_key` or menu/chargen equivalents), which may advance `gs.turn` and trigger `enemy_turn`/death handling.
4. **World update**: recompute FOV (`gs.game_map.compute_fov`) and recenter the viewport (`viewport.center_on_clamped`) based on any movement that just happened.
5. **Render**: `app::render_frame` — clears the terminal, blits the map, overlays FOV/entities/effects/UI panels (all via `Terminal` primitives), then calls `render_present`, which does `renderer.render(terminal)` → optional `update_crt_params`+`apply_crt` → `window.present(renderer)`.

Audio is driven out-of-band from this per-frame sequence — `play_zone_music`/`play_menu_theme`/`play_creature_sfx` are called at specific game-logic trigger points (zone entry, menu entry, an attack landing), not once per frame, and volume settings are re-applied once per menu-loop iteration rather than per game-frame.
