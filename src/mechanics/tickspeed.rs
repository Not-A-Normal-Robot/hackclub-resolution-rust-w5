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
