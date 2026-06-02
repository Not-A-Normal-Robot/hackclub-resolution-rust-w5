use crate::state::TickspeedState;

/// Gets the multiplier to the tick interval from a single tickspeed upgrade.
#[must_use]
pub fn get_tickspeed_interval_multiplier(mut galaxy_qty: f64) -> f64 {
    if galaxy_qty < 3.0 {
        let base_multiplier = match galaxy_qty {
            x if x >= 2.0 => 1.0 / 1.112_671_77,
            x if x >= 1.0 => 1.0 / 1.118_888_88,
            _ => 1.0 / 1.1245,
        };

        let per_galaxy = 0.02;

        return 0.01f64.max(base_multiplier - (galaxy_qty * per_galaxy));
    }

    let base_multiplier = 0.8;

    galaxy_qty -= 2.0;

    0.965f64.powf(galaxy_qty - 2.0) * base_multiplier
}

/// Gets the multiplier to resource gain rate from a single tickspeed upgrade.
#[must_use]
pub fn get_tickspeed_resource_multiplier(galaxy_qty: f64) -> f64 {
    get_tickspeed_interval_multiplier(galaxy_qty).recip()
}

/// Returns whether or not the Tickspeed upgrade is unlocked.
///
/// # Parameters
/// `bought_ad_2`: The amount of bought 2nd Antimatter Dimensions.
#[must_use]
pub fn is_unlocked(bought_ad_2: f64) -> bool {
    bought_ad_2 > 0.0
}

impl TickspeedState {
    /// How much the next tickspeed upgrade will cost.
    #[must_use]
    pub fn cost(self) -> f64 {
        let exp = self.bought_amount.saturating_add(2);
        let exp = i32::try_from(exp).unwrap_or(i32::MAX);

        10.0f64.powi(exp)
    }

    /// Attempts to buy one tickspeed upgrade if possible.
    pub fn buy_one(&mut self, bought_ad_2: f64, antimatter: &mut f64) {
        if !is_unlocked(bought_ad_2) {
            return;
        }

        let cost = self.cost();

        if cost > *antimatter {
            return;
        }

        *antimatter -= cost;
        self.bought_amount += 1;
    }

    /// Buys as many tickspeed upgrades as possible.
    pub fn buy_max(&mut self, bought_ad_2: f64, antimatter: &mut f64) {
        if !is_unlocked(bought_ad_2) {
            return;
        }

        loop {
            let cost = self.cost();

            if cost > *antimatter {
                break;
            }

            *antimatter -= cost;
            self.bought_amount += 1;
        }
    }

    /// Gets the total simulated tick interval.
    #[must_use]
    pub fn total_interval_multiplier(self, galaxy_qty: f64) -> f64 {
        let interval_mult = get_tickspeed_interval_multiplier(galaxy_qty);

        #[expect(
            clippy::cast_precision_loss,
            reason = "we don't care too much about imprecision here"
        )]
        interval_mult.powf((self.bought_amount) as f64)
    }

    /// Gets the resource multiplier that comes as a result of Tickspeed
    /// upgrades.
    #[must_use]
    pub fn total_resource_multiplier(self, galaxy_qty: f64) -> f64 {
        let interval_mult = get_tickspeed_interval_multiplier(galaxy_qty);

        #[expect(
            clippy::cast_precision_loss,
            reason = "we don't care too much about imprecision here"
        )]
        interval_mult.powf(-(self.bought_amount as f64))
    }
}

#[cfg(test)]
mod tests {
    use crate::mechanics::tickspeed::get_tickspeed_interval_multiplier;

    #[test]
    fn test_tickspeed_mult() {
        let expected_kv = [
            (0.0, 1.1245),
            (1.0, 1.1445),
            (2.0, 1.1645),
            (3.0, 1.20625),
            (4.0, 1.25),
            (5.0, 1.29534),
            (10.0, 1.54791),
        ];

        for (galaxy_qty, expected_mult) in expected_kv {
            let mult = get_tickspeed_interval_multiplier(galaxy_qty);
            let delta = (mult - expected_mult).abs();
            assert!(delta < 1e5);
        }
    }
}
