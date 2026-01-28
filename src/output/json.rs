use serde::Serialize;

use crate::cli::OutputFormat;
use crate::color::{Hsl, OklchColor};
use crate::error::Result;
use crate::palette::Swatch;

/// JSON output entry
#[derive(Serialize)]
struct JsonEntry {
    stop: u16,
    hex: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    hsl: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    oklch: Option<String>,
}

/// Render swatches as JSON
pub fn render_json(swatches: &[Swatch], format: &OutputFormat) -> Result<String> {
    let entries: Vec<JsonEntry> = swatches
        .iter()
        .map(|s| {
            let (hsl, oklch) = match format {
                OutputFormat::Hex => (None, None),
                OutputFormat::Hsl => {
                    let hsl = Hsl::from_hex(&s.hex);
                    (Some(hsl.to_css()), None)
                }
                OutputFormat::Oklch => {
                    let oklch = OklchColor::from_hex(&s.hex);
                    (None, Some(oklch.to_css()))
                }
            };

            JsonEntry {
                stop: s.stop,
                hex: format!("#{}", s.hex),
                hsl,
                oklch,
            }
        })
        .collect();

    Ok(serde_json::to_string_pretty(&entries)?)
}
