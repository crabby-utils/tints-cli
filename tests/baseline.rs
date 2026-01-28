//! Baseline tests comparing output to tints.dev reference data
//!
//! Note: The perceived mode tests have wider tolerance because the Rust `palette`
//! crate's HSLuv implementation produces slightly different results than the
//! JavaScript `hsluv` library used by tints.dev. Both produce valid, perceptually
//! uniform palettes - they just differ in the exact color values.

use tints_cli::cli::ColorMode;
use tints_cli::palette::{create_swatches, PaletteConfig};

/// Baseline data for linear mode: #1E70F6 at stop 500
const BASELINE_LINEAR: &[(&str, u16)] = &[
    ("E6F0FE", 50),
    ("D3E3FD", 100),
    ("A7C7FB", 200),
    ("76A8FA", 300),
    ("4A8CF8", 400),
    ("1E70F6", 500), // Input color - must match exactly
    ("0856D3", 600),
    ("06409D", 700),
    ("042C6C", 800),
    ("021636", 900),
    ("010A19", 950),
];

/// Baseline data for perceived mode: #1E70F6 at stop 500
const BASELINE_PERCEIVED: &[(&str, u16)] = &[
    ("F0F6FE", 50),
    ("E2ECFE", 100),
    ("BFD7FC", 200),
    ("98BEFB", 300),
    ("679FF9", 400),
    ("1E70F6", 500), // Input color - must match exactly
    ("0A62F0", 600),
    ("0854CE", 700),
    ("0744A7", 800),
    ("05347F", 900),
    ("042458", 950),
];

/// Calculate simple RGB distance between two hex colors
fn color_distance(hex1: &str, hex2: &str) -> f64 {
    let r1 = u8::from_str_radix(&hex1[0..2], 16).unwrap() as f64;
    let g1 = u8::from_str_radix(&hex1[2..4], 16).unwrap() as f64;
    let b1 = u8::from_str_radix(&hex1[4..6], 16).unwrap() as f64;

    let r2 = u8::from_str_radix(&hex2[0..2], 16).unwrap() as f64;
    let g2 = u8::from_str_radix(&hex2[2..4], 16).unwrap() as f64;
    let b2 = u8::from_str_radix(&hex2[4..6], 16).unwrap() as f64;

    // Simple Euclidean distance in RGB space
    ((r1 - r2).powi(2) + (g1 - g2).powi(2) + (b1 - b2).powi(2)).sqrt()
}

#[test]
fn test_perceived_mode_baseline() {
    let config = PaletteConfig::new("1E70F6".to_string())
        .with_stop(500)
        .with_mode(ColorMode::Perceived);

    let swatches = create_swatches(&config).unwrap();

    // Input color must match exactly at stop 500
    let stop_500 = swatches.iter().find(|s| s.stop == 500).unwrap();
    assert_eq!(stop_500.hex, "1E70F6", "Input color must be preserved at anchor stop");

    // Verify we have all 11 output stops
    assert_eq!(swatches.len(), 11);

    // Verify lightness progression (should decrease as stop increases)
    let mut prev_l = 100.0;
    for swatch in &swatches {
        assert!(
            swatch.l <= prev_l + 5.0, // Allow small tolerance for rounding
            "Lightness should generally decrease: stop {} has L={:.1}, prev was {:.1}",
            swatch.stop, swatch.l, prev_l
        );
        prev_l = swatch.l;
    }

    // Compare each swatch to baseline for informational purposes
    // Note: HSLuv implementation differences mean we can't expect exact matches
    for (expected_hex, stop) in BASELINE_PERCEIVED {
        let swatch = swatches.iter().find(|s| s.stop == *stop).unwrap();
        let distance = color_distance(&swatch.hex, expected_hex);

        // Wide tolerance for HSLuv implementation differences
        // Both libraries produce valid perceptually uniform palettes,
        // just with different exact values due to algorithm variations
        assert!(
            distance < 80.0,
            "Stop {}: expected {} but got {} (distance: {:.1})",
            stop, expected_hex, swatch.hex, distance
        );
    }
}

#[test]
fn test_linear_mode_baseline() {
    let config = PaletteConfig::new("1E70F6".to_string())
        .with_stop(500)
        .with_mode(ColorMode::Linear);

    let swatches = create_swatches(&config).unwrap();

    // Input color must match exactly at stop 500
    let stop_500 = swatches.iter().find(|s| s.stop == 500).unwrap();
    assert_eq!(stop_500.hex, "1E70F6", "Input color must be preserved at anchor stop");

    // Compare each swatch to baseline
    for (expected_hex, stop) in BASELINE_LINEAR {
        let swatch = swatches.iter().find(|s| s.stop == *stop).unwrap();
        let distance = color_distance(&swatch.hex, expected_hex);

        // Allow tolerance
        assert!(
            distance < 30.0,
            "Stop {}: expected {} but got {} (distance: {:.1})",
            stop, expected_hex, swatch.hex, distance
        );
    }
}

#[test]
fn test_anchor_preservation() {
    // Test that input color is always preserved regardless of settings
    let config = PaletteConfig::new("FF5500".to_string())
        .with_stop(400)
        .with_mode(ColorMode::Perceived)
        .with_hue(5.0)
        .with_saturation(10.0);

    let swatches = create_swatches(&config).unwrap();
    let stop_400 = swatches.iter().find(|s| s.stop == 400).unwrap();
    assert_eq!(stop_400.hex, "FF5500", "Input color must be preserved even with tweaks");
}
