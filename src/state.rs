use std::sync::mpsc;

use serde::{Deserialize, Serialize};
use tokio::sync::watch;

use crate::events::GameEvent;

/// A wrapper for the app state.
pub struct AppStateWrapper {
    /// Receives game events from UI thread.
    event_rx: mpsc::Receiver<GameEvent>,
    /// Sender to the UI thread.
    ui_tx: watch::Sender<Option<AppState>>,
}

impl AppStateWrapper {
    /// Creates a new app state wrapper.
    pub fn new(event_rx: mpsc::Receiver<GameEvent>) -> Self {
        let (ui_tx, _) = watch::channel(None);
        Self { event_rx, ui_tx }
    }

    /// Get a receiver for listening to events
    /// when the inner app state changes
    pub fn subscribe(&self) -> watch::Receiver<Option<AppState>> {
        self.ui_tx.subscribe()
    }
}

/// The internal app state.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum AppState {
    Loading,
}

impl AppState {
    pub fn new() -> Self {
        Self::Loading
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
