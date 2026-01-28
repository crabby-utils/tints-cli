use crate::cli::ColorMode;
use crate::color::{Hsl, HsluvColor};
use crate::error::{Result, TintsError};

use super::config::{is_valid_stop, ALL_STOPS, OUTPUT_STOPS};
use super::scales::{create_distribution_scale, create_hue_scale, create_saturation_scale};
use super::swatch::Swatch;
use super::PaletteConfig;

/// Generate swatches from palette configuration
pub fn create_swatches(config: &PaletteConfig) -> Result<Vec<Swatch>> {
    // Validate stop
    if !is_valid_stop(config.value_stop) {
        return Err(TintsError::InvalidStop(config.value_stop));
    }

    // Find value stop index
    let value_stop_index = ALL_STOPS
        .iter()
        .position(|&s| s == config.value_stop)
        .unwrap();

    // Get base color properties
    let base_hsl = Hsl::from_hex(&config.hex);
    let base_hsluv = HsluvColor::from_hex(&config.hex);

    // Determine base lightness based on color mode
    let base_lightness = match config.color_mode {
        ColorMode::Linear => base_hsl.l,
        ColorMode::Perceived => base_hsluv.l,
    };

    // Create scales
    let hue_scale = create_hue_scale(value_stop_index, config.h);
    let saturation_scale = create_saturation_scale(value_stop_index, config.s);
    let distribution_scale =
        create_distribution_scale(config.value_stop, base_lightness, config.l_min, config.l_max);

    // Generate swatches for all stops
    let all_swatches: Vec<Swatch> = ALL_STOPS
        .iter()
        .enumerate()
        .map(|(idx, &stop)| {
            // Preserve exact input color at anchor stop
            if stop == config.value_stop {
                return Swatch::new(
                    stop,
                    config.hex.clone(),
                    if base_hsl.h.is_nan() { 0.0 } else { base_hsl.h },
                    if base_hsl.s.is_nan() { 0.0 } else { base_hsl.s },
                    if base_hsl.l.is_nan() { 0.0 } else { base_hsl.l },
                );
            }

            let h_tweak = hue_scale[idx];
            let s_tweak = saturation_scale[idx];
            let l_tweak = distribution_scale[idx];

            let (hex, h, s, l) = match config.color_mode {
                ColorMode::Linear => {
                    // Direct HSL manipulation
                    let new_h = (base_hsl.h + h_tweak) % 360.0;
                    let new_s = (base_hsl.s + s_tweak).clamp(0.0, 100.0);
                    let new_l = l_tweak.clamp(0.0, 100.0);

                    let new_hsl = Hsl::new(new_h, new_s, new_l);
                    let hex = new_hsl.to_hex();

                    // Get final HSL for output
                    let final_hsl = Hsl::from_hex(&hex);
                    (
                        hex,
                        if final_hsl.h.is_nan() { 0.0 } else { final_hsl.h },
                        if final_hsl.s.is_nan() { 0.0 } else { final_hsl.s },
                        if final_hsl.l.is_nan() { 0.0 } else { final_hsl.l },
                    )
                }
                ColorMode::Perceived => {
                    // HSLuv manipulation for perceptual uniformity
                    let new_h = (base_hsluv.h + h_tweak) % 360.0;
                    let new_s = (base_hsluv.s + s_tweak).clamp(0.0, 100.0);
                    let new_l = l_tweak.clamp(0.0, 100.0);

                    let new_hsluv = HsluvColor::new(new_h, new_s, new_l);
                    let hex = new_hsluv.to_hex();

                    // Get final HSL for output (standard HSL for display)
                    let final_hsl = Hsl::from_hex(&hex);
                    (
                        hex,
                        if final_hsl.h.is_nan() { 0.0 } else { final_hsl.h },
                        if final_hsl.s.is_nan() { 0.0 } else { final_hsl.s },
                        if final_hsl.l.is_nan() { 0.0 } else { final_hsl.l },
                    )
                }
            };

            Swatch::new(stop, hex, h, s, l)
        })
        .collect();

    // Filter to output stops only
    let output_swatches: Vec<Swatch> = all_swatches
        .into_iter()
        .filter(|s| OUTPUT_STOPS.contains(&s.stop))
        .collect();

    Ok(output_swatches)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_swatches_perceived() {
        let config = PaletteConfig::new("1E70F6".to_string())
            .with_stop(500)
            .with_mode(ColorMode::Perceived);

        let swatches = create_swatches(&config).unwrap();

        // Should have 11 output swatches
        assert_eq!(swatches.len(), 11);

        // Input color should be preserved exactly at stop 500
        let stop_500 = swatches.iter().find(|s| s.stop == 500).unwrap();
        assert_eq!(stop_500.hex, "1E70F6");
    }

    #[test]
    fn test_create_swatches_linear() {
        let config = PaletteConfig::new("1E70F6".to_string())
            .with_stop(500)
            .with_mode(ColorMode::Linear);

        let swatches = create_swatches(&config).unwrap();
        assert_eq!(swatches.len(), 11);

        // Input color should be preserved exactly at stop 500
        let stop_500 = swatches.iter().find(|s| s.stop == 500).unwrap();
        assert_eq!(stop_500.hex, "1E70F6");
    }

    #[test]
    fn test_invalid_stop() {
        let config = PaletteConfig::new("1E70F6".to_string()).with_stop(999);

        let result = create_swatches(&config);
        assert!(result.is_err());
    }

    #[test]
    fn test_grayscale() {
        let config = PaletteConfig::new("808080".to_string())
            .with_stop(500)
            .with_mode(ColorMode::Perceived);

        let swatches = create_swatches(&config).unwrap();
        assert_eq!(swatches.len(), 11);

        // Should not have NaN values
        for swatch in &swatches {
            assert!(!swatch.h.is_nan());
            assert!(!swatch.s.is_nan());
            assert!(!swatch.l.is_nan());
        }
    }
}
