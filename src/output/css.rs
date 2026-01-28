use crate::cli::OutputFormat;
use crate::color::{Hsl, OklchColor};
use crate::palette::Swatch;

/// Render swatches as CSS custom properties
pub fn render_css(swatches: &[Swatch], name: &str, format: &OutputFormat) -> String {
    let mut output = String::from(":root {\n");

    for swatch in swatches {
        let value = match format {
            OutputFormat::Hex => format!("#{}", swatch.hex),
            OutputFormat::Hsl => {
                let hsl = Hsl::from_hex(&swatch.hex);
                hsl.to_css()
            }
            OutputFormat::Oklch => {
                let oklch = OklchColor::from_hex(&swatch.hex);
                oklch.to_css()
            }
        };

        output.push_str(&format!("  --{}-{}: {};\n", name, swatch.stop, value));
    }

    output.push_str("}\n");
    output
}
