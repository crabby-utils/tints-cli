use super::config::ALL_STOPS;

/// Create hue scale - offset based on distance from anchor stop
pub fn create_hue_scale(value_stop_index: usize, h_factor: f64) -> Vec<f64> {
    ALL_STOPS
        .iter()
        .enumerate()
        .map(|(idx, _)| {
            let diff = (idx as i32 - value_stop_index as i32).abs() as f64;
            if h_factor != 0.0 {
                diff * h_factor
            } else {
                0.0
            }
        })
        .collect()
}

/// Create saturation scale - non-linear boost at extremes
pub fn create_saturation_scale(value_stop_index: usize, s_factor: f64) -> Vec<f64> {
    ALL_STOPS
        .iter()
        .enumerate()
        .map(|(idx, _)| {
            let diff = (idx as i32 - value_stop_index as i32).abs() as f64;
            if s_factor != 0.0 {
                let tweak = ((diff + 1.0) * s_factor * (1.0 + diff / 10.0)).round();
                tweak.min(100.0)
            } else {
                0.0
            }
        })
        .collect()
}

/// Create lightness distribution scale with linear interpolation between anchors
/// Uses stop values (not indices) for interpolation, matching the original JS implementation
pub fn create_distribution_scale(
    value_stop: u16,
    base_lightness: f64,
    l_min: f64,
    l_max: f64,
) -> Vec<f64> {
    ALL_STOPS
        .iter()
        .map(|&stop| {
            // Anchor points
            if stop == 0 {
                return l_max;
            }
            if stop == value_stop {
                return base_lightness;
            }
            if stop == 1000 {
                return l_min;
            }

            // Interpolate between anchors using stop values (not indices)
            if stop < value_stop {
                // Between 0 and value_stop
                let range = value_stop as f64; // e.g., 500 - 0 = 500
                let position = stop as f64; // e.g., 50 - 0 = 50
                let ratio = position / range;
                l_max + (base_lightness - l_max) * ratio
            } else {
                // Between value_stop and 1000
                let range = (1000 - value_stop) as f64; // e.g., 1000 - 500 = 500
                let position = (stop - value_stop) as f64;
                let ratio = position / range;
                base_lightness + (l_min - base_lightness) * ratio
            }
        })
        .map(|v| v.round())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hue_scale_no_tweak() {
        let scale = create_hue_scale(6, 0.0); // Stop 500 is index 6
        assert!(scale.iter().all(|&v| v == 0.0));
    }

    #[test]
    fn test_hue_scale_with_tweak() {
        let scale = create_hue_scale(6, 1.0); // Stop 500 is index 6
        assert_eq!(scale[6], 0.0); // At anchor, no offset
        assert_eq!(scale[5], 1.0); // One step away
        assert_eq!(scale[7], 1.0); // One step away
    }

    #[test]
    fn test_saturation_scale_no_tweak() {
        let scale = create_saturation_scale(6, 0.0);
        assert!(scale.iter().all(|&v| v == 0.0));
    }

    #[test]
    fn test_distribution_scale() {
        let scale = create_distribution_scale(500, 50.0, 0.0, 100.0);
        assert_eq!(scale[0], 100.0); // Stop 0 -> l_max
        assert_eq!(scale[6], 50.0); // Stop 500 -> base_lightness
        assert_eq!(scale[12], 0.0); // Stop 1000 -> l_min

        // Test that stop 50 (10% of the way from 0 to 500) gets 95% lightness
        // 100 + (50 - 100) * 0.1 = 100 - 5 = 95
        assert_eq!(scale[1], 95.0); // Stop 50

        // Test that stop 100 (20% of the way from 0 to 500) gets 90% lightness
        assert_eq!(scale[2], 90.0); // Stop 100
    }
}
