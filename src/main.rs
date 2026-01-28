use clap::Parser;

use tints_cli::cli::{Cli, OutputType};
use tints_cli::color::parse_hex;
use tints_cli::error::TintsError;
use tints_cli::output::{render_css, render_json, render_table};
use tints_cli::palette::{create_swatches, is_valid_stop, PaletteConfig};

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}

fn run() -> Result<(), TintsError> {
    let cli = Cli::parse();

    // Parse and validate hex color
    let hex = parse_hex(&cli.hex)?;

    // Validate stop
    if !is_valid_stop(cli.stop) {
        return Err(TintsError::InvalidStop(cli.stop));
    }

    // Validate lightness range
    if cli.lmin < 0.0 || cli.lmin > 100.0 {
        return Err(TintsError::InvalidLightness(cli.lmin));
    }
    if cli.lmax < 0.0 || cli.lmax > 100.0 {
        return Err(TintsError::InvalidLightness(cli.lmax));
    }

    // Build config
    let config = PaletteConfig::new(hex.clone())
        .with_stop(cli.stop)
        .with_mode(cli.mode.clone())
        .with_hue(cli.h)
        .with_saturation(cli.s)
        .with_lightness_range(cli.lmin, cli.lmax);

    // Generate swatches
    let swatches = create_swatches(&config)?;

    // Render output
    let output = match cli.output {
        OutputType::Table => {
            let mode_str = match cli.mode {
                tints_cli::cli::ColorMode::Linear => "linear",
                tints_cli::cli::ColorMode::Perceived => "perceived",
            };
            render_table(&swatches, &hex, cli.stop, mode_str, &cli.format)
        }
        OutputType::Json => render_json(&swatches, &cli.format)?,
        OutputType::Css => render_css(&swatches, &cli.name, &cli.format),
    };

    println!("{}", output);
    Ok(())
}
