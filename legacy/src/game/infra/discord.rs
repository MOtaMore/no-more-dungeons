use discord_rich_presence::activity::{Activity, Assets, Timestamps};
use discord_rich_presence::{DiscordIpc, DiscordIpcClient};
use std::time::{SystemTime, UNIX_EPOCH};

const APP_ID: &str = "1479027995569029211";

/// Estado enviado a Discord para deduplicar llamadas.
#[derive(Default, PartialEq, Eq)]
struct LastPresence {
    details: String,
    state: String,
}

/// Wrapper sobre el cliente de Discord IPC.
/// Si Discord no está disponible, todas las operaciones son no-ops.
pub struct GameDiscord {
    client: Option<DiscordIpcClient>,
    start_ts: i64,
    last: LastPresence,
}

impl GameDiscord {
    /// Intenta conectarse a Discord. Si falla, el juego sigue sin presencia.
    pub fn new() -> Self {
        let start_ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);

        let client = Self::try_connect();

        Self {
            client,
            start_ts,
            last: LastPresence::default(),
        }
    }

    fn try_connect() -> Option<DiscordIpcClient> {
        let mut c = DiscordIpcClient::new(APP_ID);
        match c.connect() {
            Ok(()) => Some(c),
            Err(_) => None,
        }
    }

    /// Presencia: menú principal.
    pub fn set_menu(&mut self) {
        self.update("No More Dungeons", "In the Main Menu");
    }

    /// Presencia: jugando en la mazmorra.
    pub fn set_in_game(
        &mut self,
        zone: &str,
        depth: i32,
        level: i32,
        hp: i32,
        max_hp: i32,
    ) {
        let details = format!("{zone} \u{2014} Floor {depth}");
        let state = format!("Level {level} \u{00b7} HP: {hp}/{max_hp}");
        self.update(&details, &state);
    }

    /// Presencia: game over.
    pub fn set_game_over(&mut self, depth: i32) {
        let state = format!("Reached Floor {depth}");
        self.update("Game Over", &state);
    }

    /// Desconectar limpiamente.
    pub fn close(&mut self) {
        if let Some(ref mut c) = self.client {
            let _ = c.clear_activity();
            let _ = c.close();
        }
        self.client = None;
    }

    /// Enviar actividad solo si cambió respecto al último envío.
    fn update(&mut self, details: &str, state: &str) {
        let next = LastPresence {
            details: details.to_owned(),
            state: state.to_owned(),
        };

        if self.last == next {
            return;
        }

        if let Some(ref mut c) = self.client {
            let activity = Activity::new()
                .details(details)
                .state(state)
                .assets(
                    Assets::new()
                        .large_image("game")
                        .large_text("No More Dungeons"),
                )
                .timestamps(Timestamps::new().start(self.start_ts));

            if c.set_activity(activity).is_err() {
                // Conexión perdida — intentar reconectar una vez.
                if c.reconnect().is_ok() {
                    let retry = Activity::new()
                        .details(details)
                        .state(state)
                        .assets(
                            Assets::new()
                                .large_image("game")
                                .large_text("No More Dungeons"),
                        )
                        .timestamps(Timestamps::new().start(self.start_ts));
                    let _ = c.set_activity(retry);
                }
            }
        }

        self.last = next;
    }
}
