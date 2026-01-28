use crate::cli::ColorMode;

/// All stops including calculation anchors (0 and 1000)
pub const ALL_STOPS: [u16; 13] = [0, 50, 100, 200, 300, 400, 500, 600, 700, 800, 900, 950, 1000];

/// Output stops (what we actually display)
pub const OUTPUT_STOPS: [u16; 11] = [50, 100, 200, 300, 400, 500, 600, 700, 800, 900, 950];

/// Valid anchor stops
pub const VALID_STOPS: [u16; 11] = [50, 100, 200, 300, 400, 500, 600, 700, 800, 900, 950];

/// Configuration for palette generation
#[derive(Debug, Clone)]
pub struct PaletteConfig {
    /// Input hex color (6 chars, uppercase, no #)
    pub hex: String,
    /// Anchor stop for the input color
    pub value_stop: u16,
    /// Color mode (linear or perceived)
    pub color_mode: ColorMode,
    /// Hue tweak factor
    pub h: f64,
    /// Saturation tweak factor
    pub s: f64,
    /// Minimum lightness (0-100)
    pub l_min: f64,
    /// Maximum lightness (0-100)
    pub l_max: f64,
}

impl Default for PaletteConfig {
    fn default() -> Self {
        Self {
            hex: String::new(),
            value_stop: 500,
            color_mode: ColorMode::Perceived,
            h: 0.0,
            s: 0.0,
            l_min: 0.0,
            l_max: 100.0,
        }
    }
}

impl PaletteConfig {
    pub fn new(hex: String) -> Self {
        Self {
            hex,
            ..Default::default()
        }
    }

    pub fn with_stop(mut self, stop: u16) -> Self {
        self.value_stop = stop;
        self
    }

    pub fn with_mode(mut self, mode: ColorMode) -> Self {
        self.color_mode = mode;
        self
    }

    pub fn with_hue(mut self, h: f64) -> Self {
        self.h = h;
        self
    }

    pub fn with_saturation(mut self, s: f64) -> Self {
        self.s = s;
        self
    }

    pub fn with_lightness_range(mut self, l_min: f64, l_max: f64) -> Self {
        self.l_min = l_min;
        self.l_max = l_max;
        self
    }
}

/// Check if a stop value is valid
pub fn is_valid_stop(stop: u16) -> bool {
    VALID_STOPS.contains(&stop)
}
