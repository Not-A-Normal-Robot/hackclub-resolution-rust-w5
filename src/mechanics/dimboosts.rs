//! Dimensional Boosts

use std::{fmt::Display, num::NonZeroUsize, ops::RangeToInclusive};

use crate::consts::{ANTIMATTER_DIMENSION_NAMES, DIMENSION_COUNT};

/// The amount of unlocked Antimatter Dimensions without dimboosts.
pub const MINIMUM_UNLOCKED_DIMS: usize = 4;

/// Gets the multiplier strength of each dimboost.
pub const BOOST_MULTIPLIER: f64 = 2.0;

/// Gets the rank of the highest-rank Antimatter Dimension you can buy with a certain
/// amount of dimboosts.
///
/// This is less than [`DIMENSION_COUNT`].
#[must_use]
pub fn get_ad_unlock_limit(dimboosts: u64) -> NonZeroUsize {
    let dimboosts = usize::try_from(dimboosts).unwrap_or(usize::MAX);
    let limit = (dimboosts.saturating_add(MINIMUM_UNLOCKED_DIMS - 1)).min(DIMENSION_COUNT - 1);
    unsafe { NonZeroUsize::new(limit).unwrap_unchecked() }
}

/// Gets the dimboost multiplier for a certain rank of Antimatter Dimension.
///
/// Dimboost 1 multiplies dimension 1 by [`BOOST_MULTIPLIER`].\
/// Dimboost 2 multiplies dimension 1 and 2 by that same amount.\
/// Dimboost 3: dims 1 through 3.
/// etc.
#[must_use]
pub fn get_boost(dimboosts: u64, rank: usize) -> f64 {
    let exp = dimboosts.saturating_sub(rank as u64);
    let exp = i32::try_from(exp).unwrap_or(i32::MAX);

    BOOST_MULTIPLIER.powi(exp)
}

/// Gets the current cost of a dimboost.
///
/// # Returns
/// Returns a tuple containing:
/// - The antimatter dimension rank required to buy the next dimboost
/// - How much of that specific antimatter dimension rank is needed for
///   the next dimboost
#[must_use]
pub fn cost(dimboosts: u64) -> (usize, u64) {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "this is clamped to DIMENSION_COUNT"
    )]
    let rank = dimboosts
        .saturating_add((MINIMUM_UNLOCKED_DIMS - 1) as u64)
        .min((DIMENSION_COUNT - 1) as u64) as usize;
    let amount = dimboosts
        .saturating_sub(MINIMUM_UNLOCKED_DIMS as u64)
        .saturating_mul(15)
        + 20;

    (rank, amount)
}

/// The different possible dimboost reward strings.
///
/// Use the [`Display`] impl to get the in-game description, e.g.
/// "Reset your dimensions to give a ×2.0 multiplier to all dimensions"
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DimboostReward {
    /// Unlock the `unlocks`th Dimension and
    /// give a ×2.0 multiplier to the 1st dimension
    UnlockDimAndBoostFirst { unlocks: NonZeroUsize },
    /// Unlock the [`unlocks`]th Dimension and
    /// give a ×2.0 multiplier to dimensions 1–`boosts.end`
    UnlockDimAndBoostMultiple {
        unlocks: NonZeroUsize,
        boosts: RangeToInclusive<usize>,
    },
    /// Unlock Dimensional Sacrifice and give a
    /// ×2.0 multiplier to dimensions 1–`boosts.end`
    UnlockSacAndBoostMultiple { boosts: RangeToInclusive<usize> },
    /// Give a ×2.0 multiplier to dimensions 1–`boosts.end`
    BoostMultiple { boosts: RangeToInclusive<usize> },
    /// Give a ×2.0 multiplier to all dimensions
    BoostAll,
}

impl Display for DimboostReward {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnlockDimAndBoostFirst { unlocks } => write!(
                f,
                "Reset your dimensions to unlock the {ad_name} and give a ×2.0 multiplier to the {first_ad_name}",
                ad_name = ANTIMATTER_DIMENSION_NAMES[unlocks.get()],
                first_ad_name = ANTIMATTER_DIMENSION_NAMES[0],
            ),
            Self::UnlockDimAndBoostMultiple { unlocks, boosts } => write!(
                f,
                "Reset your dimensions to unlock the {ad_name} and give a ×2.0 multiplier to dimensions 1–{last_boosted}",
                ad_name = ANTIMATTER_DIMENSION_NAMES[unlocks.get()],
                last_boosted = boosts.end
            ),
            Self::UnlockSacAndBoostMultiple { boosts } => write!(
                f,
                "Reset your dimensions to unlock Dimensional Sacrifice and give a ×2.0 multiplier to dimensions 1–{last_boosted}",
                last_boosted = boosts.end
            ),
            Self::BoostMultiple { boosts } => write!(
                f,
                "Reset your dimensions to give a ×2.0 multiplier to dimensions 1–{last_boosted}",
                last_boosted = boosts.end
            ),
            Self::BoostAll => {
                f.write_str("Reset your dimensions to give a ×2.0 multiplier to all dimensions")
            }
        }
    }
}

