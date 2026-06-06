//! Antimatter Dimensions

use serde::{Deserialize, Serialize};

use crate::{consts::DIMENSION_COUNT, mechanics::dimboosts, state::SacrificeState};

/// Represents the state of the antimatter dimensions.
///
/// # Ranks
/// Dimensions are split into ranks. Rank 0 is the 1st dimension,
/// rank 1 is the 2nd dimension, etc.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AntimatterDimensions {
    // Structure of Arrays!
    pub accumulated_qtys: [f64; DIMENSION_COUNT],
    pub bought_qtys: [u64; DIMENSION_COUNT],
}

impl AntimatterDimensions {
    pub const DEFAULT: Self = Self {
        accumulated_qtys: [0.0; _],
        bought_qtys: [0; _],
    };

    /// The base prices for each antimatter dimension.
    pub const BASE_PRICES: [f64; DIMENSION_COUNT] = [1e1, 1e2, 1e4, 1e6, 1e9, 1e13, 1e18, 1e24];
    /// How much the prices multiply by every 10 dimension purchases.
    pub const PRICE_SCALING: [f64; DIMENSION_COUNT] = [1e3, 1e4, 1e5, 1e6, 1e8, 1e10, 1e12, 1e15];

    /// Gets the cost for the next antimatter dimension of a certain rank.
    #[must_use]
    pub fn cost(&self, rank: usize) -> f64 {
        debug_assert!(rank < DIMENSION_COUNT);

        let pow = self.bought_qtys[rank] / 10;
        let pow = i32::try_from(pow).unwrap_or(i32::MAX);
        let mult = Self::PRICE_SCALING[rank].powi(pow);

        Self::BASE_PRICES[rank] * mult
    }

    /// Gets the highest unlocked antimatter dimension rank.
    ///
    /// This is at most [`DIMENSION_COUNT`].
    #[must_use]
    pub fn max_unlocked(&self, dimboosts: u64) -> usize {
        let limit = dimboosts::get_ad_unlock_limit(dimboosts);

        let max_unlocked = self
            .bought_qtys
            .iter()
            .position(|bought| *bought == 0)
            .unwrap_or(DIMENSION_COUNT - 1);

        max_unlocked.min(limit.get())
    }

    /// Checks whether or not a certain dimension is unlocked.
    #[must_use]
    pub fn is_unlocked(&self, dimboosts: u64, rank: usize) -> bool {
        let max_unlocked_rank = self.max_unlocked(dimboosts);

        rank <= max_unlocked_rank
    }

    /// Tries to buy one antimatter dimension of a certain rank, if possible.
    pub fn buy_one(&mut self, rank: usize, antimatter: &mut f64, dimboosts: u64) {
        debug_assert!(rank < DIMENSION_COUNT);

        if !self.is_unlocked(dimboosts, rank) {
            return;
        }

        let cost = self.cost(rank);

        if *antimatter < cost {
            return;
        }

        *antimatter -= cost;

        self.bought_qtys[rank] += 1;
        self.accumulated_qtys[rank] += 1.0;
    }

