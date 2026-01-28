use colored::Colorize;
use comfy_table::{presets::UTF8_FULL, Cell, ContentArrangement, Table};

use crate::cli::OutputFormat;
use crate::color::{Hsl, OklchColor};
use crate::palette::Swatch;

/// Render swatches as a pretty terminal table
pub fn render_table(
    swatches: &[Swatch],
    hex: &str,
    stop: u16,
    mode: &str,
    format: &OutputFormat,
) -> String {
    let mut output = String::new();

    // Header line
    output.push_str(&format!(
        "Palette for #{} (stop {}, {})\n",
        hex, stop, mode
    ));

    let mut table = Table::new();
    table.load_preset(UTF8_FULL);
    table.set_content_arrangement(ContentArrangement::Dynamic);

    // Set header based on format
    let color_header = match format {
        OutputFormat::Hex => "Hex",
        OutputFormat::Hsl => "HSL",
        OutputFormat::Oklch => "OKLCH",
    };
    table.set_header(vec!["Stop", color_header, "Preview"]);

    for swatch in swatches {
        let color_value = format_color(swatch, format);
        let preview = create_preview(&swatch.hex, swatch.stop == stop);

        table.add_row(vec![
            Cell::new(format!("{:>4}", swatch.stop)),
            Cell::new(&color_value),
            Cell::new(preview),
        ]);
    }

    output.push_str(&table.to_string());
    output
}

/// Format color value based on output format
fn format_color(swatch: &Swatch, format: &OutputFormat) -> String {
    match format {
        OutputFormat::Hex => format!("#{}", swatch.hex),
        OutputFormat::Hsl => {
            let hsl = Hsl::from_hex(&swatch.hex);
            hsl.to_css()
        }
        OutputFormat::Oklch => {
            let oklch = OklchColor::from_hex(&swatch.hex);
            oklch.to_css()
        }
    }
}

/// Create colored preview blocks with optional anchor indicator
fn create_preview(hex: &str, is_anchor: bool) -> String {
    // Parse hex to RGB for coloring
    let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(128);
    let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(128);
    let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(128);

    let block = "██".truecolor(r, g, b);

    if is_anchor {
        format!("{} ←", block)
    } else {
        format!("{}", block)
    }
}
