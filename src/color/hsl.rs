use super::hex::{hex_to_rgb, rgb_to_hex};

/// HSL color representation
#[derive(Debug, Clone, Copy)]
pub struct Hsl {
    /// Hue: 0-360
    pub h: f64,
    /// Saturation: 0-100
    pub s: f64,
    /// Lightness: 0-100
    pub l: f64,
}

impl Hsl {
    pub fn new(h: f64, s: f64, l: f64) -> Self {
        Self { h, s, l }
    }

    /// Create HSL from hex string (6 chars, uppercase)
    pub fn from_hex(hex: &str) -> Self {
        let (r, g, b) = hex_to_rgb(hex);
        rgb_to_hsl(r, g, b)
    }

    /// Convert to hex string (6 chars, uppercase)
    pub fn to_hex(&self) -> String {
        let (r, g, b) = hsl_to_rgb(self.h, self.s, self.l);
        rgb_to_hex(r, g, b)
    }

    /// Format as CSS HSL string
    pub fn to_css(&self) -> String {
        format!("hsl({:.0} {:.0}% {:.0}%)", self.h, self.s, self.l)
    }
}

/// Convert RGB (0-255) to HSL (h: 0-360, s: 0-100, l: 0-100)
pub fn rgb_to_hsl(r: u8, g: u8, b: u8) -> Hsl {
    let r = r as f64 / 255.0;
    let g = g as f64 / 255.0;
    let b = b as f64 / 255.0;

    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) / 2.0;

    if (max - min).abs() < f64::EPSILON {
        // Grayscale - hue is undefined, use 0
        return Hsl::new(0.0, 0.0, l * 100.0);
    }

    let d = max - min;
    let s = if l > 0.5 {
        d / (2.0 - max - min)
    } else {
        d / (max + min)
    };

    let h = if (max - r).abs() < f64::EPSILON {
        let mut h = (g - b) / d;
        if g < b {
            h += 6.0;
        }
        h
    } else if (max - g).abs() < f64::EPSILON {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };

    Hsl::new(h * 60.0, s * 100.0, l * 100.0)
}

/// Convert HSL (h: 0-360, s: 0-100, l: 0-100) to RGB (0-255)
pub fn hsl_to_rgb(h: f64, s: f64, l: f64) -> (u8, u8, u8) {
    let s = s / 100.0;
    let l = l / 100.0;

    if s.abs() < f64::EPSILON {
        let v = (l * 255.0).round() as u8;
        return (v, v, v);
    }

    let h = h / 360.0;

    let q = if l < 0.5 {
        l * (1.0 + s)
    } else {
        l + s - l * s
    };
    let p = 2.0 * l - q;

    let r = hue_to_rgb(p, q, h + 1.0 / 3.0);
    let g = hue_to_rgb(p, q, h);
    let b = hue_to_rgb(p, q, h - 1.0 / 3.0);

    (
        (r * 255.0).round() as u8,
        (g * 255.0).round() as u8,
        (b * 255.0).round() as u8,
    )
}

fn hue_to_rgb(p: f64, q: f64, mut t: f64) -> f64 {
    if t < 0.0 {
        t += 1.0;
    }
    if t > 1.0 {
        t -= 1.0;
    }
    if t < 1.0 / 6.0 {
        return p + (q - p) * 6.0 * t;
    }
    if t < 1.0 / 2.0 {
        return q;
    }
    if t < 2.0 / 3.0 {
        return p + (q - p) * (2.0 / 3.0 - t) * 6.0;
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rgb_to_hsl() {
        // White
        let hsl = rgb_to_hsl(255, 255, 255);
        assert!((hsl.l - 100.0).abs() < 0.01);

        // Black
        let hsl = rgb_to_hsl(0, 0, 0);
        assert!(hsl.l.abs() < 0.01);

        // Red
        let hsl = rgb_to_hsl(255, 0, 0);
        assert!(hsl.h.abs() < 0.01 || (hsl.h - 360.0).abs() < 0.01);
        assert!((hsl.s - 100.0).abs() < 0.01);
        assert!((hsl.l - 50.0).abs() < 0.01);
    }

    #[test]
    fn test_hsl_to_rgb() {
        // White
        assert_eq!(hsl_to_rgb(0.0, 0.0, 100.0), (255, 255, 255));

        // Black
        assert_eq!(hsl_to_rgb(0.0, 0.0, 0.0), (0, 0, 0));

        // Red
        assert_eq!(hsl_to_rgb(0.0, 100.0, 50.0), (255, 0, 0));
    }

    #[test]
    fn test_roundtrip() {
        let hex = "1E70F6";
        let hsl = Hsl::from_hex(hex);
        let back = hsl.to_hex();
        assert_eq!(back, hex);
    }
}
