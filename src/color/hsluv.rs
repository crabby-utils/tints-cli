use palette::{white_point::D65, FromColor, Hsluv, IntoColor, Srgb};

use super::hex::hex_to_rgb;

/// HSLuv color representation (perceptually uniform)
#[derive(Debug, Clone, Copy)]
pub struct HsluvColor {
    /// Hue: 0-360
    pub h: f64,
    /// Saturation: 0-100
    pub s: f64,
    /// Lightness: 0-100
    pub l: f64,
}

impl HsluvColor {
    pub fn new(h: f64, s: f64, l: f64) -> Self {
        Self { h, s, l }
    }

    /// Create HSLuv from hex string (6 chars, uppercase)
    pub fn from_hex(hex: &str) -> Self {
        let (r, g, b) = hex_to_rgb(hex);
        let rgb: Srgb<f32> = Srgb::new(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0);
        let hsluv: Hsluv<D65, f32> = Hsluv::from_color(rgb);

        let h = hsluv.hue.into_positive_degrees() as f64;
        let s = hsluv.saturation as f64;
        let l = hsluv.l as f64;

        // Handle grayscale (NaN hue)
        Self {
            h: if h.is_nan() { 0.0 } else { h },
            s: if s.is_nan() { 0.0 } else { s },
            l: if l.is_nan() { 0.0 } else { l },
        }
    }

    /// Convert to hex string (6 chars, uppercase)
    pub fn to_hex(&self) -> String {
        let hsluv: Hsluv<D65, f32> = Hsluv::new(self.h as f32, self.s as f32, self.l as f32);
        let rgb: Srgb<f32> = hsluv.into_color();

        let r = (rgb.red.clamp(0.0, 1.0) * 255.0).round() as u8;
        let g = (rgb.green.clamp(0.0, 1.0) * 255.0).round() as u8;
        let b = (rgb.blue.clamp(0.0, 1.0) * 255.0).round() as u8;

        format!("{:02X}{:02X}{:02X}", r, g, b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_from_hex() {
        let hsluv = HsluvColor::from_hex("1E70F6");
        // HSLuv values should be in valid ranges
        assert!(hsluv.h >= 0.0 && hsluv.h <= 360.0);
        assert!(hsluv.s >= 0.0 && hsluv.s <= 100.0);
        assert!(hsluv.l >= 0.0 && hsluv.l <= 100.0);
    }

    #[test]
    fn test_grayscale() {
        // Grayscale should have 0 saturation and hue should not be NaN
        let hsluv = HsluvColor::from_hex("808080");
        assert!(!hsluv.h.is_nan());
        assert!(hsluv.s.abs() < 0.01);
    }

    #[test]
    fn test_roundtrip() {
        let hex = "1E70F6";
        let hsluv = HsluvColor::from_hex(hex);
        let back = hsluv.to_hex();
        // Should be close (some rounding differences acceptable)
        assert_eq!(back, hex);
    }

    #[test]
    fn test_white_black() {
        let white = HsluvColor::from_hex("FFFFFF");
        assert!((white.l - 100.0).abs() < 0.01);

        let black = HsluvColor::from_hex("000000");
        assert!(black.l.abs() < 0.01);
    }
}
