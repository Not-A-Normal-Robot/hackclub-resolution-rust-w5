use std::{
    fmt::Display,
    io,
    sync::{Arc, mpsc},
    thread::JoinHandle,
    time::Instant,
};

use ratatui::widgets::ScrollbarState;
use serde::{Deserialize, Serialize};
use strum_macros::{EnumCount, EnumIs};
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
#[derive(Debug, EnumIs)]
pub enum AppState {
    Loading,
    LoadFailed(Arc<io::Error>),
    InGame {
        game_state: GameState,
        save_status: SaveStatus,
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
            save_status: SaveStatus::Waiting {
                last_save: Instant::now(),
                last_save_result: Ok(()),
            },
        }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug)]
pub enum SaveStatus {
    Waiting {
        last_save: Instant,
        last_save_result: io::Result<()>,
    },
    Saving {
        saver_thread: SaverJH,
    },
}

impl Display for SaveStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Waiting {
                last_save,
                last_save_result: Ok(()),
            } => {
                write!(
                    f,
                    "saved {:.3} s ago",
                    Instant::now().duration_since(*last_save).as_secs_f32()
                )
            }
            Self::Waiting {
                last_save,
                last_save_result: Err(e),
            } => {
                write!(
                    f,
                    "failed to save {:.3} s ago: {e}",
                    Instant::now().duration_since(*last_save).as_secs_f32()
                )
            }
            Self::Saving { .. } => f.write_str("saving..."),
        }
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

    /// Gets the current antimatter rate.
    #[must_use]
    pub fn get_antimatter_rate(&self) -> f64 {
        let mult = self.antimatter_dimensions.get_multiplier(
            0,
            #[expect(
                clippy::cast_precision_loss,
                reason = "we don't care too much about imprecision here"
            )]
            self.tickspeed
                .total_resource_multiplier(self.antimatter_galaxies as f64),
            self.dimboosts,
            self.sacrifice_state,
        );

        let first_dim_count = self.antimatter_dimensions.accumulated_qtys[0];

        first_dim_count * mult
    }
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

/// State for the UI thread.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct UiState {
    pub current_tab: TabState,
    pub scroll_state: ScrollbarState,
}

impl UiState {
    pub const DEFAULT: Self = Self {
        current_tab: TabState::DEFAULT,
        scroll_state: ScrollbarState::new(100),
    };
}

impl Default for UiState {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// The currently-displayed tab.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, EnumCount)]
pub enum TabState {
    Dimensions,
    About,
}

impl TabState {
    pub const DEFAULT: Self = Self::Dimensions;

    pub const fn into_tab_idx(self) -> usize {
        match self {
            Self::Dimensions => 0,
            Self::About => 1,
        }
    }

    /// Get the next tab in order from the current one, wrapping around.
    pub const fn next_tab(self) -> Self {
        match self {
            Self::Dimensions => Self::About,
            Self::About => Self::Dimensions,
        }
    }

    /// Get the previous tab in order from the current one, wrapping around.
    pub const fn prev_tab(self) -> Self {
        match self {
            Self::About => Self::Dimensions,
            Self::Dimensions => Self::About,
        }
    }
}

impl Default for TabState {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn test_circular_tab_state() {
        let mut state = TabState::DEFAULT;

        let mut states = HashSet::new();

        for _ in 0..<TabState as strum::EnumCount>::COUNT {
            states.insert(state);

            let next = state.next_tab();

            assert_eq!(next.prev_tab(), state);
            assert_ne!(next, state);

            state = next;
        }

        assert_eq!(states.len(), <TabState as strum::EnumCount>::COUNT);
    }
}
