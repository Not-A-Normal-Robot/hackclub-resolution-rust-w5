use std::sync::mpsc;

use serde::{Deserialize, Serialize};
use strum_macros::EnumIs;
use tokio::sync::watch;

use crate::events::GameEvent;

/// A wrapper for the app state.
pub struct AppStateWrapper {
    /// Receives game events from UI thread.
    pub(crate) event_rx: mpsc::Receiver<GameEvent>,
    /// Sender to the UI thread.
    pub(crate) ui_tx: watch::Sender<AppState>,
}

impl AppStateWrapper {
    /// Creates a new app state wrapper.
    #[must_use]
    pub fn new(event_rx: mpsc::Receiver<GameEvent>) -> Self {
        let (ui_tx, _) = watch::channel(AppState::Loading);
        Self { event_rx, ui_tx }
    }

    /// Get a receiver for listening to events
    /// when the inner app state changes
    #[must_use]
    pub fn subscribe(&self) -> watch::Receiver<AppState> {
        self.ui_tx.subscribe()
    }
}

/// The internal app state.
#[derive(Clone, Debug, PartialEq, EnumIs)]
pub enum AppState {
    Loading,
    InGame(GameState),
    Exiting,
}

impl AppState {
    #[must_use]
    pub fn new() -> Self {
        Self::Loading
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
