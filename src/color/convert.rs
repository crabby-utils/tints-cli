use super::{Hsl, HsluvColor, OklchColor};

/// Unified color representation for output
#[derive(Debug, Clone)]
pub struct Color {
    pub hex: String,
    pub hsl: Hsl,
    pub hsluv: HsluvColor,
    pub oklch: OklchColor,
}

impl Color {
    /// Create Color from hex string (6 chars, uppercase)
    pub fn from_hex(hex: &str) -> Self {
        Self {
            hex: hex.to_string(),
            hsl: Hsl::from_hex(hex),
            hsluv: HsluvColor::from_hex(hex),
            oklch: OklchColor::from_hex(hex),
        }
    }
}
