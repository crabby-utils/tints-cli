use serde::Serialize;

/// A single color swatch in the palette
#[derive(Debug, Clone, Serialize)]
pub struct Swatch {
    /// Stop value (50, 100, 200, etc.)
    pub stop: u16,
    /// Hex color value (uppercase, no #)
    pub hex: String,
    /// Hue (0-360)
    pub h: f64,
    /// Saturation (0-100)
    pub s: f64,
    /// Lightness (0-100)
    pub l: f64,
}

impl Swatch {
    pub fn new(stop: u16, hex: String, h: f64, s: f64, l: f64) -> Self {
        Self { stop, hex, h, s, l }
    }

    /// Get hex with # prefix
    pub fn hex_with_hash(&self) -> String {
        format!("#{}", self.hex)
    }
}
