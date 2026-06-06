/// A logical event/instruction sent by the UI thread and received by the logic thread.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GameEvent {
    /// Exit the game.
    ExitGame,
    /// Attempt to buy Antimatter Dimension(s) of a certain rank.
    BuyAntimatterDimension {
        /// The rank of the Antimatter Dimension to buy.
        /// Must be at most [`DIMENSION_COUNT`][crate::consts::DIMENSION_COUNT].
        rank: usize,
        /// Whether or not to attempt to buy this ten at a time.
        /// If false, buys only one of the specified dimension.
        buy_ten: bool,
    },
    /// Attempt to buy Tickspeed upgrades.
    BuyTickspeed {
        /// Whether or not to buy max Tickspeed upgrades, instead
        /// of just buying one.
        buy_max: bool,
    },
    /// Attempt to buy max everything.
    MaxAll,
    /// Attempt to perform a Dimensional Sacrifice.
    PerformSacrifice,
    /// Attempt to perform a Dimension Boost.
    BuyDimensionBoost,
    /// Attempt to buy an Antimatter Galaxy.
    BuyAntimatterGalaxy,
}
