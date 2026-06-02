use std::{
    io,
    sync::{Arc, mpsc},
    thread::JoinHandle,
    time::Instant,
};

use serde::{Deserialize, Serialize};
use strum_macros::EnumIs;
use tokio::sync::watch;

use crate::{events::GameEvent, mechanics::antimatter_dimensions::AntimatterDimensions};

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
#[expect(
    clippy::large_enum_variant,
    reason = "most of the time it's going to be `InGame` anyway
    so boxing anything wouldn't really help"
)]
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
    pub antimatter: f64,
    pub antimatter_dimensions: AntimatterDimensions,
    #[doc(alias = "dimshift")]
    #[doc(alias = "dimension boost")]
    #[doc(alias = "dimension shift")]
    pub dimboosts: u64,
    pub antimatter_galaxies: u64,
    pub sacrifice_state: SacrificeState,
    pub tickspeed: TickspeedState,
}

impl GameState {
    pub const STARTING_STATE: Self = Self {
        antimatter: 10.0,
        antimatter_dimensions: AntimatterDimensions::DEFAULT,
        dimboosts: 0,
        antimatter_galaxies: 0,
        sacrifice_state: SacrificeState {
            total_first_dims_sacrificed: 0.0,
        },
        tickspeed: TickspeedState { bought_amount: 0 },
    };
}

impl Default for GameState {
    fn default() -> Self {
        Self::STARTING_STATE
    }
}

/// Represents the current state for Dimensional Sacrifice
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SacrificeState {
    pub total_first_dims_sacrificed: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TickspeedState {
    pub bought_amount: u64,
}
