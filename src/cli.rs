use clap::{Parser, ValueEnum};

#[derive(Parser, Debug)]
#[command(name = "tints")]
#[command(about = "Generate Tailwind-style color palettes from a single hex color")]
#[command(version)]
pub struct Cli {
    /// Input hex color (e.g., "1E70F6" or "#1E70F6")
    pub hex: String,

    /// Anchor stop for the input color
    #[arg(short = 's', long, default_value = "500")]
    pub stop: u16,

    /// Color mode for palette generation
    #[arg(short = 'm', long, default_value = "perceived", value_enum)]
    pub mode: ColorMode,

    /// Hue tweak factor
    #[arg(short = 'H', long = "hue", default_value = "0")]
    pub h: f64,

    /// Saturation tweak factor
    #[arg(short = 'S', long = "sat", default_value = "0")]
    pub s: f64,

    /// Minimum lightness (0-100)
    #[arg(long, default_value = "0")]
    pub lmin: f64,

    /// Maximum lightness (0-100)
    #[arg(long, default_value = "100")]
    pub lmax: f64,

    /// Output color format
    #[arg(short = 'f', long, default_value = "hex", value_enum)]
    pub format: OutputFormat,

    /// Output style
    #[arg(short = 'o', long, default_value = "table", value_enum)]
    pub output: OutputType,

    /// Color name for CSS output
    #[arg(short = 'n', long, default_value = "color")]
    pub name: String,
}

#[derive(ValueEnum, Clone, Debug, Default, PartialEq)]
pub enum ColorMode {
    Linear,
    #[default]
    Perceived,
}

#[derive(ValueEnum, Clone, Debug, Default, PartialEq)]
pub enum OutputFormat {
    #[default]
    Hex,
    Hsl,
    Oklch,
}

#[derive(ValueEnum, Clone, Debug, Default, PartialEq)]
pub enum OutputType {
    #[default]
    Table,
    Json,
    Css,
}
