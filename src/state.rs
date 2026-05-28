use std::{
    io,
    sync::{Arc, mpsc},
    thread::JoinHandle,
    time::Instant,
};

use serde::{Deserialize, Serialize};
use strum_macros::EnumIs;
use tokio::sync::watch;

use crate::events::GameEvent;

/// A wrapper for the app state.
pub struct AppStateWrapper {
    /// Receives game events from UI thread.
    pub(crate) event_rx: mpsc::Receiver<GameEvent>,
    /// Sender to the UI thread. Also where the app state
    /// is stored.
    pub(crate) state: watch::Sender<AppState>,
}

impl AppStateWrapper {
    /// Creates a new app state wrapper.
    #[must_use]
    pub fn new(event_rx: mpsc::Receiver<GameEvent>) -> Self {
        let (state, _) = watch::channel(AppState::Loading);
        Self { event_rx, state }
    }

    /// Get a receiver for listening to events
    /// when the inner app state changes
    #[must_use]
    pub fn subscribe(&self) -> watch::Receiver<AppState> {
        self.state.subscribe()
    }
}

pub(crate) type SaverJH = JoinHandle<io::Result<()>>;

/// The internal app state.
#[derive(Debug, EnumIs)]
pub enum AppState {
    Loading,
    LoadFailed(Arc<io::Error>),
    InGame {
        game_state: GameState,
        last_save: Instant,
        saver_thread: Option<SaverJH>,
        last_save_result: io::Result<()>,
    },
    Exiting,
}

impl AppState {
    #[must_use]
    pub fn new() -> Self {
        Self::Loading
    }

    #[must_use]
    pub(crate) fn new_in_game(game_state: GameState) -> Self {
        Self::InGame {
            game_state,
            last_save: Instant::now(),
            saver_thread: None,
            last_save_result: Ok(()),
        }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

/// The saveable game state and statistics.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GameState {
    antimatter: f64,
}

impl Default for GameState {
    fn default() -> Self {
        Self { antimatter: 10.0 }
    }
}