/// Gets the reward for the next dimboost.
#[must_use]
pub fn get_next_reward(dimboosts: u64) -> DimboostReward {
    const FIRST_REWARD: DimboostReward = DimboostReward::UnlockDimAndBoostFirst {
        unlocks: NonZeroUsize::new(MINIMUM_UNLOCKED_DIMS + 1).unwrap(),
    };

    /// How many dimboosts are only for unlocking the next dimension.
    const UNLOCKER_DIMBOOSTS: usize = DIMENSION_COUNT - MINIMUM_UNLOCKED_DIMS;

    match dimboosts {
        0 => FIRST_REWARD,
        #[expect(
            clippy::cast_possible_truncation,
            reason = "dimboosts is less than UNLOCKER_DIMBOOSTS"
        )]
        x if x < UNLOCKER_DIMBOOSTS as u64 => DimboostReward::UnlockDimAndBoostMultiple {
            // SAFETY: It's added by MINIMUM_UNLOCKED_DIMS beforehand so it will never fail
            unlocks: unsafe {
                NonZeroUsize::new(dimboosts as usize + MINIMUM_UNLOCKED_DIMS + 1).unwrap_unchecked()
            },
            boosts: ..=(x as usize + 1),
        },
        x if x == UNLOCKER_DIMBOOSTS as u64 => DimboostReward::UnlockSacAndBoostMultiple {
            boosts: ..=(UNLOCKER_DIMBOOSTS + 1),
        },
        #[expect(
            clippy::cast_possible_truncation,
            reason = "dimboosts is less than DIMENSION_COUNT"
        )]
        x if x < (DIMENSION_COUNT - 1) as u64 => DimboostReward::BoostMultiple {
            boosts: ..=(x as usize + 1),
        },
        _ => DimboostReward::BoostAll,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ad_unlock_limit() {
        let io = [
            (0u64, 3),
            (1u64, 4),
            (2u64, 5),
            (3u64, 6),
            (4u64, 7),
            (5u64, 7),
            (u64::from(u32::MAX), 7),
            ((usize::MAX) as u64, 7),
            (u64::MAX, 7),
        ];

        for (input, expected_out) in io {
            let out = get_ad_unlock_limit(input);
            assert_eq!(out.get(), expected_out);
        }
    }

    #[test]
    fn test_cost() {
        let cases = [
            (3usize, 20u64),
            (4usize, 20),
            (5usize, 20),
            (6usize, 20),
            (7usize, 20),
            (7usize, 35),
            (7usize, 50),
            (7usize, 65),
        ];

        for (dimboosts, expected_next_cost) in cases.into_iter().enumerate() {
            let next_cost = cost(dimboosts as u64);

            assert_eq!(expected_next_cost, next_cost);
        }
    }

    #[test]
    fn test_next_rewards() {
        let cases = [
            DimboostReward::UnlockDimAndBoostFirst {
                unlocks: NonZeroUsize::new(5).unwrap(),
            },
            DimboostReward::UnlockDimAndBoostMultiple {
                unlocks: NonZeroUsize::new(6).unwrap(),
                boosts: ..=2,
            },
            DimboostReward::UnlockDimAndBoostMultiple {
                unlocks: NonZeroUsize::new(7).unwrap(),
                boosts: ..=3,
            },
            DimboostReward::UnlockDimAndBoostMultiple {
                unlocks: NonZeroUsize::new(8).unwrap(),
                boosts: ..=4,
            },
            DimboostReward::UnlockSacAndBoostMultiple { boosts: ..=5 },
            DimboostReward::BoostMultiple { boosts: ..=6 },
            DimboostReward::BoostMultiple { boosts: ..=7 },
            DimboostReward::BoostAll,
            DimboostReward::BoostAll,
            DimboostReward::BoostAll,
            DimboostReward::BoostAll,
            DimboostReward::BoostAll,
        ];

        for (dimboosts, expected) in cases.into_iter().enumerate() {
            let actual = get_next_reward(dimboosts as u64);
            assert_eq!(expected, actual);
        }
    }
}
