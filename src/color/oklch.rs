use palette::{FromColor, Oklch, Srgb};

use super::hex::hex_to_rgb;

/// OKLCH color representation
#[derive(Debug, Clone, Copy)]
pub struct OklchColor {
    /// Lightness: 0-1
    pub l: f64,
    /// Chroma: 0-0.4+
    pub c: f64,
    /// Hue: 0-360
    pub h: f64,
}

impl OklchColor {
    pub fn new(l: f64, c: f64, h: f64) -> Self {
        Self { l, c, h }
    }

    /// Create OKLCH from hex string (6 chars, uppercase)
    pub fn from_hex(hex: &str) -> Self {
        let (r, g, b) = hex_to_rgb(hex);
        let rgb: Srgb<f32> = Srgb::new(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0);
        let oklch: Oklch<f32> = Oklch::from_color(rgb);

        let l = oklch.l as f64;
        let c = oklch.chroma as f64;
        let h = oklch.hue.into_positive_degrees() as f64;

        Self {
            l: if l.is_nan() { 0.0 } else { l },
            c: if c.is_nan() { 0.0 } else { c },
            h: if h.is_nan() { 0.0 } else { h },
        }
    }

    /// Format as CSS OKLCH string
    pub fn to_css(&self) -> String {
        // Low chroma means grayscale-ish, hue becomes irrelevant
        if self.c < 0.001 {
            format!("oklch({:.1}% {:.3} none)", self.l * 100.0, self.c)
        } else {
            format!("oklch({:.1}% {:.3} {:.1})", self.l * 100.0, self.c, self.h)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_from_hex() {
        let oklch = OklchColor::from_hex("1E70F6");
        // OKLCH values should be in valid ranges
        assert!(oklch.l >= 0.0 && oklch.l <= 1.0);
        assert!(oklch.c >= 0.0);
        assert!(oklch.h >= 0.0 && oklch.h <= 360.0);
    }

    #[test]
    fn test_to_css() {
        let oklch = OklchColor::from_hex("1E70F6");
        let css = oklch.to_css();
        assert!(css.starts_with("oklch("));
        assert!(css.ends_with(")"));
    }

    #[test]
    fn test_grayscale_css() {
        let oklch = OklchColor::from_hex("808080");
        let css = oklch.to_css();
        // Grayscale should have "none" for hue
        assert!(css.contains("none"));
    }
}
