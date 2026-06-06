use std::num::NonZeroUsize;

pub const DIMENSION_COUNT: usize = 8;
pub const DIMENSION_COUNT_NZ: NonZeroUsize = NonZeroUsize::new(DIMENSION_COUNT).unwrap();

pub static ANTIMATTER_DIMENSION_NAMES: [&str; DIMENSION_COUNT] = [
    "1st Antimatter Dimension",
    "2nd Antimatter Dimension",
    "3rd Antimatter Dimension",
    "4th Antimatter Dimension",
    "5th Antimatter Dimension",
    "6th Antimatter Dimension",
    "7th Antimatter Dimension",
    "8th Antimatter Dimension",
];

/// Gets the keymap for buying each antimatter dimension.
pub(crate) static ANTIMATTER_DIMENSIONS_BUY_KEYMAP: [char; DIMENSION_COUNT] =
    ['1', '2', '3', '4', '5', '6', '7', '8'];

pub static ENDING_TEXT: &str = "The world has collapsed due to excess antimatter. (Infinity reached)\n\
\n\
This is the end of this port of the game! The full game features a lot of content beyond this point.\n\
Visit <https://ivark.github.io/AntimatterDimensions/> for the full game.\n\
Thanks for playing!\n\
\n\
Made by NOT_A_ROBOT";

/// The minimum size of the terminal in characters.
pub const MINIMUM_TERMINAL_SIZE: (u16, u16) = (120, 48);
