#[cfg(not(target_arch = "wasm32"))]
use discord_rich_presence::activity::{Activity, Assets, Button, Timestamps};
#[cfg(not(target_arch = "wasm32"))]
use crate::game::i18n::{t, tf};

#[cfg(not(target_arch = "wasm32"))]
const DISCORD_INVITE: &str = "https://discord.gg/fseKBTNXCC";
#[cfg(not(target_arch = "wasm32"))]
use discord_rich_presence::{DiscordIpc, DiscordIpcClient};
#[cfg(not(target_arch = "wasm32"))]
use std::time::{SystemTime, UNIX_EPOCH};

#[cfg(not(target_arch = "wasm32"))]
const APP_ID: &str = "1479027995569029211";

#[cfg(not(target_arch = "wasm32"))]
#[derive(Default, PartialEq, Eq)]
struct LastPresence {
    details: String,
    state: String,
}

/// Wrapper over Discord IPC client.
/// If Discord is unavailable, all operations are silent no-ops.
#[cfg(not(target_arch = "wasm32"))]
pub struct GameDiscord {
    client: Option<DiscordIpcClient>,
    start_ts: i64,
    last: LastPresence,
}

#[cfg(not(target_arch = "wasm32"))]
impl GameDiscord {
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

    /// Presence: main menu.
    pub fn set_menu(&mut self) {
        let state = t("In the Main Menu");
        self.update("No More Dungeons", &state);
    }

    /// Presence: playing in the dungeon.
    pub fn set_in_game(
        &mut self,
        zone: &str,
        depth: i32,
        level: i32,
        hp: i32,
        max_hp: i32,
    ) {
        let details = tf("{zone} \u{2014} Floor {depth}", &[("zone", zone), ("depth", &depth.to_string())]);
        let state = tf("Level {level} \u{00b7} HP: {hp}/{max_hp}", &[("level", &level.to_string()), ("hp", &hp.to_string()), ("max_hp", &max_hp.to_string())]);
        self.update(&details, &state);
    }

    /// Presence: game over.
    pub fn set_game_over(&mut self, depth: i32) {
        let title = t("Game Over");
        let state = tf("Reached Floor {depth}", &[("depth", &depth.to_string())]);
        self.update(&title, &state);
    }

    /// Disconnect cleanly.
    pub fn close(&mut self) {
        if let Some(ref mut c) = self.client {
            let _ = c.clear_activity();
            let _ = c.close();
        }
        self.client = None;
    }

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
                .timestamps(Timestamps::new().start(self.start_ts))
                .buttons(vec![Button::new(t("Join the Discord"), DISCORD_INVITE)]);

            if c.set_activity(activity).is_err() {
                if c.reconnect().is_ok() {
                    let retry = Activity::new()
                        .details(details)
                        .state(state)
                        .assets(
                            Assets::new()
                                .large_image("game")
                                .large_text("No More Dungeons"),
                        )
                        .timestamps(Timestamps::new().start(self.start_ts))
                        .buttons(vec![Button::new(t("Join the Discord"), DISCORD_INVITE)]);
                    let _ = c.set_activity(retry);
                }
            }
        }

        self.last = next;
    }
}

// ── Web stub: Discord IPC is not available in-browser ──

#[cfg(target_arch = "wasm32")]
pub struct GameDiscord;

#[cfg(target_arch = "wasm32")]
impl GameDiscord {
    pub fn new() -> Self { Self }
    pub fn set_menu(&mut self) {}
    pub fn set_in_game(&mut self, _zone: &str, _depth: i32, _level: i32, _hp: i32, _max_hp: i32) {}
    pub fn set_game_over(&mut self, _depth: i32) {}
    pub fn close(&mut self) {}
}
