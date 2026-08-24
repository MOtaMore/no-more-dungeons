#![windows_subsystem = "windows"]

mod console;
mod game;

use console::{Console, InputEvent};
use game::infra::config::{self, Config};
use game::infra::discord::GameDiscord;
use game::ui::menu::{self, MenuResult};
use game::audio::music::MusicEngine;
use game::infra::save;
use game::audio::sfx::SfxEngine;
use game::ui::splash;
use game::state::{GameState, InputResult, ViewMode};

fn main() {
    let mut con = Console::new().expect("No se pudo inicializar la consola");
    let mut config = config::load_config();

    // Iniciar música de fondo.
    let music = MusicEngine::start(config.volume_f32());

    // Iniciar motor de efectos de sonido.
    let mut sfx = SfxEngine::start(config.volume_f32());

    // ── Splash screens de arranque ──
    splash::run_splash(&mut con);

    // ── Conectar con Discord Rich Presence ──
    let mut discord = GameDiscord::new();

    // ── Bucle principal: menú → partida → menú ──
    loop {
        if !con.is_running() { break; }

        discord.set_menu();

        match menu::run_menu(&mut con, &mut config, &music, &mut sfx) {
            MenuResult::Continue => {
                // Cargar partida guardada.
                match save::load_game() {
                    Ok(game) => run_game(&mut con, game, &music, &mut sfx, &config, &mut discord),
                    Err(_) => {
                        // Si falla la carga, borrar el save corrupto.
                        save::delete_save();
                    }
                }
            }
            MenuResult::Play { seed, sheet } => {
                // Partida nueva: borrar save anterior si existe.
                save::delete_save();
                let game = GameState::new_with_config(seed, config.language, sheet);
                run_game(&mut con, game, &music, &mut sfx, &config, &mut discord);
            }
            MenuResult::Exit => break,
        }
    }

    discord.close();
}

/// Ejecuta una partida completa. Retorna al menú al terminar.
fn run_game(
    con: &mut Console,
    mut game: GameState,
    music: &Option<MusicEngine>,
    sfx: &mut Option<SfxEngine>,
    config: &Config,
    discord: &mut GameDiscord,
) {
    let keys = &config.keys;

    // Resetear encuentros e iniciar sonido ambiente.
    if let Some(s) = sfx {
        s.reset_encounters();
        s.start_ambient();
    }

    // ── Presencia inicial de Discord al entrar en partida ──
    discord.set_in_game(
        game.zone.name(game.language),
        game.depth,
        game.player.stats.level,
        game.player.stats.hp,
        game.player.stats.max_hp,
    );

    // Para auto-scroll del log al recibir nuevos mensajes.
    let mut last_log_gen = game.log.generation;
    loop {
        if !con.is_running() {
            if let Some(s) = sfx { s.stop_ambient(); }
            return;
        }

        // ── Dibujar ──
        con.clear();
        game::ui::ui::draw_ui(con.buffer_mut(), &game);
        let _ = con.present_crt(config.crt);

        // ── Actualizar música adaptativa ──
        if let Some(m) = music {
            let enemies = game.visible_monster_kinds().len();
            m.set_mood(game.depth, enemies);
        }

        // ── Avanzar tick de scroll para animación ──
        if game.view_mode == ViewMode::Blacksmith
            || game.view_mode == ViewMode::Seamstress
        {
            game.scroll_tick = game.scroll_tick.wrapping_add(1);
        }

        // ── Input ──
        match con.poll_event(50) {
            InputEvent::Key(key) => {
                let result = game.handle_key(key.code, keys);

                // ── Reproducir efectos de sonido pendientes ──
                if let Some(s) = sfx {
                    if game.view_mode == ViewMode::Game {
                        for kind in game.visible_monster_kinds() {
                            s.play_encounter(kind);
                        }
                    }
                    for fx in game.drain_sfx() {
                        s.play(fx);
                    }
                }

                // ── Auto-scroll del log si hay nuevos mensajes ──
                if game.log.generation != last_log_gen {
                    last_log_gen = game.log.generation;
                    game.log_scroll = 0;
                }

                // ── Manejar resultado del input ──
                match result {
                    InputResult::Continue => {}
                    InputResult::SaveAndQuit => {
                        let _ = save::save_game(&game);
                        if let Some(s) = sfx { s.stop_ambient(); }
                        return;
                    }
                    InputResult::QuitGameOver => {
                        save::delete_save();
                        if let Some(s) = sfx { s.stop_ambient(); }
                        return;
                    }
                }

                // ── Actualizar estado de Discord ──
                if game.game_over {
                    discord.set_game_over(game.depth);
                } else {
                    let zone = game.zone.name(game.language);
                    discord.set_in_game(
                        zone,
                        game.depth,
                        game.player.stats.level,
                        game.player.stats.hp,
                        game.player.stats.max_hp,
                    );
                }
            }
            InputEvent::Resize(_, _) => { con.invalidate(); }
            InputEvent::None => {}
        }
    }
}
