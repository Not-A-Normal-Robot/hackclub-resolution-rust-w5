//! Dimensional Boosts

use std::num::NonZeroUsize;

use crate::consts::DIMENSION_COUNT;

/// The amount of unlocked Antimatter Dimensions without dimboosts.
pub const MINIMUM_UNLOCKED_DIMS: usize = 4;

/// Gets the rank of the highest-rank Antimatter Dimension you can buy with a certain
/// amount of dimboosts.
///
/// This is at most [`DIMENSION_COUNT`].
#[must_use]
pub fn get_ad_unlock_limit(dimboosts: u64) -> NonZeroUsize {
    let dimboosts = usize::try_from(dimboosts).unwrap_or(usize::MAX);
    let limit = (dimboosts.saturating_add(MINIMUM_UNLOCKED_DIMS)).min(DIMENSION_COUNT);
    unsafe { NonZeroUsize::new(limit).unwrap_unchecked() }
}

#[cfg(test)]
mod tests {
    use crate::mechanics::dimboosts::get_ad_unlock_limit;

    #[test]
    fn test_ad_unlock_limit() {
        let io = [
            (0u64, 4),
            (1u64, 5),
            (2u64, 6),
            (3u64, 7),
            (4u64, 8),
            (5u64, 8),
            (u64::from(u32::MAX), 8),
            ((usize::MAX) as u64, 8),
            (u64::MAX, 8),
        ];

        for (input, expected_out) in io {
            let out = get_ad_unlock_limit(input);
            assert_eq!(out.get(), expected_out);
        }
    }
}
