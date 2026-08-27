/// Web entry point: drives the game loop via requestAnimationFrame.
///
/// All game logic is shared with the native path through `crate::app`.

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

use crate::app::{self, GameLayout, DEFAULT_GRID_H, DEFAULT_GRID_W, SCALE};
use crate::engine::{AudioEngine, Renderer, Terminal, Viewport, Window};
use crate::game::animation;
use crate::game::chargen::data::Character;
use crate::game::chargen::{draw_chargen, ChargenResult, ChargenState};
use crate::game::config::Config;
use crate::game::discord::GameDiscord;
use crate::game::dungeon::DungeonZone;
use crate::game::menu::{draw_menu, MenuResult, MenuState};
use crate::game::rng::Rng;
use crate::game::save::{self, SaveData};
use crate::game::state::{GameMode, GameState};
use crate::input::{Event, GamepadInput};

/// Poll both the window's native events and the gamepad (if the browser
/// reports one — see `input::gamepad`), merging them into one list. Mirrors
/// `app::poll_all_events`; kept as its own small copy here rather than
/// shared, consistent with how the rest of this file already duplicates the
/// native loop's shape instead of abstracting across the two platforms.
fn poll_all_events(window: &mut Window, gamepad: &mut Option<GamepadInput>, timeout_ms: u64) -> Vec<Event> {
    let mut events = window.poll_events(timeout_ms);
    if let Some(g) = gamepad {
        g.poll(&mut events);
    }
    events
}

// ── App state machine ──

enum Phase {
    Menu(MenuState),
    Chargen(ChargenState),
    Game {
        gs: GameState,
        layout: GameLayout,
        viewport: Viewport,
        character: Character,
        current_zone: DungeonZone,
    },
}

struct App {
    window: Window,
    terminal: Terminal,
    renderer: Renderer,
    config: Config,
    audio: Option<AudioEngine>,
    discord: GameDiscord,
    phase: Phase,
    /// `None` if the browser's Gamepad API isn't available at all — the
    /// game plays fine keyboard-only in that case.
    gamepad: Option<GamepadInput>,
}

impl App {
    fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let window = Window::new("No More Dungeons", DEFAULT_GRID_W, DEFAULT_GRID_H, SCALE)?;
        let (gw, gh) = window.grid_size();
        let terminal = Terminal::new(gw, gh);
        let renderer = Renderer::new(gw, gh, SCALE);
        let config = Config::load();
        crate::game::i18n::set_language(config.language);
        let audio = AudioEngine::new();
        let mut discord = GameDiscord::new();
        discord.set_menu();

        let gamepad = GamepadInput::new();