    /// Tries to buy to the next ten antimatter dimensions
    /// of a certain rank, if possible.
    ///
    /// This operation is atomic, that is, if it doesn't have enough
    /// to buy to the next ten, it will not buy anything.
    ///
    /// This tries to buy until the antimatter dimension buy count
    /// of that rank is divisible by ten again.
    pub fn buy_next_ten(&mut self, rank: usize, antimatter: &mut f64, dimboosts: u64) {
        debug_assert!(rank < DIMENSION_COUNT);

        if !self.is_unlocked(dimboosts, rank) {
            return;
        }

        let next_ten = (self.bought_qtys[rank] + 1).next_multiple_of(10);
        let to_next_ten = next_ten - self.bought_qtys[rank];
        #[expect(
            clippy::cast_possible_truncation,
            reason = "to_next_ten is always <= 10"
        )]
        let to_next_ten = to_next_ten as u8;

        self.buy_multiple_inner(rank, antimatter, to_next_ten);
    }

    /// Tries to buy multiple Antimatter Dimensions at once.
    ///
    /// # Unchecked Operation
    /// This operation does not check for whether or not the dimension rank
    /// has been unlocked. Furthermore, it does not handle cost boundaries
    /// correctly. The caller is responsible to not cross cost boundaries in
    /// one function call.
    ///
    /// Examples on cost boundary restriction:
    /// - Currently has 5, buy 5 more => 10. OK.
    /// - Currently has 10, buy 5 more => 15. OK.
    /// - Currently has 5, buy 9 more => 14. BAD: Cost boundary crossed.
    ///
    /// Note that the antimatter count, however, *is* checked properly.
    ///
    /// # Returns
    /// This function returns whether or not the purchase was successful.
    fn buy_multiple_inner(&mut self, rank: usize, antimatter: &mut f64, amount: u8) -> bool {
        let amount_f64 = f64::from(amount);

        let unit_cost = self.cost(rank);
        let multi_cost = unit_cost * amount_f64;

        if *antimatter < multi_cost {
            return false;
        }

        *antimatter -= multi_cost;

        self.bought_qtys[rank] += u64::from(amount);
        self.accumulated_qtys[rank] += amount_f64;

        true
    }

    /// Repeatedly buys an antimatter dimension of a certain rank.
    ///
    /// This tries to repeatedly buy *to the next ten*.
    /// For example, if the player has three first dimensions but only has enough
    /// antimatter to buy two more, it will not buy anything.
    pub fn buy_max(&mut self, rank: usize, antimatter: &mut f64, dimboosts: u64) {
        debug_assert!(rank < DIMENSION_COUNT);

        if !self.is_unlocked(dimboosts, rank) {
            return;
        }

        // The first buy_next_10 might not start 10-aligned.
        let next_ten = (self.bought_qtys[rank] + 1).next_multiple_of(10);
        let to_next_ten = next_ten - self.bought_qtys[rank];
        #[expect(
            clippy::cast_possible_truncation,
            reason = "to_next_ten is always <= 10"
        )]
        let to_next_ten = to_next_ten as u8;

        if !self.buy_multiple_inner(rank, antimatter, to_next_ten) {
            return;
        }

        // Now, it's guaranteed to be 10-aligned.
        while self.buy_multiple_inner(rank, antimatter, 10) {}
    }

    /// Repeatedly buys antimatter dimensions of various unlocked ranks.
    ///
    /// This tries to repeatedly buy *to the next ten*.
    /// For more information, see [`Self::buy_next_ten`].
    pub fn buy_max_all(&mut self, antimatter: &mut f64, dimboosts: u64) {
        let max_unlocked = self.max_unlocked(dimboosts);

        for rank in 0..=max_unlocked {
            // The first buy_next_10 might not start 10-aligned.
            let next_ten = (self.bought_qtys[rank] + 1).next_multiple_of(10);
            let to_next_ten = next_ten - self.bought_qtys[rank];
            #[expect(
                clippy::cast_possible_truncation,
                reason = "to_next_ten is always <= 10"
            )]
            let to_next_ten = to_next_ten as u8;

            if !self.buy_multiple_inner(rank, antimatter, to_next_ten) {
                continue;
            }

            // Now, it's guaranteed to be 10-aligned.
            while self.buy_multiple_inner(rank, antimatter, 10) {}
        }
    }

    /// Gets the current multiplier of the Antimatter Dimensions of
    /// a certain rank.
    #[must_use]
    pub fn get_multiplier(
        &self,
        rank: usize,
        tickspeed_mult: f64,
        dimboosts: u64,
        sacrifice: SacrificeState,
    ) -> f64 {
        /// The multiplier to apply to a certain rank of Antimatter
        /// Dimensions for every ten bought dimensions.
        const BUY_TEN_MULT: f64 = 2.0;

        let bought = self.bought_qtys[rank];

        #[expect(
            clippy::cast_precision_loss,
            reason = "we don't care too much about imprecision here"
        )]
        let mut mult = tickspeed_mult
            * BUY_TEN_MULT.powf((bought / 10) as f64)
            * dimboosts::get_boost(dimboosts, rank);

        if rank == DIMENSION_COUNT - 1 {
            mult *= sacrifice.get_multiplier();
        }

        mult
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unlock() {
        let mut dims = AntimatterDimensions::DEFAULT;

        assert_eq!(dims.max_unlocked(0), 0);
        assert_eq!(dims.max_unlocked(1), 0);
        assert_eq!(dims.max_unlocked(2), 0);
        assert_eq!(dims.max_unlocked(3), 0);
        assert_eq!(dims.max_unlocked(4), 0);
        assert_eq!(dims.max_unlocked(5), 0);

        dims.bought_qtys[0] = 1;

        assert_eq!(dims.max_unlocked(0), 1);
        assert_eq!(dims.max_unlocked(1), 1);
        assert_eq!(dims.max_unlocked(2), 1);
        assert_eq!(dims.max_unlocked(3), 1);
        assert_eq!(dims.max_unlocked(4), 1);
        assert_eq!(dims.max_unlocked(5), 1);

        dims.bought_qtys[1] = 1;

        assert_eq!(dims.max_unlocked(0), 2);
        assert_eq!(dims.max_unlocked(1), 2);
        assert_eq!(dims.max_unlocked(2), 2);
        assert_eq!(dims.max_unlocked(3), 2);
        assert_eq!(dims.max_unlocked(4), 2);
        assert_eq!(dims.max_unlocked(5), 2);

        dims.bought_qtys[2] = 1;

        assert_eq!(dims.max_unlocked(0), 3);
        assert_eq!(dims.max_unlocked(1), 3);
        assert_eq!(dims.max_unlocked(2), 3);
        assert_eq!(dims.max_unlocked(3), 3);
        assert_eq!(dims.max_unlocked(4), 3);
        assert_eq!(dims.max_unlocked(5), 3);

        dims.bought_qtys[3] = 1;

        assert_eq!(dims.max_unlocked(0), 3);
        assert_eq!(dims.max_unlocked(1), 4);
        assert_eq!(dims.max_unlocked(2), 4);
        assert_eq!(dims.max_unlocked(3), 4);
        assert_eq!(dims.max_unlocked(4), 4);
        assert_eq!(dims.max_unlocked(5), 4);

        dims.bought_qtys[4] = 1;

        assert_eq!(dims.max_unlocked(1), 4);
        assert_eq!(dims.max_unlocked(2), 5);
        assert_eq!(dims.max_unlocked(3), 5);
        assert_eq!(dims.max_unlocked(4), 5);
        assert_eq!(dims.max_unlocked(5), 5);

        dims.bought_qtys[5] = 1;

        assert_eq!(dims.max_unlocked(2), 5);
        assert_eq!(dims.max_unlocked(3), 6);
        assert_eq!(dims.max_unlocked(4), 6);
        assert_eq!(dims.max_unlocked(5), 6);

        dims.bought_qtys[6] = 1;

        assert_eq!(dims.max_unlocked(3), 6);
        assert_eq!(dims.max_unlocked(4), 7);
        assert_eq!(dims.max_unlocked(5), 7);

        dims.bought_qtys[7] = 1;

        assert_eq!(dims.max_unlocked(4), 7);
        assert_eq!(dims.max_unlocked(5), 7);
    }
}
