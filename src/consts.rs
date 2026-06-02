use std::num::NonZeroUsize;

pub const DIMENSION_COUNT: usize = 8;
pub const DIMENSION_COUNT_NZ: NonZeroUsize = NonZeroUsize::new(DIMENSION_COUNT).unwrap();

pub const ANTIMATTER_DIMENSION_NAMES: [&str; DIMENSION_COUNT] = [
    "1st Antimatter Dimension",
    "2nd Antimatter Dimension",
    "3rd Antimatter Dimension",
    "4th Antimatter Dimension",
    "5th Antimatter Dimension",
    "6th Antimatter Dimension",
    "7th Antimatter Dimension",
    "8th Antimatter Dimension",
];