        Ok(Self {
            window,
            terminal,
            renderer,
            config,
            audio,
            discord,
            phase: Phase::Menu(MenuState::new()),
            gamepad,
        })
    }

    /// Process one frame: drain events, update, render, present.
    fn tick(&mut self) {
        if !self.window.is_running() {
            return;
        }

        // Use an integer tag to avoid borrowing self.phase while calling &mut self methods.
        let phase_tag = match &self.phase {
            Phase::Menu(_) => 0,
            Phase::Chargen(_) => 1,
            Phase::Game { .. } => 2,
        };
        match phase_tag {
            0 => self.tick_menu(),
            1 => self.tick_chargen(),
            _ => self.tick_game(),
        }
    }

    fn tick_menu(&mut self) {
        let Phase::Menu(ref mut menu) = self.phase else { return };
        if let Some(a) = self.audio.as_mut() {
            a.set_music_volume(self.config.music_volume);
            a.play_menu_theme();
        }

        draw_menu(&mut self.terminal, menu, &self.config);
        let _ = app::render_present(
            &mut self.terminal,
            &mut self.renderer,
            &mut self.window,
            &self.config,
        );

        let events = poll_all_events(&mut self.window, &mut self.gamepad, 0);
        for event in events {
            if let Event::Resize(w, h) = &event {
                self.terminal.resize(*w, *h);
                self.renderer.resize(*w, *h);
                continue;
            }
            if let Some(result) = menu.handle_event(&event, &mut self.config) {
                self.config.save();
                if let Some(a) = self.audio.as_mut() {
                    a.stop_music();
                }
                match result {
                    MenuResult::Play => {
                        self.phase = Phase::Chargen(ChargenState::new());
                        return;
                    }
                    MenuResult::LoadGame(slot) => {
                        if let Ok(Some(save_data)) = save::load_game(slot) {
                            let character = save_data.character.clone();
                            self.start_game(&character, Some((slot, save_data)));
                        }
                        return;
                    }
                    MenuResult::Quit => return,
                }
            }
        }
    }

    fn tick_chargen(&mut self) {
        let Phase::Chargen(ref mut chargen) = self.phase else { return };
        draw_chargen(&mut self.terminal, chargen);
        let _ = app::render_present(
            &mut self.terminal,
            &mut self.renderer,
            &mut self.window,
            &self.config,
        );

        let events = poll_all_events(&mut self.window, &mut self.gamepad, 0);
        for event in events {
            if let Event::Resize(w, h) = &event {
                self.terminal.resize(*w, *h);
                self.renderer.resize(*w, *h);
                continue;
            }
            if let Some(result) = chargen.handle_event(&event) {
                match result {
                    ChargenResult::Done(character) => {
                        self.start_game(&character, None);
                        return;
                    }
                    ChargenResult::Cancel => {
                        self.phase = Phase::Menu(MenuState::new());
                        return;
                    }
                }
            }
        }
    }

    fn start_game(&mut self, character: &Character, loaded: Option<(usize, SaveData)>) {
        let (gw, gh) = self.window.grid_size();
        let layout = GameLayout::from_grid(gw, gh);
        let viewport = Viewport::new(layout.map_w, layout.map_h);
        let character = character.clone();

        let mut gs = if let Some((slot, save)) = loaded {
            let mut gs = GameState::from_save(save);
            gs.active_slot = slot;
            gs
        } else {
            GameState::new(&character, Rng::from_time())
        };

        let zone = DungeonZone::from_floor(gs.floor);
        gs.animations.push(animation::zone_transition(zone.name()));
        self.discord.set_in_game(zone.name(), gs.floor as i32, gs.level as i32, gs.hp, gs.max_hp);

        if let Some(a) = self.audio.as_mut() {
            a.play_zone_music(gs.zone_music_id());
        }

        self.phase = Phase::Game {
            gs,
            layout,
            viewport,
            character,
            current_zone: zone,
        };
    }

    fn tick_game(&mut self) {
        // Destructure self.phase temporarily - we need split borrows.
        // Use a let-else to pattern match the game phase.
        let Phase::Game {
            ref mut gs,
            ref mut layout,
            ref mut viewport,
            ref mut character,
            ref mut current_zone,
        } = self.phase
        else {
            return;
        };

        // ── Animation tick ──
        if gs.animations.is_playing() {
            gs.animations.tick();
            let _ = app::render_frame(
                &mut self.terminal, &mut self.renderer, &mut self.window,
                &self.config, layout, viewport, gs, character, None,
            );
            let events = poll_all_events(&mut self.window, &mut self.gamepad, 0);
            for event in events {
                if let Event::Resize(w, h) = event {
                    app::handle_resize(layout, viewport, &mut self.terminal, &mut self.renderer, w, h);
                }
            }
            return;
        }

        // ── Projectile animation tick ──
        if gs.projectile.animating {
            app::tick_projectile(gs, character, &mut self.discord, &mut self.audio);
            let _ = app::render_frame(
                &mut self.terminal, &mut self.renderer, &mut self.window,
                &self.config, layout, viewport, gs, character, None,
            );
            let events = poll_all_events(&mut self.window, &mut self.gamepad, 0);
            for event in events {
                if let Event::Resize(w, h) = event {
                    app::handle_resize(layout, viewport, &mut self.terminal, &mut self.renderer, w, h);
                }
            }
            return;
        }

        // ── Input ──
        let events = poll_all_events(&mut self.window, &mut self.gamepad, 0);
        let mut should_exit = false;
        for event in events {
            match event {
                Event::Resize(w, h) => {
                    app::handle_resize(layout, viewport, &mut self.terminal, &mut self.renderer, w, h);
                }
                Event::Key(ke) => {
                    should_exit = app::handle_game_key(
                        &ke, gs, character, current_zone,
                        &mut self.discord, &mut self.audio, &mut self.config,
                    );
                }
                Event::None => {}
            }
        }

        gs.game_map.compute_fov(gs.player_x, gs.player_y, 10 + character.stats.perception as i32);
        viewport.center_on_clamped(gs.player_x, gs.player_y, gs.game_map.width, gs.game_map.height);

        let melee_grid = if gs.mode == GameMode::MeleeGrid {
            Some((gs.melee_cursor_x, gs.melee_cursor_y, gs.melee_range))
        } else {
            None
        };
        let _ = app::render_frame(
            &mut self.terminal, &mut self.renderer, &mut self.window,
            &self.config, layout, viewport, gs, character, melee_grid,
        );

        if should_exit {
            self.discord.set_menu();
            self.phase = Phase::Menu(MenuState::new());
            if let Some(a) = self.audio.as_mut() {
                a.stop_music();
            }
        }
    }
}

// ── requestAnimationFrame loop ──

fn request_animation_frame(f: &Closure<dyn FnMut()>) {
    web_sys::window()
        .unwrap()
        .request_animation_frame(f.as_ref().unchecked_ref())
        .unwrap();
}

/// Entry point for the web build.
#[wasm_bindgen(start)]
pub fn start() {
    // Set up a panic hook so panics show in the browser console.
    std::panic::set_hook(Box::new(|info| {
        web_sys::console::error_1(&format!("{}", info).into());
    }));

    let app = match App::new() {
        Ok(a) => Rc::new(RefCell::new(a)),
        Err(e) => {
            web_sys::console::error_1(&format!("Failed to start: {}", e).into());
            return;
        }
    };

    // Resume AudioContext on first user interaction (browser policy).
    {
        let app_clone = app.clone();
        let onclick = Closure::<dyn FnMut()>::new(move || {
            if let Some(a) = app_clone.borrow().audio.as_ref() {
                a.resume();
            }
        });
        let _ = web_sys::window().unwrap().add_event_listener_with_callback(
            "click",
            onclick.as_ref().unchecked_ref(),
        );
        onclick.forget();
    }

    // Start the requestAnimationFrame loop.
    let f: Rc<RefCell<Option<Closure<dyn FnMut()>>>> = Rc::new(RefCell::new(None));
    let g = f.clone();
    let app_ref = app.clone();
    *g.borrow_mut() = Some(Closure::wrap(Box::new(move || {
        app_ref.borrow_mut().tick();
        request_animation_frame(f.borrow().as_ref().unwrap());
    }) as Box<dyn FnMut()>));
    request_animation_frame(g.borrow().as_ref().unwrap());
}
