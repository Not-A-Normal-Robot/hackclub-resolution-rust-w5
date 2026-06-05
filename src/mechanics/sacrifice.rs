//! Dimensional Sacrifice

use std::ops::Div as _;

use crate::{
    consts::DIMENSION_COUNT, mechanics::dimboosts::MINIMUM_UNLOCKED_DIMS, state::SacrificeState,
};

impl SacrificeState {
    /// Gets the resource gain multiplier.
    #[must_use]
    pub fn get_multiplier(self) -> f64 {
        self.total_first_dims_sacrificed
            .log10()
            .div(10.0)
            .max(1.0)
            .powf(2.0)
    }

    /// Apply the effect of sacrificing.
    pub fn add_to_sacrifice(&mut self, first_ad_qty: f64) {
        self.total_first_dims_sacrificed += first_ad_qty;
    }

    /// Get the displayed relative multiplier for
    /// the 8th dimension if the user sacrifices
    /// right now.
    #[must_use]
    pub fn relative_multiplier(self, first_ad_qty: f64) -> f64 {
        let mut copied = self;
        copied.add_to_sacrifice(first_ad_qty);

        copied.get_multiplier() / self.get_multiplier()
    }
}

/// Gets whether or not Dimensional Sacrifice is unlocked.
#[must_use]
pub fn is_unlocked(dimboosts: u64) -> bool {
    const MINIMUM_DIMBOOSTS: usize = DIMENSION_COUNT - MINIMUM_UNLOCKED_DIMS;

    dimboosts > MINIMUM_DIMBOOSTS as u64
}

/// Gets whether or not the player should be able to sacrifice right now.
///
/// Does not check whether or not sacrifice is unlocked.
#[must_use]
pub fn can_sacrifice(eighth_dims: usize) -> bool {
    eighth_dims > 0
}
