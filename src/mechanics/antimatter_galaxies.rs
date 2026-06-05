/// Returns the amount of 8th dimensions that the next antimatter galaxy will cost.
#[must_use]
pub fn cost(antimatter_galaxies: u64) -> u64 {
    antimatter_galaxies * 60 + 80
}
